//! Git's history, read in flume's own process by the [`Reader`], with no
//! git process (flumes-reads-start-no-git-process): a branch's head, a
//! commit since a start, the commits since, the newest commit touching a
//! path and a path in a commit since, each as git's default
//! simplification of history reads it, the repository's common git
//! directory, its default branch as the host's copy holds it, origin's
//! URL as configured, a revision's files and a branch name's validity. A
//! revision the reader cannot read holds nothing since and touches
//! nothing. A branch at origin and the record of a default branch the
//! copy lacks alone start git: the branch's `fetch`, and `ls-remote
//! --exit-code` telling a branch origin lacks from a fetch that failed,
//! and the record's `fetch` of each branch of `origin`, calls to the
//! remote that an act alone makes
//! (a-host-fetches-only-for-an-act-even-under-load), each through the
//! child call the history holds
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call).

use crate::git::{valid_branch, ChildCall, Git, Reader, REMOTE};
use flume_seams::{History, OriginBranch, Revision, Touch};
use std::fmt;

/// The core's reading of git's history, in flume's own process, and the
/// child call each git process of its calls to a remote starts through.
#[derive(Clone)]
pub struct GitHistory {
    calls: ChildCall,
}

impl fmt::Debug for GitHistory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GitHistory").finish_non_exhaustive()
    }
}

impl GitHistory {
    /// git's history, each of its git processes started through `calls`.
    pub fn new(calls: ChildCall) -> GitHistory {
        GitHistory { calls }
    }

    /// The repository `repository` names, its git run through the child
    /// call.
    fn git(&self, repository: &str) -> Git {
        Git::at(repository, &self.calls)
    }
}

impl History for GitHistory {
    fn head(&self, repository: &str, branch: &str) -> Option<Revision> {
        Reader::at(repository)
            .commit(&format!("refs/heads/{branch}"))
            .ok()
            .map(Revision::new)
    }

    /// `git fetch origin +refs/heads/<branch>:refs/remotes/origin/<branch>`
    /// and the branch at its tracking ref; where the fetch fails, origin
    /// lacks the branch only where `ls-remote --exit-code` exits 2, and a
    /// tracking ref left by an earlier fetch is never read
    /// (a-place-is-a-worktree-on-its-own-branch-cut-from-its-bases-current-revision).
    /// The one read of the history that starts git, since it calls the
    /// remote, and an act alone makes it.
    fn origin_branch(&self, repository: &str, branch: &str) -> OriginBranch {
        let reader = Reader::at(repository);
        match reader.remotes() {
            Ok(remotes) if remotes.iter().any(|remote| remote == REMOTE) => {}
            Ok(_) => return OriginBranch::NoOrigin,
            Err(reason) => return OriginBranch::Refused { reason },
        }
        let git = self.git(repository);
        let tracking = match git.fetch_branch(REMOTE, branch) {
            Ok(tracking) => tracking,
            Err(reason) => {
                return match git.remote_holds(REMOTE, branch) {
                    Ok(false) => OriginBranch::Lacks,
                    Ok(true) | Err(_) => OriginBranch::Refused { reason },
                }
            }
        };
        match reader.commit(&tracking) {
            Ok(revision) => OriginBranch::At {
                revision: Revision::new(revision),
            },
            Err(reason) => OriginBranch::Refused { reason },
        }
    }

    /// `refs/remotes/origin/<branch>` as the host's copy holds it, read in
    /// flume's own process with no call to the remote.
    fn origin_held(&self, repository: &str, branch: &str) -> OriginBranch {
        let reader = Reader::at(repository);
        match reader.remotes() {
            Ok(remotes) if remotes.iter().any(|remote| remote == REMOTE) => {}
            Ok(_) => return OriginBranch::NoOrigin,
            Err(reason) => return OriginBranch::Refused { reason },
        }
        match reader.reference(&format!("refs/remotes/{REMOTE}/{branch}")) {
            Ok(Some(revision)) => OriginBranch::At {
                revision: Revision::new(revision),
            },
            Ok(None) => OriginBranch::Lacks,
            Err(reason) => OriginBranch::Refused { reason },
        }
    }

