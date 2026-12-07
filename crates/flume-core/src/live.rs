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

use crate::room::{Queue, Waiting};
use crate::start::Starts;
use crate::{Engine, Step};
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};

/// What holds a lost conversation's start when the agent that the
/// terminal brought back in its last start's pane still stands, though
/// live read no process running its conversation. That agent may be a
/// person's session, so no start opens beside it
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
pub(crate) const LEFT_STANDS: &str =
    "the agent the terminal brought back in its lost start's pane still stands";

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
                processes,
                unread: None,
            }),
            Live::Unknown { what } => Some(LiveRead {
                processes: vec![],
                unread: Some(what),
            }),
        }
    }

    /// `room` holding it as last read.
    pub fn hold(&self, room: &mut RoomWait) {
        room.live.clone_from(&self.processes);
        room.live_unread.clone_from(&self.unread);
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
    /// pane, while that agent stands; `lost` is the lost start while it is
    /// the stage's last and live. Beside it comes whether that agent
    /// stands, none when the lost start is not live. When the agent reads
    /// stopped, its start goes not live
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn session_holds(
        &self,
        id: &PlaceId,
        after: &CarryFrom,
        lost: Option<&StartHeld>,
        program: &str,
        queue: &Queue,
        ask: bool,
    ) -> (Option<LiveRead>, Option<bool>) {
        let session = if ask {
            self.live_session(id, program, &after.start, queue)
        } else {
            None
        };
        let standing = lost
            .filter(|start| start.live)
            .map(|start| self.read_agent(id, start).state != AgentState::Stopped);
        let session = match (session, standing) {
            (None, Some(true)) => Some(LiveRead {
                processes: vec![],
                unread: Some(LEFT_STANDS.to_string()),
            }),
            (session, _) => session,
        };
        (session, standing)
    }

    /// Reads again what holds `waiting`, a stage waiting for room while a
    /// process runs the conversation its start would carry, whatever room
    /// the host has. It keeps what it read in the stage's wait, so the
    /// stage's line follows the session at each settle. True while it
    /// still holds the stage.
    pub(crate) fn session_again(&self, waiting: &Waiting, queue: &Queue) -> bool {
        let Some(read) = self.store.read(&waiting.place) else {
            return false;
        };
        let stage = &read.state.stages[waiting.index];
        let Some(after) = stage.room.as_ref().and_then(|room| room.carry.clone()) else {
            return false;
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
        let (session, standing) =
            self.session_holds(&waiting.place, &after, lost, &program, queue, true);
        let lost = lost.map(|start| start.identity.clone());
        self.update(&waiting.place, |held| {
            if held.phase != Phase::Live
                || held.stages[waiting.index].state != StageState::WaitingForRoom
            {
                return Step::Keep(());
            }
            if let Some(lost) = lost.as_ref().filter(|_| standing == Some(false)) {
                if let Some(start) = held
                    .index_of(lost)
                    .and_then(|at| held.stages[at].start.as_mut())
                {
                    start.live = false;
                }
            }
            if let Some(room) = held.stages[waiting.index].room.as_mut() {
                session.clone().unwrap_or_default().hold(room);
            }
            Step::Write(())
        });
        session.is_some()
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
