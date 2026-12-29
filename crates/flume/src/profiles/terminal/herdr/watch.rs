//! herdr's watch on an agent's exit
//! (an-agent-lives-until-its-machine-sends-its-exit): the operating
//! system's exit notice on the process the profile reads running the
//! agent's program, by its id and the time it started, kept in the
//! agent's record so a reused id is never watched; and, where the
//! agent's record keeps no process, as a command stage's run's or one whose
//! process's start did not read, herdr 0.9.5's `pane.exited` and `pane.closed` for the
//! agent's pane, heard by one `events.subscribe` connection to each
//! server's socket, which every watch on a pane of that server shares.
//! The subscription is bounded: one that does not answer within the
//! profile's bound, or that ends, leaves each of its watches' sender out
//! of reach. A pane or a server that is gone when the watch is armed is
//! heard gone at once. Each watch reaches only the recorded server's local
//! socket, and names no other machine. It wakes flume host and settles
//! nothing (no-terminal-settles-a-place).

use crate::host::exit;
use flume_seams::{Exit, Heard, Wake, Watch};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::Duration;

/// The request the watch's subscription sends herdr's socket, one line.
pub(super) fn subscription_request() -> String {
    json!({
        "id": "flume:watch",
        "method": "events.subscribe",
        "params": {
            "subscriptions": [{ "type": "pane.exited" }, { "type": "pane.closed" }]
        }
    })
    .to_string()
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

use super::super::common::WatchCell as Cell;

/// The profile's subscriptions, one for each server's socket, and each
/// socket a subscription was made to, for the profile's own tests.
#[derive(Default)]
pub(super) struct Subscriptions {
    by_socket: Mutex<BTreeMap<PathBuf, Arc<Subscription>>>,
    made: Mutex<Vec<PathBuf>>,
}

impl std::fmt::Debug for Subscriptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscriptions").finish_non_exhaustive()
    }
}

/// Why a subscription was not made: the server is gone, or it did not
/// answer, in words.
pub(super) enum Unsubscribed {
    Gone,
    Lost(String),
}

/// One subscription to a server's pane events: each watch on its panes,
/// by pane id, and why it ended once it did.
pub(super) struct Subscription {
    state: Mutex<SubscriptionState>,
}

#[derive(Default)]
struct SubscriptionState {
    ended: Option<String>,
    panes: Vec<(String, Weak<Cell>)>,
}

impl Subscription {
    /// Adds the watch `cell` on the pane `pane`; its sender out of reach at
    /// once where the subscription has ended.
    fn add(&self, pane: &str, cell: &Arc<Cell>) {
        let ended = {
            let mut state = lock(&self.state);
            state.panes.retain(|(_, cell)| cell.strong_count() > 0);
            state.panes.push((pane.to_string(), Arc::downgrade(cell)));
            state.ended.clone()
        };
        if let Some(why) = ended {
            cell.hear(Heard::Lost { why });
        }
    }

    /// The pane `pane` exited or closed: each of its watches hears it.
    fn heard(&self, pane: &str) {
        let cells: Vec<Arc<Cell>> = lock(&self.state)
            .panes
            .iter()
            .filter(|(at, _)| at == pane)
            .filter_map(|(_, cell)| cell.upgrade())
            .collect();
        for cell in cells {
            cell.hear(Heard::Exited { exit: Exit::Ended });
        }
    }

    /// The subscription ended: each of its watches hears its sender lost.
    fn end(&self, why: &str) {
        let cells: Vec<Arc<Cell>> = {
            let mut state = lock(&self.state);
            state.ended = Some(why.to_string());
            state
                .panes
                .iter()
                .filter_map(|(_, cell)| cell.upgrade())
                .collect()
        };
        for cell in cells {
            cell.hear(Heard::Lost {
                why: why.to_string(),
            });
        }
    }

    fn ended(&self) -> bool {
        lock(&self.state).ended.is_some()
    }
}

impl Subscriptions {
    /// The subscription to the server at `socket`, made where none stands
    /// or the one made ended, its answer awaited within `bound`.
    pub(super) fn of(
        &self,
        socket: &Path,
        bound: Duration,
    ) -> Result<Arc<Subscription>, Unsubscribed> {
        let mut by_socket = lock(&self.by_socket);
        if let Some(kept) = by_socket.get(socket).filter(|kept| !kept.ended()) {
            return Ok(kept.clone());
        }
        lock(&self.made).push(socket.to_path_buf());
        let subscription = subscribe(socket, bound)?;
        by_socket.insert(socket.to_path_buf(), subscription.clone());
        Ok(subscription)
    }

