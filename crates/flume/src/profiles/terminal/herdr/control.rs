//! The size of a pane that a page asks for, by herdr 0.9.5's `terminal
//! session control`, its one way to set a pane's size. That command holds a
//! connection to the pane's server, which has one controller a pane: herdr
//! refuses a second, a person's `terminal attach` among them, and flume
//! takes none over. So the relays of one pane in this process share one
//! connection, the last of them to ask gives it its size, and it ends with
//! the last of them
//! (a-page-asks-for-a-terminals-size-and-its-computer-decides).
//!
//! herdr sets the size of a pane whoever looks at it, and lists no client of
//! its server. `terminal title clear` alone tells whether one is attached,
//! by the reason `no_foreground_client`; what it clears is a window title
//! that somebody set through herdr's API. It is asked before each size and
//! each second while one is held. Any other answer, and none, leaves the
//! pane's size to who is attached, and lets go of the connection.

use super::{Call, Herdr, HerdrCall, Pane, Process, RELAY_BOUND};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

/// The most time between two looks for a person at the computer while a
/// size is held.
const LOOKS_EVERY: Duration = Duration::from_secs(1);

/// What a control of a pane said last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Nothing,
    /// The pane's columns and rows.
    Size(u32, u32),
    /// herdr ended it, in its words.
    Closed(String),
}

/// A held control of one pane, ended by its drop.
pub trait Controls: Send + std::fmt::Debug {
    /// Asks herdr for `columns` and `rows`, which it then says.
    fn resize(&mut self, columns: u32, rows: u32) -> Result<(), String>;

