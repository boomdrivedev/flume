//! The doors of the core: what makes a value of a tool's fit where the core
//! itself reads it, beside those of `flume_seams::doors`. The table of the
//! events sends the values that no form holds through them.

pub use crate::reading::{fitting as unsettled, fitting_tasks as own_tasks};
pub use crate::submit::held_branch;
use flume_seams::limits::List;
use flume_seams::{LiveProcess, Readiness, Revision};

/// The steps of a setup, each by a name that its event holds.
pub fn steps(readiness: Readiness) -> Readiness {
    crate::launch::named_steps(readiness)
}

/// The processes that run a conversation, the first ones that an event holds,
/// since they only tell.
pub fn processes(processes: Vec<LiveProcess>) -> Vec<LiveProcess> {
    List::first(processes).into_vec()
}

/// The commits that an end names, the newest first, those that an event holds.
pub fn commits(commits: Vec<Revision>) -> Vec<Revision> {
    List::first(commits).into_vec()
}
