//! The amendments that a drive's cloud sends on an account's socket, each
//! kept with its place as `flume amend` keeps one, and answered by its id
//! (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session,
//! a-changed-claim-reaches-work-in-flight-as-an-amendment).
//!
//! Each connection has one [`Taker`], which takes its amendments one at a
//! time in the order that they came, in a task of its own, so the socket
//! reads on. An answer goes back only once the drive's store holds what it
//! says. A fault of the computer is no answer: one line names the place and
//! the amendment, and the cloud sends the amendment again on a later
//! connection. No line and no frame holds an amendment's words
//! (no-tool-repeats-a-secret-or-a-private-name).

use super::relays::relay_frame;
use super::socket::{line, Attached};
use crate::commands::Build;
use crate::resident::Say;
use flume_core::amendments::{Amended, AmendedPlace, AmendmentAnswer};
use flume_host_socket::v10;
use flume_seams::{AmendedClaim, Amendment};
use livestore_schema::Event as _;
use serde_json::json;
use std::time::SystemTime;
use tokio::sync::mpsc;
use tokio_util::sync::{CancellationToken, DropGuard};
use weir_resident::tasks::{Clock, Tasks};

/// One amendment of the cloud's, with its place by the id that the drive's
/// store gives it.
#[derive(Clone, PartialEq, Eq)]
pub struct Sent {
    pub drive: String,
    pub place: String,
    pub amendment: Amendment,
}

impl std::fmt::Debug for Sent {
    /// The place and the amendment's id: its words go in no line.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sent")
            .field("drive", &self.drive)
            .field("place", &self.place)
            .field("amendment", &self.amendment.id)
            .finish()
    }
}

impl Sent {
    /// The amendment of the frame's `args`, whose form is checked.
    pub(super) fn of(told: v10::Amendment) -> Sent {
        let of = told.amendment;
        Sent {
            drive: told.drive,
            place: told.place,
            amendment: Amendment {
                id: of.id,
                follows: of.follows,
                made_by: of.made_by,
                claims: of
                    .claims
                    .into_iter()
                    .map(|of| AmendedClaim {
                        claim: of.claim,
                        replaces: of.replaces,
                    })
                    .collect(),
                words: of.words,
                change: of.change,
            },
        }
    }

    /// The frame that gives `answer` to it now. Its args are held to the
    /// published form, since the answer is flume's own type.
    fn answered(&self, answer: AmendmentAnswer) -> Result<String, String> {
        let name = v10::AmendmentAnswered::NAME;
        let at = written_at(SystemTime::now());
        let args = json!({
            "drive": self.drive,
            "place": self.place,
            "amendment_id": self.amendment.id,
            "answer": answer,
            "at": at,
        });
        flume_host_socket::check(name, &args).map_err(|refused| refused.to_string())?;
        Ok(relay_frame(name, &args))
    }
}

