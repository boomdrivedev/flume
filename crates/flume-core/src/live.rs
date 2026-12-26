//! A conversation that a process runs. flume asks the agent seam's live
//! whether a process of the host runs the conversation that a start would
//! carry, or that a lost conversation's fresh start would stand beside. It
//! also asks whether one runs a place's last conversation before the place
//! is tidied. It asks with the environments of the accounts that the
//! host's configuration declares for the program, and with the login
//! environment's. flume adopts, ends, signals and sends nothing to such a
//! process. It only waits, or keeps the place, while one runs or while it
//! cannot read whether one does, so a place never has two agents at once
//! (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).

use crate::machine::asks::runs::SessionReadAgain;
use crate::machine::words::{clean, Known};
use crate::room::{Queue, Waiting};
use crate::Engine;
use flume_seams::limits::List;
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};

/// What holds a lost conversation's start when the agent that the
/// terminal brought back in its last start's pane still stands, though
/// live read no process running its conversation, and a never-begun
/// conversation's retry while one stands in its never-begun start's pane.
/// That agent may be a person's session, so no start opens beside it
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
pub(crate) const LEFT_STANDS: &str =
    "the agent the terminal brought back in its last start's pane still stands";

/// What a start waits on while a process runs its conversation, or while
/// flume cannot read whether one does: each process that live read, or
/// what it could not read; none when it read none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LiveRead {
    pub processes: Vec<LiveProcess>,
    pub unread: Option<String>,
}

impl LiveRead {
    /// What `live` answered, none where it read no process running it.
    pub fn of(live: Live) -> Option<LiveRead> {
        match live {
            Live::None => None,
            Live::Runs(processes) => Some(LiveRead {
                // They only tell, so the first ones are kept.
                processes: List::first(processes).into_vec(),
                unread: None,
            }),
            Live::Unknown { what } => Some(LiveRead {
                processes: vec![],
                unread: Some(what),
            }),
        }
    }

    /// `room` holding it as last read. What could not be read can name a path
    /// of the computer, which no store takes in an event's words, so it is
    /// held cleaned, as the event says it.
    pub fn hold(&self, room: &mut RoomWait) {
        room.live.clone_from(&self.processes);
        room.live_unread = self
            .unread
            .as_ref()
            .map(|what| clean(what, &Known::default()).words);
    }
}

/// Whether `room` waits on a process running the conversation its start
/// would carry, or on what flume could not read of one.
pub(crate) fn waits_on_session(room: &RoomWait) -> bool {
    !room.live.is_empty() || room.live_unread.is_some()
}

impl Engine {
    /// The environments live reads a conversation of `program` under, each
    /// once. They are each account that the pools of the host's streams
    /// declare for `program`, its variables read against the login
    /// environment, and the login environment's own as an empty one
    /// (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one). An
    /// account whose variables name one the login environment lacks gives
    /// none, since no start runs under it.
    pub(crate) fn live_envs(&self, program: &str, queue: &Queue) -> Vec<BTreeMap<String, String>> {
        let mut envs: BTreeSet<BTreeMap<String, String>> = BTreeSet::new();
        let mut ordered = vec![];
        let accounts = queue
            .pools
            .values()
            .flat_map(|pool| pool.accounts.iter())
            .filter(|room| room.account.program == program);
        for room in accounts {
            if let Ok(env) = self.account_env(&room.account, "") {
                if envs.insert(env.clone()) {
                    ordered.push(env);
                }
            }
        }
        if envs.insert(BTreeMap::new()) {
            ordered.push(BTreeMap::new());
        }
        ordered
    }

    /// What holds the start of a stage that would carry `after`'s
    /// conversation, or start a lost one afresh, from opening, read under
    /// the room lock. When `ask`, it is each process that live reads
    /// running that conversation, or what live could not read. Else, for a
    /// lost one, it is the agent that the terminal brought back in `lost`'s
    /// pane, while its terminal reads that agent standing; `lost` is the
    /// lost start while it is the stage's last
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn session_holds(
        &self,
        id: &PlaceId,
        after: &CarryFrom,
        lost: Option<&StartHeld>,
        program: &str,
        queue: &Queue,
        ask: bool,
    ) -> Option<LiveRead> {
        let session = if ask {
            self.live_session(id, program, &after.start, queue)
        } else {
            None
        };
        // What stands in a lost conversation's pane is read from its
        // terminal: an agent left there for a person is not the start's, whose
        // exit its watch heard, and so is never read from its observation
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        let standing = lost.is_some_and(|start| self.stands(id, start) != AgentState::Stopped);
        match (session, standing) {
            (None, true) => Some(LiveRead {
                processes: vec![],
                unread: Some(LEFT_STANDS.to_string()),
            }),
            (session, _) => session,
        }
    }

