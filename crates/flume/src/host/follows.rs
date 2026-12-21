//! The keeper of each drive's follows: one task of flume host for every
//! account, which records the follows that the cloud tells of each drive
//! as the drive's sources, through the host's inbox, on the host whose
//! configuration names the drive among those whose sources it runs
//! (a-drive-follows-releases-by-one-choice-and-one-yes,
//! a-drives-follows-are-one-source-of-its-settings,
//! a-hosts-configuration-names-the-drives-whose-sources-it-runs).
//!
//! Each connection hands it a drive's whole set of follows with its
//! account, [`Follows::hand`], and never waits on it, so the socket reads
//! its next frame and sends its capacity while a recording runs. The
//! keeper:
//!
//! - keeps the newest set of each drive, so a set that comes while the
//!   drive's recording runs replaces any set of the drive that waits, and
//!   is recorded after it;
//! - records one drive at a time, on tokio's blocking pool, through the
//!   inbox that `[host] inbox` names, as the host's configuration stands
//!   at the recording, and passes over a drive that `[host] sources` no
//!   longer names then, dropping its set;
//! - says one line at each `Recorded`, naming the drive and how many
//!   follows its source names, and none at `Alike`;
//! - tries a failed recording again while its set is the newest, 1 minute
//!   after the failure, the pause doubling at each failure in a row up to
//!   1 hour, and says one line at a failure, naming the drive and the
//!   inbox's words, none at a failure whose words are the drive's last;
//! - ends with flume host: a recording that runs ends at its run's bound,
//!   and nothing more starts.
//!
//! Each line starts with its time
//! (each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time). The
//! inbox is a seam that flume host's edge calls, and the core holds none
//! (a-residents-core-stays-synchronous-behind-a-tokio-edge,
//! code-outside-a-profile-names-no-tool).

use super::config::HostConfig;
use super::socket::line;
use crate::resident::Say;
use flume_seams::inbox::{Inbox, Kept};
use flume_seams::Follow;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{sleep_until, Instant};
use weir_resident::tasks::{Clock, Tasks};

/// The pause before a failed recording is tried again the first time.
pub const FIRST_PAUSE: Duration = Duration::from_secs(60);

/// The longest pause before a failed recording is tried again.
pub const LONGEST_PAUSE: Duration = Duration::from_secs(60 * 60);

/// The host's configuration as it stands, read at each recording.
pub type ReadConfig = Arc<dyn Fn() -> Result<HostConfig, String> + Send + Sync>;

/// The host's inbox that `[host] inbox` names, none where it names none.
pub type BindInbox =
    Arc<dyn Fn(Option<&str>) -> Result<Option<Arc<dyn Inbox>>, String> + Send + Sync>;

/// One drive's whole set of follows, as a connection of `account` heard
/// it.
#[derive(Clone, Debug)]
struct Told {
    account: String,
    drive: String,
    follows: Vec<Follow>,
}

/// The connections' end of the keeper: each hands it a drive's follows
/// and never waits.
#[derive(Clone)]
pub struct Follows(mpsc::UnboundedSender<Told>);

/// The keeper's end, which [`keep`] reads.
pub struct Heard(mpsc::UnboundedReceiver<Told>);

impl Follows {
    /// The two ends of a keeper.
    pub fn channel() -> (Follows, Heard) {
        let (sender, receiver) = mpsc::unbounded_channel();
        (Follows(sender), Heard(receiver))
    }

    /// Hands the keeper the follows of `drive` that stand, whole, as the
    /// socket of `account` heard them, without waiting. A keeper that has
    /// ended takes nothing.
    pub fn hand(&self, account: &str, drive: &str, follows: Vec<Follow>) {
        let _ = self.0.send(Told {
            account: account.into(),
            drive: drive.into(),
            follows,
        });
    }
}

/// What a recording came to.
enum Recorded {
    /// The inbox recorded the drive's settings anew, or found them alike.
    Kept(Kept),
    /// The configuration names the drive among none whose sources this
    /// host runs, or names no inbox: the set is dropped.
    PassedOver,
    /// The recording failed, in these words.
    Failed(String),
}

/// One recording of `drive`'s `follows`, through the inbox of the
/// configuration as it stands.
fn record(read: &ReadConfig, bind: &BindInbox, drive: &str, follows: &[Follow]) -> Recorded {
    let config = match read() {
        Ok(config) => config,
        Err(why) => return Recorded::Failed(format!("the host's configuration: {why}")),
    };
    if !config.source_drives.iter().any(|named| named == drive) {
        return Recorded::PassedOver;
    }
    let inbox = match bind(config.inbox.as_deref()) {
        Ok(Some(inbox)) => inbox,
        Ok(None) => return Recorded::PassedOver,
        Err(why) => return Recorded::Failed(why),
    };
    match inbox.keep_follows(drive, follows) {
        Ok(kept) => Recorded::Kept(kept),
        Err(why) => Recorded::Failed(why),
    }
}

/// A drive's set that waits: the account that heard it, the set, when it
/// is due, and the order it came in, which breaks a tie.
struct Waiting {
    account: String,
    follows: Vec<Follow>,
    at: Instant,
    order: u64,
}

/// A drive's state with the keeper: its set that waits, the pause before
/// its next try after a failure, and the words of its last failure.
struct Drive {
    waiting: Option<Waiting>,
    pause: Duration,
    failed: Option<String>,
}

impl Default for Drive {
    fn default() -> Self {
        Drive {
            waiting: None,
            pause: FIRST_PAUSE,
            failed: None,
        }
    }
}