/// `at` in RFC 3339 and UTC, to the second.
fn written_at(at: SystemTime) -> String {
    chrono::DateTime::<chrono::Utc>::from(at).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// The frame of the computer's `v10.Amendments` on a connection that is
/// open: this flume always takes amendments.
pub(super) fn amendments_frame() -> String {
    relay_frame(v10::Amendments::NAME, &v10::Amendments { takes: true })
}

/// The amendments of one connection, taken in order until it is dropped.
pub(super) struct Taker {
    given: mpsc::UnboundedSender<Sent>,
    answers: mpsc::UnboundedReceiver<String>,
    _ends: DropGuard,
}

impl Taker {
    /// The taker of a connection of the account `attached`, over the cores
    /// that `cores` builds.
    pub(super) fn new(
        cores: &Build,
        attached: &Attached,
        tasks: &Tasks,
        say: &Say,
        clock: &Clock,
    ) -> Taker {
        let (given, mut due) = mpsc::unbounded_channel::<Sent>();
        let (answers, answered) = mpsc::unbounded_channel();
        let gone = CancellationToken::new();
        let taking = Taking {
            cores: cores.clone(),
            attached: attached.clone(),
            tasks: tasks.clone(),
            say: say.clone(),
            clock: *clock,
        };
        let ends = gone.clone();
        tasks.spawn(move |stop| async move {
            loop {
                let sent = tokio::select! {
                    biased;
                    () = stop.cancelled() => return,
                    () = ends.cancelled() => return,
                    sent = due.recv() => sent,
                };
                let Some(sent) = sent else {
                    return;
                };
                if let Some(frame) = taking.take(&sent).await {
                    let _ = answers.send(frame);
                }
            }
        });
        Taker {
            given,
            answers: answered,
            _ends: gone.drop_guard(),
        }
    }

    /// Takes `sent` after each one before it.
    pub(super) fn sent(&self, sent: Sent) {
        let _ = self.given.send(sent);
    }

    /// The next answer that goes back. A call that is dropped while it waits
    /// loses none.
    pub(super) async fn next(&mut self) -> String {
        match self.answers.recv().await {
            Some(frame) => frame,
            // The task ended, as flume host stops.
            None => std::future::pending().await,
        }
    }
}

/// What a taker's task reads and says with.
struct Taking {
    cores: Build,
    attached: Attached,
    tasks: Tasks,
    say: Say,
    clock: Clock,
}

impl Taking {
    /// The answer of `sent`, or none, said in one line, where a fault that
    /// is not the amendment's keeps flume host from taking it.
    async fn take(&self, sent: &Sent) -> Option<String> {
        let taken = match self.names_its_drive(sent).await {
            Ok(()) => self.keep(sent).await,
            Err(why) => Err(why),
        };
        let answered = taken.and_then(|told| sent.answered(told.answer));
        answered
            .map_err(|why| (self.say)(&line(&self.clock, &unanswered(&self.attached, sent, &why))))
            .ok()
    }

    /// Whether the account's `host.toml` names the drive of `sent`.
    async fn names_its_drive(&self, sent: &Sent) -> Result<(), String> {
        let path = self.attached.host_toml.clone();
        let read = crate::resident::core(&self.tasks, move || {
            weir_attach::read_attachment(&path).map_err(|error| error.to_string())
        });
        let attachment = read.await.and_then(|read| read)?;
        let named = attachment
            .is_some_and(|attachment| attachment.drives.iter().any(|named| named.id == sent.drive));
        match named {
            true => Ok(()),
            false => Err(format!(
                "the account's host.toml does not name the drive {}",
                sent.drive
            )),
        }
    }

    /// Keeps `sent` with its place, whose settle then runs in a task of its
    /// own, so that its agent hears of it at once and no answer waits.
    async fn keep(&self, sent: &Sent) -> Result<Amended, String> {
        let (cores, asked) = (self.cores.clone(), sent.clone());
        let AmendedPlace { place, amended } = crate::resident::core(&self.tasks, move || {
            cores()?
                .amend_in_drive(&asked.drive, &asked.place, &asked.amendment)
                .map_err(|why| why.words().to_string())
        })
        .await
        .and_then(|kept| kept)?;
        if let Some(place) = place {
            let (cores, tasks) = (self.cores.clone(), self.tasks.clone());
            self.tasks.spawn(move |_| async move {
                let _ = crate::resident::core(&tasks, move || {
                    if let Ok(core) = cores() {
                        core.settle(Some(&place));
                    }
                })
                .await;
            });
        }
        Ok(amended)
    }
}

/// The words of the line for `sent`, which gets no answer for `why`.
pub(super) fn unanswered(attached: &Attached, sent: &Sent, why: &str) -> String {
    format!(
        "the amendment {} of the place {} on the socket of the account {} is not taken and gets no answer: {why}",
        sent.amendment.id, sent.place, attached.account
    )
}
