//! Git's history, which the core reads beside the seams. It is no seam:
//! every repository flume serves is a git repository. It reads the host's
//! copy and makes no call to a remote: the host's fetcher makes each one
//! (flume-reads-whether-a-host-runs-sluice-from-one-fact).

use crate::Revision;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The newest commit at a head touching a path, and whether it was made
/// since a start head.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Touch {
    pub commit: Revision,
    pub since: bool,
}

/// A branch as the host's copy of the repository's remote `origin` holds
/// it, with no call to the remote
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin,
/// flumes-reads-start-no-git-process).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OriginBranch {
    /// `origin/<branch>` as the copy holds it.
    At { revision: Revision },
    /// The repository has no remote `origin`.
    NoOrigin,
    /// `origin` holds no such branch, or the copy holds none of it.
    Lacks,
    /// The read failed for another cause, in git's words.
    Refused { reason: String },
}

/// Each ref of one branch that the host's copy holds, the repository's own and
/// each remote's, by its full name, with the commit that it names, or why that
/// ref could not be read.
pub type BranchRefs = BTreeMap<String, Result<Revision, String>>;

/// What the core reads of git's history. Every answer is about the
/// repository as it stands when asked.
pub trait History: Send + Sync {
    /// The branch's head, if the branch exists.
    fn head(&self, repository: &str, branch: &str) -> Option<Revision>;

    /// The branch's head: none where the repository holds no such branch, or
    /// why it could not be read. So a branch that is gone is told from one
    /// that cannot be read now, which [`History::head`] gives alike.
    fn branch_held(&self, repository: &str, branch: &str) -> Result<Option<Revision>, String>;

    /// The branch at the repository's `origin` as the host's copy holds
    /// it, `refs/remotes/origin/<branch>` as the last fetch left it, with
    /// no call to the remote: `Lacks` where the copy holds no such ref,
    /// `NoOrigin` where the repository has no `origin`. A read, which an
    /// offer's decision makes in place of a fetch
    /// (flumes-reads-start-no-git-process,
    /// a-host-fetches-only-for-an-act-even-under-load).
    fn origin_held(&self, repository: &str, branch: &str) -> OriginBranch;

    /// The refs of each of `branches`, by the branch, from one read of the
    /// repository, with no call to a remote and no worktree opened: a branch
    /// that the copy holds no ref of has none, and a ref that could not be read
    /// says why beside those that could. Or why the repository could not be
    /// read. What flume host's look compares each minute
    /// (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
    fn refs_held(
        &self,
        repository: &str,
        branches: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, BranchRefs>, String>;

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

    /// The newest commit that both `a` and `b` hold; none where they hold
    /// none in common, or where either cannot be read. A read, which calls
    /// no remote and starts no git process
    /// (flumes-reads-start-no-git-process).
    fn merge_base(&self, repository: &str, a: &Revision, b: &Revision) -> Option<Revision>;

    /// Whether `a` and `b` hold the same files, each file's path, content
    /// and mode, however their commits differ; none where either cannot be
    /// read. A read, as [`History::merge_base`] is.
    fn same_files(&self, repository: &str, a: &Revision, b: &Revision) -> Option<bool>;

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

    /// Whether `name` is a valid branch name.
    fn valid_branch(&self, name: &str) -> bool;
}