/// How many follows a source of `follows` names: those that read a
/// repository.
fn named(follows: &[Follow]) -> usize {
    follows
        .iter()
        .filter(|follow| !follow.repositories.is_empty())
        .count()
}

/// `count` follows, as a person says it.
fn follows_said(count: usize) -> String {
    match count {
        1 => "1 follow".into(),
        count => format!("{count} follows"),
    }
}

/// A pause, as a person says it.
fn pause_said(pause: Duration) -> String {
    match pause.as_secs() {
        60 => "1 minute".into(),
        3600 => "1 hour".into(),
        seconds if seconds % 60 == 0 => format!("{} minutes", seconds / 60),
        seconds => format!("{seconds} seconds"),
    }
}

/// A recording that runs: its drive, its account, its set, and its end.
type Running = (
    String,
    String,
    Vec<Follow>,
    Pin<Box<dyn Future<Output = Result<Recorded, String>> + Send>>,
);

/// What the keeper holds: each drive's state, and the order of the next
/// set heard.
#[derive(Default)]
struct Keeping {
    drives: BTreeMap<String, Drive>,
    order: u64,
}

impl Keeping {
    /// The set `told` heard: the drive's newest, due now, its pause begun
    /// again.
    fn heard(&mut self, told: Told) {
        self.order += 1;
        let state = self.drives.entry(told.drive).or_default();
        state.waiting = Some(Waiting {
            account: told.account,
            follows: told.follows,
            at: Instant::now(),
            order: self.order,
        });
        state.pause = FIRST_PAUSE;
    }

    /// The drive whose set is due first, now, a tie going to the set heard
    /// first.
    fn due(&self) -> Option<String> {
        let now = Instant::now();
        self.drives
            .iter()
            .filter_map(|(drive, state)| {
                state
                    .waiting
                    .as_ref()
                    .filter(|waiting| waiting.at <= now)
                    .map(|waiting| ((waiting.at, waiting.order), drive.clone()))
            })
            .min()
            .map(|(_, drive)| drive)
    }

    /// When the next set that waits is due.
    fn next(&self) -> Option<Instant> {
        self.drives
            .values()
            .filter_map(|state| state.waiting.as_ref().map(|waiting| waiting.at))
            .min()
    }
}

/// Keeps each drive's follows that `heard` hears, until the stop token of
/// `tasks` is cancelled, as the module says: each recording on the
/// blocking pool through [`crate::resident::core`], the configuration
/// read by `read` and its inbox bound by `bind` at each recording, and
/// each line said through `say`. Every set heard before a recording
/// starts is taken first, so the recording is of each drive's newest.
pub async fn keep(heard: Heard, read: ReadConfig, bind: BindInbox, tasks: Tasks, say: Say) {
    let Heard(mut heard) = heard;
    let clock = Clock::system();
    let stop = tasks.token().clone();
    let mut kept = Keeping::default();
    let mut running: Option<Running> = None;
    let mut hearing = true;
    loop {
        while let Ok(told) = heard.try_recv() {
            kept.heard(told);
        }
        if running.is_none() {
            if let Some(drive) = kept.due() {
                let state = kept.drives.get_mut(&drive).expect("a drive with a set due");
                let Waiting {
                    account, follows, ..
                } = state.waiting.take().expect("its set");
                let (read, bind) = (read.clone(), bind.clone());
                let (asked, given, on) = (drive.clone(), follows.clone(), tasks.clone());
                let recording = async move {
                    crate::resident::core(&on, move || record(&read, &bind, &asked, &given)).await
                };
                running = Some((drive, account, follows, Box::pin(recording)));
            }
        }
        let next = kept.next().filter(|_| running.is_none());
        tokio::select! {
            biased;
            () = stop.cancelled() => break,
            ended = async { running.as_mut().expect("a recording").3.as_mut().await }, if running.is_some() => {
                let (drive, account, follows, _) = running.take().expect("the recording that ended");
                let state = kept.drives.entry(drive.clone()).or_default();
                match ended.unwrap_or_else(Recorded::Failed) {
                    Recorded::Kept(answer) => {
                        if answer == Kept::Recorded {
                            say(&line(
                                &clock,
                                &format!(
                                    "the follows of the drive {drive} of the account {account} are recorded: its source names {}",
                                    follows_said(named(&follows))
                                ),
                            ));
                        }
                        state.failed = None;
                        state.pause = FIRST_PAUSE;
                    }
                    Recorded::PassedOver => {
                        state.waiting = None;
                        state.failed = None;
                        state.pause = FIRST_PAUSE;
                    }
                    Recorded::Failed(words) => {
                        if state.failed.as_ref() != Some(&words) {
                            say(&line(
                                &clock,
                                &format!(
                                    "the follows of the drive {drive} of the account {account} are not recorded: {words}; they are tried again in {} while they are the newest",
                                    pause_said(state.pause)
                                ),
                            ));
                            state.failed = Some(words);
                        }
                        if state.waiting.is_none() {
                            kept.order += 1;
                            let state = kept.drives.get_mut(&drive).expect("the drive that failed");
                            state.waiting = Some(Waiting {
                                account,
                                follows,
                                at: Instant::now() + state.pause,
                                order: kept.order,
                            });
                            state.pause = (state.pause * 2).min(LONGEST_PAUSE);
                        }
                    }
                }
            }
            told = heard.recv(), if hearing => match told {
                Some(told) => kept.heard(told),
                None => hearing = false,
            },
            () = sleep_until(next.unwrap_or_else(Instant::now)), if next.is_some() => {}
        }
    }
}
