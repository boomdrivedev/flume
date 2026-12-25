//! An open the terminal gave a call of no answer, and what a later look
//! for what it left says, kept once so no two profiles tell them apart
//! differently
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound,
//! an-agent-lives-until-its-machine-sends-its-exit). It is no profile and
//! names no tool (code-outside-a-profile-names-no-tool).
//!
//! An open's calls are heard by its [`Silence`]: the first given no answer
//! is the last made, and its words are the open's. The open's record then
//! stands with them under `unanswered`. A look for what it left that finds
//! nothing is kept in the record under `nothing_since`, and only a second
//! at least the open's bound after it says nothing of the start runs, since
//! a terminal that was silent may answer a look before the work it still
//! has queued.

use super::common::{read_record, write_record};
use flume_seams::TerminalRecords;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Why a call of a terminal's gave no answer, in words naming it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoAnswer {
    /// The terminal's program ran and gave no answer within the call's
    /// bound, or could not be waited on: what it was asked may have been
    /// done.
    Late(String),
    /// The terminal's program could not be run: nothing was asked of it.
    NotRun(String),
}

impl From<NoAnswer> for String {
    fn from(answer: NoAnswer) -> String {
        match answer {
            NoAnswer::Late(words) | NoAnswer::NotRun(words) => words,
        }
    }
}

/// What the calls of one open have come to: whether one asked the terminal
/// to make anything, and the first it gave no answer.
#[derive(Debug, Default)]
pub struct Silence {
    made: AtomicBool,
    why: Mutex<Option<String>>,
}

impl Silence {
    /// The first call given no answer, in words naming it and its bound;
    /// none while each was answered.
    pub fn why(&self) -> Option<String> {
        self.why
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// One call made as `ask` makes it, `making` whether it asks the
    /// terminal to make anything, its words put as `named` puts them; none
    /// is made once one was given no answer. A program that could not be
    /// run was asked nothing by this call, but may hold what an earlier one
    /// asked, so it is silence only after a making call.
    pub fn hear<T>(
        &self,
        making: bool,
        ask: impl FnOnce() -> Result<T, NoAnswer>,
        named: impl FnOnce(&str) -> String,
    ) -> Result<T, NoAnswer> {
        if let Some(why) = self.why() {
            return Err(NoAnswer::Late(why));
        }
        let answer = ask();
        let words = match &answer {
            Err(NoAnswer::Late(words)) => words,
            Err(NoAnswer::NotRun(words)) if self.made.load(Ordering::SeqCst) => words,
            Err(NoAnswer::NotRun(_)) => return answer,
            Ok(_) => {
                self.made.fetch_or(making, Ordering::SeqCst);
                return answer;
            }
        };
        let why = named(words);
        *self.why.lock().unwrap_or_else(PoisonError::into_inner) = Some(why.clone());
        Err(NoAnswer::Late(why))
    }
}

/// What one look for what an unanswered open left found.
pub enum Look<T> {
    /// Something of it.
    At(T),
    /// The terminal answered each ask, and lists nothing of it.
    Nothing,
    /// No server runs at its socket, so nothing of it does.
    NoServer,
    /// Not known, in words.
    Unread(String),
}

/// Where what an unanswered open left is, by a look and those before it.
pub enum Left<T> {
    At(T),
    /// Nothing of it runs, and its record is of no more use.
    Gone,
    /// Not known, in words.
    Unknown(String),
}

/// The records of a terminal's profile, and the key of an open's own.
pub type Kept<'a> = (&'a dyn TerminalRecords, &'a str);

/// What `look`, begun at `began`, says of the open whose `record` stands
/// under the key of `kept`, a call's bound `bound` where the record names none, with
/// `terminal` the terminal's name in words: gone where no server runs, or
/// where it found nothing and began at least the open's bound after a first
/// that found nothing, no other answer between them.
pub fn left<T>(
    kept: Kept<'_>,
    record: &mut Value,
    (began, bound): (u64, Duration),
    look: Look<T>,
    terminal: &str,
) -> Left<T> {
    let since = record["nothing_since"].as_u64();
    let bound = record["bound"].as_u64().unwrap_or(millis(bound));
    let unanswered = record["unanswered"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    match look {
        Look::At(found) => Left::At(found),
        Look::NoServer => Left::Gone,
        Look::Nothing if since.is_some_and(|since| began >= since.saturating_add(bound)) => {
            Left::Gone
        }
        Look::Nothing => {
            if since.is_none() {
                record["nothing_since"] = json!(now_millis());
                if let Err(reason) = write_record(kept.0, kept.1, record) {
                    return Left::Unknown(reason);
                }
            }
            Left::Unknown(format!(
                "{unanswered}; {terminal} has since listed nothing of it once, and nothing of it \
                 runs only once a look {} seconds later finds none either",
                Duration::from_millis(bound).as_secs_f32()
            ))
        }
        Look::Unread(why) => {
            if since.is_some() {
                found_something(record);
                if let Err(reason) = write_record(kept.0, kept.1, record) {
                    return Left::Unknown(reason);
                }
            }
            Left::Unknown(format!("{unanswered}; {why}"))
        }
    }
}

/// The first look that found nothing forgotten in `record`.
pub fn found_something(record: &mut Value) {
    if let Some(fields) = record.as_object_mut() {
        fields.remove("nothing_since");
    }
}

/// `opened`, or `unanswered` where `silence` heard a call given no answer,
/// the record under the key of `kept` kept with its words.
pub fn answered<O>(
    silence: &Silence,
    kept: Kept<'_>,
    opened: O,
    unanswered: impl FnOnce(String) -> O,
) -> O {
    let Some(mut why) = silence.why() else {
        return opened;
    };
    let written = read_record(kept.0, kept.1).and_then(|record| match record {
        Some(mut record) => {
            record["unanswered"] = json!(why);
            write_record(kept.0, kept.1, &record)
        }
        None => Ok(()),
    });
    if let Err(reason) = written {
        why = format!("{why}; and its record was not written: {reason}");
    }
    unanswered(why)
}

/// Now, in milliseconds since the epoch.
pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, millis)
}

pub fn millis(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

/// Processes that carry a start's secret, for the profiles' tests.
#[cfg(test)]
pub mod standing {
    use crate::host::mark::MARK;
    use std::process::{Child, Command, Stdio};

    /// A process that stands in for the program a terminal runs, ended when dropped.
    pub struct Shell(Child);

    impl Shell {
        /// One given `secret` as its start's, once its own program runs.
        pub fn carrying(secret: &str) -> Shell {
            Shell::of(Command::new("sleep").arg("60").env(MARK, secret))
        }

        pub fn of(command: &mut Command) -> Shell {
            let child = command.stdin(Stdio::piped()).spawn().expect("a process");
            let own = crate::host::process::executable(std::process::id());
            while crate::host::process::executable(child.id()) == own {
                std::thread::yield_now();
            }
            Shell(child)
        }

        pub fn pid(&self) -> Option<u32> {
            Some(self.0.id())
        }
    }

    impl Drop for Shell {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}