    /// What holds the start of a conversation's stage retried beside the
    /// agent the terminal brought back in its never-begun start's pane,
    /// which its wait's `left` names: that agent while its terminal reads
    /// it standing, read from the terminal and never from the start's
    /// observation, whose exit its watch heard; none where the wait names
    /// none (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn left_holds(&self, id: &PlaceId, stage: &StageHeld) -> Option<LiveRead> {
        let left = stage.room.as_ref()?.left.as_ref()?;
        let start = stage
            .start
            .as_ref()
            .filter(|start| &start.identity == left)?;
        (self.stands(id, start) != AgentState::Stopped).then(|| LiveRead {
            processes: vec![],
            unread: Some(LEFT_STANDS.to_string()),
        })
    }

    /// Reads again what holds `waiting`, a stage waiting for room while a
    /// process runs the conversation its start would carry, or while an
    /// agent left in its never-begun start's pane stands, whatever room the
    /// host has. It keeps what it read in the stage's wait, so the stage's
    /// line follows the session at each settle. True while it still holds
    /// the stage.
    pub(crate) fn session_again(&self, waiting: &Waiting, queue: &Queue) -> bool {
        let Some(read) = self.store.read(&waiting.place) else {
            return false;
        };
        let stage = &read.state.stages[waiting.index];
        let Some(after) = stage.room.as_ref().and_then(|room| room.carry.clone()) else {
            if stage.room.as_ref().is_none_or(|room| room.left.is_none()) {
                return false;
            }
            let left = self.left_holds(&waiting.place, stage);
            self.hold_again(waiting, left.as_ref());
            return left.is_some();
        };
        let lost = stage
            .start
            .as_ref()
            .filter(|start| after.cause == CarryCause::Lost && start.identity == after.start);
        // Live is asked of the program of the start whose conversation it
        // is, which its profile alone reads.
        let program = stage
            .start
            .as_ref()
            .filter(|start| start.identity == after.start)
            .map(|start| start.program.clone())
            .or_else(|| {
                waiting
                    .programs
                    .as_ref()
                    .and_then(|programs| programs.first().cloned())
            })
            .unwrap_or_default();
        let session = self.session_holds(&waiting.place, &after, lost, &program, queue, true);
        self.hold_again(waiting, session.as_ref());
        session.is_some()
    }

    /// Keeps `session`, what holds `waiting` as read again, in its stage's
    /// wait, none read where it holds no more.
    fn hold_again(&self, waiting: &Waiting, session: Option<&LiveRead>) {
        self.ask(
            &waiting.place,
            SessionReadAgain {
                index: waiting.index,
                session: session.cloned(),
            },
        );
    }

    /// Whether a process runs the conversation of `start`, a start of
    /// `program`, as its agent profile's live reads it in the place's
    /// own folder: none when none does, and unknown, naming the program,
    /// when no agent profile runs it.
    pub(crate) fn live_session(
        &self,
        id: &PlaceId,
        program: &str,
        start: &Identity,
        queue: &Queue,
    ) -> Option<LiveRead> {
        let live = match self.agent(program) {
            Some(agent) => agent.live(
                &self.store.folder(id),
                start,
                &self.live_envs(program, queue),
            ),
            None => Live::Unknown {
                what: format!("no agent profile runs the program {program}"),
            },
        };
        LiveRead::of(live)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_could_not_be_read_is_held_with_no_path() {
        let read = LiveRead {
            processes: vec![],
            unread: Some("the sessions under /Users/ada/sessions cannot be read".into()),
        };
        let mut room = RoomWait::default();
        read.hold(&mut room);
        let held = room.live_unread.expect("what it could not read");
        assert!(held.starts_with("the sessions under "), "{held}");
        assert!(!held.contains("/Users"), "{held}");
    }
}