    /// `remote.origin.url` as the configuration holds it, where `git
    /// remote get-url` would rewrite it by `url.<base>.insteadOf`; none
    /// where the configuration gives none
    /// (each-place-runs-in-one-stream-that-the-host-declares).
    fn origin_url(&self, repository: &str) -> Option<String> {
        let url = Reader::at(repository)
            .config(&format!("remote.{REMOTE}.url"))
            .ok()??;
        let url = url.trim_end_matches(['\n', '\r']);
        (!url.is_empty()).then(|| url.to_string())
    }

    fn holds_since(&self, repository: &str, head: &Revision, start: &Revision) -> bool {
        // `head` holds a commit `start` lacks exactly where it is not
        // `start`'s ancestor.
        Reader::at(repository).ancestor(&head.0, &start.0) == Ok(false)
    }

    fn commits_since(&self, repository: &str, head: &Revision, start: &Revision) -> Vec<Revision> {
        Reader::at(repository)
            .between(&start.0, &head.0)
            .map(|commits| commits.into_iter().map(Revision::new).collect())
            .unwrap_or_default()
    }

    /// The newest commit at `head` touching `path`, as `git log -1 <head>
    /// -- <path>` gives it, with git's default simplification of history,
    /// and whether `start` lacks it.
    fn newest_touching(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> Option<Touch> {
        let reader = Reader::at(repository);
        let commit = reader.newest_touching(&head.0, path).ok()??;
        let since = reader.ancestor(&commit, &start.0) == Ok(false);
        Some(Touch {
            commit: Revision::new(commit),
            since,
        })
    }

    /// Whether `git log <start>..<head> -- <path>` names a commit, with
    /// git's default simplification of history.
    fn in_commit_since(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> bool {
        Reader::at(repository)
            .touched_since(&start.0, &head.0, path)
            .unwrap_or(false)
    }

    /// Every file of the revision, as `git ls-tree -r --name-only` lists
    /// them; nothing where the revision cannot be read.
    fn files(&self, repository: &str, revision: &Revision) -> Vec<String> {
        Reader::at(repository)
            .paths(&revision.0)
            .unwrap_or_default()
    }

    fn common_dir(&self, repository: &str) -> Option<String> {
        Reader::at(repository).common_dir().ok()
    }

    /// The remote `origin`'s default branch as the host's copy holds it,
    /// `origin/HEAD`, where the repository has the remote, else the one its
    /// common git directory's `HEAD` names, as a bare repository beside its
    /// worktrees holds it, and never a branch that names no commit; with no
    /// call to a remote (a-host-fetches-only-for-an-act-even-under-load);
    /// where it names none, the reader's words, which name the command
    /// that records it with no call.
    fn default_branch(&self, repository: &str) -> Result<String, String> {
        let common = Reader::at(repository).common_dir()?;
        Reader::at(&common).default_branch()
    }

    /// A branch the copy names, read in the common git directory as the
    /// default branch is, with no git process.
    fn named_branch(&self, repository: &str) -> Option<String> {
        let common = Reader::at(repository).common_dir().ok()?;
        Reader::at(&common).named_branch().ok()
    }

    /// `git fetch origin` of each of its branches with
    /// `followRemoteHEAD=create`, in the common git directory, which sets
    /// `origin/HEAD` where the copy lacks it; then the default branch read
    /// as [`GitHistory::default_branch`] reads it
    /// (a-host-fetches-only-for-an-act-even-under-load).
    fn record_default_branch(&self, repository: &str) -> Result<String, String> {
        let common = Reader::at(repository).common_dir()?;
        self.git(&common).record_default_branch()
    }

    fn valid_branch(&self, name: &str) -> bool {
        valid_branch(name)
    }
}
