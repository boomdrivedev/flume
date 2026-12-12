//! Git's history, read through `git` in the repository: `rev-parse` for a
//! head, `merge-base --is-ancestor` for a commit since a start,
//! `rev-list <start>..<head>` for the commits since,
//! `log -1 --format=%H -- <path>` for the newest commit touching a path,
//! `log <start>..<head> -- <path>` for a path in a commit since,
//! `rev-parse --git-common-dir` for the repository's common git
//! directory, `symbolic-ref` for its default branch, `fetch` of each
//! branch of `origin` for the record of a default branch the copy lacks,
//! `check-ref-format --branch`, and `fetch` from `origin` for a branch
//! as origin holds it, `ls-remote --exit-code` telling a branch origin
//! lacks from a fetch that failed, and `config --get remote.origin.url`
//! for origin's URL as configured, and `ls-tree -r` for a revision's
//! files. A revision git cannot read holds nothing since and touches
//! nothing.

use crate::git::{ChildCall, Git, REMOTE};
use flume_seams::{History, OriginBranch, Revision, Touch};
use std::fmt;

/// The core's reading of git's history, through git, each git process
/// started through the child call it holds
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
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

/// Whether `commit` is an ancestor of `of`, or `of` itself; none where
/// git cannot say.
fn ancestor(git: &Git, commit: &str, of: &str) -> Option<bool> {
    git.answer(&["merge-base", "--is-ancestor", commit, of])
        .ok()
}

impl History for GitHistory {
    fn head(&self, repository: &str, branch: &str) -> Option<Revision> {
        self.git(repository)
            .commit(&format!("refs/heads/{branch}"))
            .ok()
            .map(Revision::new)
    }

    /// `git fetch origin +refs/heads/<branch>:refs/remotes/origin/<branch>`
    /// and the branch at its tracking ref; where the fetch fails, origin
    /// lacks the branch only where `ls-remote --exit-code` exits 2, and a
    /// tracking ref left by an earlier fetch is never read
    /// (a-place-is-a-worktree-on-its-own-branch-cut-from-its-bases-current-revision).
    fn origin_branch(&self, repository: &str, branch: &str) -> OriginBranch {
        let git = self.git(repository);
        match git.remotes() {
            Ok(remotes) if remotes.iter().any(|remote| remote == REMOTE) => {}
            Ok(_) => return OriginBranch::NoOrigin,
            Err(reason) => return OriginBranch::Refused { reason },
        }
        let tracking = match git.fetch_branch(REMOTE, branch) {
            Ok(tracking) => tracking,
            Err(reason) => {
                return match git.remote_holds(REMOTE, branch) {
                    Ok(false) => OriginBranch::Lacks,
                    Ok(true) | Err(_) => OriginBranch::Refused { reason },
                }
            }
        };
        match git.commit(&tracking) {
            Ok(revision) => OriginBranch::At {
                revision: Revision::new(revision),
            },
            Err(reason) => OriginBranch::Refused { reason },
        }
    }

    /// `refs/remotes/origin/<branch>` as the host's copy holds it, with no
    /// call to the remote: none where the repository has no `origin`, and
    /// lacking where the copy holds no such tracking ref, as before any
    /// fetch of it (a-host-fetches-only-for-an-act-even-under-load).
    fn origin_branch_held(&self, repository: &str, branch: &str) -> OriginBranch {
        let git = self.git(repository);
        match git.remotes() {
            Ok(remotes) if remotes.iter().any(|remote| remote == REMOTE) => {}
            Ok(_) => return OriginBranch::NoOrigin,
            Err(reason) => return OriginBranch::Refused { reason },
        }
        match git.commit(&format!("refs/remotes/{REMOTE}/{branch}")) {
            Ok(revision) => OriginBranch::At {
                revision: Revision::new(revision),
            },
            Err(_) => OriginBranch::Lacks,
        }
    }

    /// `git config --get remote.origin.url`, which reads the URL as the
    /// configuration holds it where `remote get-url` would rewrite it by
    /// `url.<base>.insteadOf`; none where git answers nothing
    /// (each-place-runs-in-one-stream-that-the-host-declares).
    fn origin_url(&self, repository: &str) -> Option<String> {
        let url = self
            .git(repository)
            .text(&["config", "--get", &format!("remote.{REMOTE}.url")])
            .ok()?;
        let url = url.trim_end_matches(['\n', '\r']);
        (!url.is_empty()).then(|| url.to_string())
    }

    fn holds_since(&self, repository: &str, head: &Revision, start: &Revision) -> bool {
        // `head` holds a commit `start` lacks exactly where it is not
        // `start`'s ancestor.
        ancestor(&self.git(repository), &head.0, &start.0) == Some(false)
    }

    fn commits_since(&self, repository: &str, head: &Revision, start: &Revision) -> Vec<Revision> {
        self.git(repository)
            .text(&["rev-list", &format!("{}..{}", start.0, head.0)])
            .map(|commits| commits.lines().map(Revision::new).collect())
            .unwrap_or_default()
    }

    fn newest_touching(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> Option<Touch> {
        let git = self.git(repository);
        let commit = git
            .text(&["log", "-1", "--format=%H", &head.0, "--", path])
            .ok()?
            .trim()
            .to_string();
        if commit.is_empty() {
            return None;
        }
        let since = ancestor(&git, &commit, &start.0) == Some(false);
        Some(Touch {
            commit: Revision::new(commit),
            since,
        })
    }

    fn in_commit_since(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> bool {
        self.git(repository)
            .text(&[
                "log",
                "--format=%H",
                &format!("{}..{}", start.0, head.0),
                "--",
                path,
            ])
            .is_ok_and(|commits| !commits.trim().is_empty())
    }

    /// `git ls-tree -r -z --name-only <revision>`, each path as git gives
    /// it; nothing where git cannot read the revision.
    fn files(&self, repository: &str, revision: &Revision) -> Vec<String> {
        self.git(repository)
            .text(&["ls-tree", "-r", "-z", "--name-only", &revision.0])
            .map(|files| {
                files
                    .split('\0')
                    .filter(|path| !path.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn common_dir(&self, repository: &str) -> Option<String> {
        self.git(repository).common_dir().ok()
    }

    /// The remote `origin`'s default branch as the host's copy holds it,
    /// `origin/HEAD`, where the repository has the remote, else the one its
    /// common git directory's `HEAD` names, as a bare repository beside its
    /// worktrees holds it, and never a branch that names no commit; with no
    /// call to a remote (a-host-fetches-only-for-an-act-even-under-load).
    /// Where git names none, its words say why.
    fn default_branch(&self, repository: &str) -> Result<String, String> {
        let common = self.git(repository).common_dir()?;
        self.git(&common).default_branch()
    }

    /// `git fetch origin` of each of its branches with
    /// `followRemoteHEAD=create`, in the common git directory, which sets
    /// `origin/HEAD` where the copy lacks it; then the default branch read
    /// as [`GitHistory::default_branch`] reads it
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks).
    fn record_default_branch(&self, repository: &str) -> Result<String, String> {
        let common = self.git(repository).common_dir()?;
        self.git(&common).record_default_branch()
    }

    fn valid_branch(&self, name: &str) -> bool {
        !name.is_empty() && self.git("/").holds(&["check-ref-format", "--branch", name])
    }
}