    fn said(&self) -> Said;
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A control held, and when nobody was last seen attached.
#[derive(Debug)]
struct Held {
    control: Box<dyn Controls>,
    looked: Instant,
}

/// The control of one pane that this process's relays of it share, none
/// while no size is held.
#[derive(Debug, Default)]
pub(super) struct Shared(Mutex<Option<Held>>);

/// Each pane whose relays asked for a size, by its server's socket and its
/// id.
static PANES: Mutex<BTreeMap<(PathBuf, String), Weak<Shared>>> = Mutex::new(BTreeMap::new());

fn key(pane: &Pane) -> (PathBuf, String) {
    (pane.socket.clone(), pane.id.clone())
}

/// What the relays of `pane` share, made where none of them asked yet.
pub(super) fn shared(pane: &Pane) -> Arc<Shared> {
    let mut panes = lock(&PANES);
    panes.retain(|_, shared| shared.strong_count() > 0);
    if let Some(shared) = panes.get(&key(pane)).and_then(Weak::upgrade) {
        return shared;
    }
    let made = Arc::new(Shared::default());
    panes.insert(key(pane), Arc::downgrade(&made));
    made
}

/// What the relays of `pane` share, where one of them asked for a size.
pub(super) fn asked(pane: &Pane) -> Option<Arc<Shared>> {
    lock(&PANES).get(&key(pane)).and_then(Weak::upgrade)
}

/// Why the pane's server may have a person at the computer, none where it
/// says that no client is attached.
fn attended(herdr: &Herdr, socket: &Path) -> Option<String> {
    match herdr.call(socket, &["terminal", "title", "clear"], RELAY_BOUND) {
        Call::Answered(answer) if answer["reason"] == "no_foreground_client" => None,
        Call::Answered(_) => Some("somebody has herdr open at the computer".into()),
        Call::Refused { code, words } => Some(format!("herdr refused ({code}): {words}")),
        Call::Unanswered(why) => Some(why),
    }
}

impl Shared {
    /// `pane` given `columns` and `rows`, where nobody is attached to its
    /// server and no other program controls it; or why not.
    pub(super) fn size(
        &self,
        herdr: &Herdr,
        pane: &Pane,
        columns: u32,
        rows: u32,
    ) -> Result<(), String> {
        let mut held = lock(&self.0);
        if let Some(why) = attended(herdr, &pane.socket) {
            *held = None;
            return Err(why);
        }
        let looked = Instant::now();
        // One that herdr ended is made again.
        let mut control = match held.take() {
            Some(held) if !matches!(held.control.said(), Said::Closed(_)) => {
                let mut control = held.control;
                control.resize(columns, rows)?;
                control
            }
            _ => herdr.controls(pane, columns, rows)?,
        };
        let until = looked + RELAY_BOUND;
        loop {
            match control.said() {
                Said::Closed(why) => return Err(why),
                Said::Size(wide, high) if (wide, high) == (columns, rows) => break,
                // A pane that says another size by then holds that one.
                Said::Size(..) if Instant::now() >= until => break,
                Said::Nothing if Instant::now() >= until => {
                    return Err(format!(
                        "herdr terminal session control said no size within {} seconds",
                        RELAY_BOUND.as_secs_f32()
                    ))
                }
                _ => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        *held = Some(Held { control, looked });
        Ok(())
    }

    /// The size held, none where none is; let go of where herdr ended it or
    /// a client attached since.
    pub(super) fn holds(&self, herdr: &Herdr, pane: &Pane) -> Option<(u32, u32)> {
        let mut held = lock(&self.0);
        let now = held.as_mut()?;
        let Said::Size(columns, rows) = now.control.said() else {
            *held = None;
            return None;
        };
        if now.looked.elapsed() >= LOOKS_EVERY {
            if attended(herdr, &pane.socket).is_some() {
                *held = None;
                return None;
            }
            now.looked = Instant::now();
        }
        Some((columns, rows))
    }
}

impl Herdr {
    /// A control of `pane` that gives it `columns` and `rows`, never taken
    /// over from another.
    fn controls(&self, pane: &Pane, columns: u32, rows: u32) -> Result<Box<dyn Controls>, String> {
        let (columns, rows) = (columns.to_string(), rows.to_string());
        self.runs.control(&HerdrCall {
            program: &self.program,
            args: &[
                "terminal", "session", "control", &pane.id, "--cols", &columns, "--rows", &rows,
            ],
            socket: Some(&pane.socket),
            session_home: self.session_home.as_deref(),
            bound: RELAY_BOUND,
            env: None,
        })
    }
}

/// `herdr terminal session control` as a process: its input takes the
/// sizes, and a thread reads what it says. herdr lets go of the pane when
/// the process or its input ends, so nothing outlives flume.
#[derive(Debug)]
struct Controlling {
    child: Child,
    input: ChildStdin,
    said: Arc<Mutex<Said>>,
}

/// A line that the control prints, its frame's bytes passed over.
#[derive(serde::Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    width: Option<u32>,
    height: Option<u32>,
    reason: Option<String>,
}

/// What a line of the control's says, none where it says neither a size nor
/// its end.
fn said(line: &str) -> Option<Said> {
    let line: Line = serde_json::from_str(line).ok()?;
    match line.kind.as_str() {
        "terminal.frame" => Some(Said::Size(line.width?, line.height?)),
        "terminal.closed" => Some(Said::Closed(
            line.reason.unwrap_or_else(|| "herdr ended it".into()),
        )),
        _ => None,
    }
}

impl Process {
    /// The process of `call`, held.
    pub(super) fn controlling(call: &HerdrCall<'_>) -> Result<Box<dyn Controls>, String> {
        let not_run = |error: std::io::Error| format!("herdr could not be run: {error}");
        let mut child = Process::command(call)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(not_run)?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("herdr could not be run: it has no input or no output".into());
        };
        let last = Arc::new(Mutex::new(Said::Nothing));
        let heard = last.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                if let Some(now) = said(&line) {
                    *lock(&heard) = now;
                }
            }
            let mut heard = lock(&heard);
            if !matches!(*heard, Said::Closed(_)) {
                *heard = Said::Closed("herdr terminal session control ended".into());
            }
        });
        Ok(Box::new(Controlling {
            child,
            input,
            said: last,
        }))
    }
}

impl Controls for Controlling {
    fn resize(&mut self, columns: u32, rows: u32) -> Result<(), String> {
        let line = json!({ "type": "terminal.resize", "cols": columns, "rows": rows });
        writeln!(self.input, "{line}")
            .map_err(|error| format!("herdr terminal session control took no size: {error}"))
    }

    fn said(&self) -> Said {
        lock(&self.said).clone()
    }
}

impl Drop for Controlling {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_says_the_panes_size_and_a_close_says_why() {
        let frame = r#"{"type":"terminal.frame","seq":1,"encoding":"ansi","width":120,"height":40,"full":true,"bytes":"eA=="}"#;
        assert_eq!(said(frame), Some(Said::Size(120, 40)));
        let closed = r#"{"type":"terminal.closed","reason":"detached"}"#;
        assert_eq!(said(closed), Some(Said::Closed("detached".into())));
        for other in [r#"{"type":"terminal.bell"}"#, "no line"] {
            assert_eq!(said(other), None, "{other}");
        }
    }
}