    /// Each socket a subscription was made to, in order.
    #[cfg(test)]
    pub(super) fn made(&self) -> Vec<PathBuf> {
        lock(&self.made).clone()
    }
}

/// A subscription to the server at `socket`: `events.subscribe` sent and
/// its `subscription_started` read within `bound`, then each event read by
/// a thread of its own until the connection ends.
fn subscribe(socket: &Path, bound: Duration) -> Result<Arc<Subscription>, Unsubscribed> {
    let named = socket.display().to_string();
    let stream = match UnixStream::connect(socket) {
        Ok(stream) => stream,
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
            ) =>
        {
            return Err(Unsubscribed::Gone)
        }
        Err(error) => {
            return Err(Unsubscribed::Lost(format!(
                "herdr's socket at {named} could not be reached: {error}"
            )))
        }
    };
    let unanswered = || {
        Unsubscribed::Lost(format!(
            "herdr's socket at {named} did not answer events.subscribe within {} seconds",
            bound.as_secs_f32()
        ))
    };
    stream
        .set_read_timeout(Some(bound))
        .and_then(|()| stream.set_write_timeout(Some(bound)))
        .map_err(|_| unanswered())?;
    let mut writer = stream.try_clone().map_err(|_| unanswered())?;
    writer
        .write_all(format!("{}\n", subscription_request()).as_bytes())
        .map_err(|_| unanswered())?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(0) | Err(_) => return Err(unanswered()),
        Ok(_) => {}
    }
    let answer: Value = serde_json::from_str(&line).map_err(|_| unanswered())?;
    if answer["result"]["type"].as_str() != Some("subscription_started") {
        let words = answer["error"]["message"]
            .as_str()
            .unwrap_or(line.trim())
            .to_string();
        return Err(Unsubscribed::Lost(format!(
            "herdr's socket at {named} refused events.subscribe: {words}"
        )));
    }
    reader
        .get_ref()
        .set_read_timeout(None)
        .map_err(|_| unanswered())?;
    let subscription = Arc::new(Subscription {
        state: Mutex::default(),
    });
    let reading = subscription.clone();
    let thread_named = named.clone();
    std::thread::Builder::new()
        .name(format!("herdr events at {named}"))
        .spawn(move || {
            let named = thread_named;
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let Ok(event) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                if matches!(event["event"].as_str(), Some("pane_exited" | "pane_closed")) {
                    if let Some(pane) = event["data"]["pane_id"].as_str() {
                        reading.heard(pane);
                    }
                }
            }
            reading.end(&format!("herdr's event subscription at {named} ended"));
        })
        .map_err(|_| unanswered())?;
    Ok(subscription)
}

/// A watch on a pane's exit, heard by its server's subscription.
pub(super) struct PaneWatch {
    cell: Arc<Cell>,
    _subscription: Arc<Subscription>,
}

impl PaneWatch {
    /// A watch on the pane `pane` of `subscription`, calling `wake` once.
    pub(super) fn on(subscription: Arc<Subscription>, pane: &str, wake: Wake) -> PaneWatch {
        let cell = Cell::new(wake);
        subscription.add(pane, &cell);
        PaneWatch {
            cell,
            _subscription: subscription,
        }
    }

    /// What it heard now, nothing while it heard nothing.
    fn now(&self) -> Heard {
        self.cell.now()
    }
}

impl Watch for PaneWatch {
    fn heard(&self) -> Heard {
        self.now()
    }
}

/// A watch on a process's exit by the operating system's notice.
pub(super) struct ProcessWatch {
    notice: exit::Notice,
}

impl ProcessWatch {
    /// A watch on the process `pid` that started at `started`, calling
    /// `wake` once at its exit; gone where it is absent or started at
    /// another time, and lost where the host can arm no notice now.
    pub(super) fn on(pid: u32, started: u64, wake: Wake) -> Result<ProcessWatch, exit::Unarmed> {
        let notice = exit::notice(pid, started, move || wake())?;
        Ok(ProcessWatch { notice })
    }
}

impl Watch for ProcessWatch {
    /// Ended once its process exited, a process that is not flume's child
    /// giving no code to read.
    fn heard(&self) -> Heard {
        if self.notice.exited() {
            Heard::Exited { exit: Exit::Ended }
        } else {
            Heard::Nothing
        }
    }
}

pub(super) use super::super::common::FixedWatch as Fixed;
