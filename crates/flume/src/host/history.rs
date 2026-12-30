//! Git's history, read in flume's own process by the [`Reader`], with no
//! git process (flumes-reads-start-no-git-process): a branch's head, a
//! commit since a start, the commits since, the newest commit touching a
//! path and a path in a commit since, each as git's default
//! simplification of history reads it, the refs of many branches at once,
//! the repository's common git
//! directory, its default branch as the host's copy holds it, origin's
//! URL as configured, a revision's files, the newest commit that two
//! revisions both hold, whether two hold the same files, and a branch
//! name's validity. A
//! revision the reader cannot read holds nothing since and touches
//! nothing. It makes no call to a remote and starts no git: the host's
//! fetcher reads a branch on a remote for an act and records a default
//! branch the copy lacks
//! (flume-reads-whether-a-host-runs-sluice-from-one-fact,
//! a-host-fetches-only-for-an-act-even-under-load).

use crate::git::{valid_branch, Reader, REMOTE};
use flume_seams::{BranchRefs, History, OriginBranch, Revision, Touch};
use std::collections::{BTreeMap, BTreeSet};

/// The core's reading of git's history, in flume's own process, with no
/// git process and no call to a remote.
#[derive(Clone, Debug, Default)]
pub struct GitHistory;

impl GitHistory {
    /// git's history, read in flume's own process.
    pub fn new() -> GitHistory {
        GitHistory
    }
}

impl History for GitHistory {
    fn head(&self, repository: &str, branch: &str) -> Option<Revision> {
        Reader::at(repository)
            .commit(&format!("refs/heads/{branch}"))
            .ok()
            .map(Revision::new)
    }

    fn branch_held(&self, repository: &str, branch: &str) -> Result<Option<Revision>, String> {
        let held = Reader::at(repository).reference(&format!("refs/heads/{branch}"))?;
        Ok(held.map(Revision::new))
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

    fn refs_held(
        &self,
        repository: &str,
        branches: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, BranchRefs>, String> {
        let read = Reader::at(repository).refs_of(branches)?;
        let revisions = |refs: BTreeMap<String, Result<String, String>>| {
            let refs = refs.into_iter();
            refs.map(|(name, commit)| (name, commit.map(Revision::new)))
                .collect()
        };
        Ok(read
            .into_iter()
            .map(|(branch, refs)| (branch, revisions(refs)))
            .collect())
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

    fn merge_base(&self, repository: &str, a: &Revision, b: &Revision) -> Option<Revision> {
        Reader::at(repository)
            .merge_base(&a.0, &b.0)
            .ok()?
            .map(Revision::new)
    }

    fn same_files(&self, repository: &str, a: &Revision, b: &Revision) -> Option<bool> {
        Reader::at(repository).same_files(&a.0, &b.0).ok()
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

    fn valid_branch(&self, name: &str) -> bool {
        valid_branch(name)
    }
}
