//! Git's history, which the core reads beside the seams. It is no seam:
//! every repository flume serves is a git repository.

use crate::Revision;
use serde::{Deserialize, Serialize};

/// The newest commit at a head touching a path, and whether it was made
/// since a start head.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Touch {
    pub commit: Revision,
    pub since: bool,
}

/// A branch as the repository's remote `origin` holds it, read after
/// flume's own fetch of it, or as the host's copy holds it
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OriginBranch {
    /// `origin/<branch>` as the fetch, or the copy, left it.
    At { revision: Revision },
    /// The repository has no remote `origin`.
    NoOrigin,
    /// `origin` holds no such branch, or the copy holds none of it.
    Lacks,
    /// The read failed for another cause, in git's words.
    Refused { reason: String },
}

/// What the core reads of git's history. Every answer is about the
/// repository as it stands when asked.
pub trait History: Send + Sync {
    /// The branch's head, if the branch exists.
    fn head(&self, repository: &str, branch: &str) -> Option<Revision>;

    /// The branch at the repository's `origin`, fetched first, so a copy
    /// of it the host holds is never read in its place: a call to the
    /// remote, which an act alone makes, a launch's base or a checkout
    /// cut or moved to its base, and never status or any other read
    /// (a-host-fetches-only-for-an-act-even-under-load).
    fn origin_branch(&self, repository: &str, branch: &str) -> OriginBranch;

    /// The branch at the repository's `origin` as the host's copy holds
    /// it, `refs/remotes/origin/<branch>` as the last fetch left it, with
    /// no call to the remote: `Lacks` where the copy holds no such ref,
    /// `NoOrigin` where the repository has no `origin`. A read, which an
    /// offer's decision makes in place of a fetch
    /// (flumes-reads-start-no-git-process,
    /// a-host-fetches-only-for-an-act-even-under-load).
    fn origin_held(&self, repository: &str, branch: &str) -> OriginBranch;

    /// The repository's `remote.origin.url` as its configuration holds
    /// it, a folder holding a bare repository beside its worktrees read
    /// by the bare repository's, never rewritten by
    /// `url.<base>.insteadOf`; none when it has no `origin` or git
    /// cannot say. The core reads a repository's address from it and
    /// keeps nothing else of it, since a URL may carry a user and a
    /// token.
    fn origin_url(&self, repository: &str) -> Option<String>;

    /// Whether `head` holds a commit `start` does not: `head` reaches it
    /// and `start` does not.
    fn holds_since(&self, repository: &str, head: &Revision, start: &Revision) -> bool;

    /// The commits `head` holds that `start` does not, newest first.
    fn commits_since(&self, repository: &str, head: &Revision, start: &Revision) -> Vec<Revision>;

    /// The newest commit at `head` touching `path`, and whether it was
    /// made since `start`.
    fn newest_touching(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> Option<Touch>;

    /// The path of every file `revision` holds, in path order; nothing
    /// for a revision the repository does not hold.
    fn files(&self, repository: &str, revision: &Revision) -> Vec<String>;
    /// Whether `path` is in a commit at `head` made since `start`.
    fn in_commit_since(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> bool;

    /// The repository's common git directory, by its absolute path, from
    /// which its id is taken; none when git cannot say.
    fn common_dir(&self, repository: &str) -> Option<String>;

    /// The repository's default branch, as the host's copy holds it, with
    /// no call to a remote; where git names none, the words saying why, as
    /// a copy whose `origin/HEAD` is unset gives them
    /// (a-host-fetches-only-for-an-act-even-under-load).
    fn default_branch(&self, repository: &str) -> Result<String, String>;

    /// A branch the host's copy names, read with no call to a remote and
    /// no git process: the branch the repository's own `HEAD` names where
    /// it, or origin's copy of it, holds a commit; else the first by name
    /// of origin's branches the copy holds; else the first of its own;
    /// none where the copy holds no branch. What an offer's decision
    /// reads its binding at where the copy names no default branch
    /// (flumes-reads-start-no-git-process).
    fn named_branch(&self, repository: &str) -> Option<String>;

    /// The repository's default branch recorded in the host's copy from
    /// its `origin`, then read from the copy as
    /// [`History::default_branch`] reads it: a call to the remote, which
    /// a launch alone makes, never an offer's decision, and only where
    /// the copy names no default branch, so every later read finds it
    /// with no call. Refused with the remote's words and the command that
    /// records it with no call, `git -C <git directory> remote set-head
    /// origin <branch>`; a repository with no `origin` makes no call and
    /// is answered as [`History::default_branch`] answers it
    /// (a-host-fetches-only-for-an-act-even-under-load,
    /// flumes-reads-start-no-git-process).
    fn record_default_branch(&self, repository: &str) -> Result<String, String>;

    /// Whether `name` is a valid branch name.
    fn valid_branch(&self, name: &str) -> bool;
}
