//! The host's fetcher: the one owner in flume of every call to a remote.
//! Each act reads the head of its base through it, where the merge queue
//! says the base lives, else at `origin`; a launch asks it to record a
//! default branch the copy lacks; and status reads the age of each copy
//! it keeps. It is the host's seam, as the terminal is, and no
//! repository's: the host's configuration names its profile, and no
//! repository's binding does
//! (flume-reads-each-acts-base-through-the-fetcher-its-host-names,
//! a-host-fetches-only-for-an-act-even-under-load).

use crate::{CopiesRead, Revision};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The remote a base is read at where no merge queue lands it, and whose
/// default branch a launch records
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
pub const ORIGIN: &str = "origin";

/// The act a head is read for. A profile may answer an act from the
/// host's copy, with no call, where its rule says only a launch fetches
/// (flume-reads-each-acts-base-through-the-fetcher-its-host-names).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeadFor {
    /// A launch, a launch from a won take among them.
    Launch,
    /// A move of a standing role's checkout to its base.
    Move,
    /// A submit of a base place by name.
    Submit,
    /// A take of a base place's base into its branch.
    Take,
}

impl HeadFor {
    /// The act in one word, as a log names it: `launch`, `move`, `submit`
    /// or `take`.
    pub fn word(self) -> &'static str {
        match self {
            HeadFor::Launch => "launch",
            HeadFor::Move => "move",
            HeadFor::Submit => "submit",
            HeadFor::Take => "take",
        }
    }
}

impl fmt::Display for HeadFor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// The head of a branch on a remote, read for an act, as
/// [`crate::OriginBranch`] is for `origin` as the copy holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteHead {
    /// The branch's head on the remote, now.
    At { revision: Revision },
    /// The repository has no such remote.
    NoRemote,
    /// The remote holds no such branch.
    Lacks,
    /// The head could not be read, in the fetcher's words: the remote's,
    /// with the age of the copy, or why the fetcher could not be asked.
    Refused { reason: String },
}

/// The host's fetcher, bound once for the host by the profile its
/// configuration names, never guessed and never a repository's
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed,
/// flume-reads-each-acts-base-through-the-fetcher-its-host-names).
pub trait Fetcher: Send + Sync {
    /// The head of `branch` on `remote` of `repository` now, for `act`:
    /// the one call to a remote that an act makes for its base, and never
    /// one a read makes (a-host-fetches-only-for-an-act-even-under-load).
    fn head(&self, repository: &str, remote: &str, branch: &str, act: HeadFor) -> RemoteHead;

    /// A launch's ask that the host's copy record `origin`'s default
    /// branch where it names none, made only where the copy names none:
    /// recorded once the remote answered, or refused in the fetcher's
    /// words. A repository with no `origin` is answered recorded with no
    /// call (a-host-fetches-only-for-an-act-even-under-load).
    fn record_default_branch(&self, repository: &str) -> Result<(), String>;

    /// The age of each remote's copy of `repository` that the fetcher
    /// keeps, with no call to a remote: what status gives for a repository
    /// whose binding names no merge queue
    /// (a-host-fetches-only-for-an-act-even-under-load).
    fn copies(&self, repository: &str) -> CopiesRead;

    /// The one-line command that has the host's fetcher bring the host's
    /// copy of a repository up from its remotes, run in a place's
    /// worktree, where the host's fetcher is a resident other than flume;
    /// none where flume fetches for itself. Forming it asks nothing and
    /// runs nothing. Each profile states it, with no default, since it
    /// says whether flume fetches for itself
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    fn refresh(&self) -> Option<String>;
}
