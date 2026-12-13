use crate::{lock, Log};
use flume_seams::{History, OriginBranch, Revision, Touch};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// The repositories' branches and commits, which the fake place, history,
/// change and merge queue share as real ones share git.
#[derive(Default)]
pub struct FakeGit {
    state: Mutex<GitState>,
}

#[derive(Default)]
struct GitState {
    next: u64,
    commits: BTreeMap<Revision, Node>,
    branches: BTreeMap<(String, String), Revision>,
    /// Commits whose change their base holds by another commit
    /// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
    applied: BTreeSet<Revision>,
    /// A branch's head moved once a number of further reads of it are
    /// made: a commit landing while the core reads
    /// (a-deliverable-counts-only-when-made-since-its-stage-started).
    moves: BTreeMap<(String, String), (usize, Revision)>,
    /// Each repository's default branch: the branch it was first made
    /// with, unless set.
    defaults: BTreeMap<String, String>,
    /// Each repository's remote `origin`: the branches it holds, or why a
    /// fetch of it fails; a repository named here by none has no origin.
    origins: BTreeMap<String, Result<BTreeMap<String, Revision>, String>>,
    /// Each repository's `remote.origin.url` as its configuration would
    /// hold it; a repository named here by none has none.
    origin_urls: BTreeMap<String, String>,
    /// The repositories whose copy names no default branch of `origin`
    /// until a record of it.
    unrecorded: BTreeSet<String>,
    /// The host's copy of each repository's `origin`, each branch as the
    /// last fetch of it left it.
    copies: BTreeMap<(String, String), Revision>,
}

struct Node {
    parents: Vec<Revision>,
    touches: Vec<String>,
}

impl FakeGit {
    pub fn new() -> Arc<FakeGit> {
        Arc::new(FakeGit::default())
    }

    fn node(state: &mut GitState, parents: Vec<Revision>, touches: &[&str]) -> Revision {
        state.next += 1;
        let revision = Revision(format!("c{}", state.next));
        state.commits.insert(
            revision.clone(),
            Node {
                parents,
                touches: touches.iter().map(|path| path.to_string()).collect(),
            },
        );
        revision
    }

    /// A repository with `branch` at a first commit.
    pub fn init(&self, repository: &str, branch: &str) -> Revision {
        let mut state = lock(&self.state);
        let revision = Self::node(&mut state, vec![], &[]);
        state
            .branches
            .insert((repository.into(), branch.into()), revision.clone());
        state
            .defaults
            .entry(repository.into())
            .or_insert_with(|| branch.into());
        revision
    }

    /// The repository's default branch made `branch`.
    pub fn set_default_branch(&self, repository: &str, branch: &str) {
        lock(&self.state)
            .defaults
            .insert(repository.into(), branch.into());
    }

    /// The repository's default branch as its copy names it: the one it
    /// was made with, and none while its copy names no default branch of
    /// `origin`.
    pub fn default_branch(&self, repository: &str) -> Option<String> {
        let state = lock(&self.state);
        if state.unrecorded.contains(repository) {
            return None;
        }
        state.defaults.get(repository).cloned()
    }

    /// A branch the repository's copy names, as git's history reads it
    /// with no process: the branch its own `HEAD` names, the one it was
    /// made with, whether or not its copy names a default branch of
    /// `origin`; else the first by name of its branches.
    pub fn named_branch(&self, repository: &str) -> Option<String> {
        let state = lock(&self.state);
        state.defaults.get(repository).cloned().or_else(|| {
            state
                .branches
                .keys()
                .find(|(named, _)| named == repository)
                .map(|(_, branch)| branch.clone())
        })
    }

    /// The repository's copy made to name no default branch of its
    /// `origin`, as a repository made by `git init` and a push holds it;
    /// the repository is given an `origin` holding no branch where it has
    /// none, and one out of reach stays so.
    pub fn default_unrecorded(&self, repository: &str) {
        let mut state = lock(&self.state);
        state
            .origins
            .entry(repository.into())
            .or_insert_with(|| Ok(BTreeMap::new()));
        state.unrecorded.insert(repository.into());
    }

    /// The repository's default branch recorded in its copy from its
    /// `origin`, as a fetch of it sets `origin/HEAD`: the one it was made
    /// with, the copy holding each of origin's branches as the fetch found
    /// it. Refused, the copy left naming none, where a fetch of `origin`
    /// fails, with the reason [`FakeGit::origin_fails`] gave and the
    /// command that records it with no call. A repository with no
    /// `origin` makes no call and is answered as git's history answers it,
    /// the branch its `HEAD` names, where it was made with one.
    pub fn record_default_branch(&self, repository: &str) -> Result<String, String> {
        let mut state = lock(&self.state);
        let unrecorded = |reason: &str| {
            format!(
                "{reason}; `git -C {repository}/.git remote set-head origin <branch>` records it with no call"
            )
        };
        let fetched = match state.origins.get(repository) {
            None => {
                return state
                    .defaults
                    .get(repository)
                    .cloned()
                    .ok_or_else(|| "it has no remote, and its HEAD names no branch".into())
            }
            Some(Err(reason)) => return Err(unrecorded(reason)),
            Some(Ok(branches)) => branches.clone(),
        };
        // The record's fetch takes each of origin's branches to the copy.
        for (fetched, revision) in fetched {
            state
                .copies
                .insert((repository.to_string(), fetched), revision);
        }
        let Some(branch) = state.defaults.get(repository).cloned() else {
            return Err(unrecorded("the fetch of origin set no origin/HEAD"));
        };
        state.unrecorded.remove(repository);
        Ok(branch)
    }

    /// A commit on `branch` over its head, touching `touches`.
    pub fn commit(&self, repository: &str, branch: &str, touches: &[&str]) -> Revision {
        let mut state = lock(&self.state);
        let key = (repository.to_string(), branch.to_string());
        let parents = state.branches.get(&key).cloned().into_iter().collect();
        let revision = Self::node(&mut state, parents, touches);
        state.branches.insert(key, revision.clone());
        revision
    }

    /// `branch` made to point at `revision`, made or moved.
    pub fn set_branch(&self, repository: &str, branch: &str, revision: &Revision) {
        lock(&self.state)
            .branches
            .insert((repository.into(), branch.into()), revision.clone());
    }

    /// The repository given a remote `origin` holding no branch, where it
    /// has none.
    pub fn add_origin(&self, repository: &str) {
        let mut state = lock(&self.state);
        let origin = state
            .origins
            .entry(repository.into())
            .or_insert_with(|| Ok(BTreeMap::new()));
        if origin.is_err() {
            *origin = Ok(BTreeMap::new());
        }
    }

    /// The repository's `origin` holding `branch` at `revision`, a commit
    /// the repository holds, as a fetch would leave it.
    pub fn set_origin(&self, repository: &str, branch: &str, revision: &Revision) {
        self.add_origin(repository);
        let mut state = lock(&self.state);
        if let Some(Ok(branches)) = state.origins.get_mut(repository) {
            branches.insert(branch.into(), revision.clone());
        }
        state
            .copies
            .insert((repository.into(), branch.into()), revision.clone());
    }

    /// The repository's `remote.origin.url` made `url`, as written.
    pub fn set_origin_url(&self, repository: &str, url: &str) {
        lock(&self.state)
            .origin_urls
            .insert(repository.into(), url.into());
    }

    /// The repository's `remote.origin.url` removed, as removing `origin`
    /// leaves it.
    pub fn remove_origin_url(&self, repository: &str) {
        lock(&self.state).origin_urls.remove(repository);
    }

    /// The repository's `remote.origin.url`, as it was last set.
    pub fn origin_url(&self, repository: &str) -> Option<String> {
        lock(&self.state).origin_urls.get(repository).cloned()
    }

    /// Every fetch of the repository's `origin` fails with `reason`.
    pub fn origin_fails(&self, repository: &str, reason: &str) {
        lock(&self.state)
            .origins
            .insert(repository.into(), Err(reason.into()));
    }

    /// `branch` as the repository's `origin` holds it, fetched: the
    /// host's copy of it left as the fetch found it.
    pub fn origin_branch(&self, repository: &str, branch: &str) -> OriginBranch {
        let mut state = lock(&self.state);
        let fetched = match state.origins.get(repository) {
            None => OriginBranch::NoOrigin,
            Some(Err(reason)) => OriginBranch::Refused {
                reason: reason.clone(),
            },
            Some(Ok(branches)) => match branches.get(branch) {
                Some(revision) => OriginBranch::At {
                    revision: revision.clone(),
                },
                None => OriginBranch::Lacks,
            },
        };
        if let OriginBranch::At { revision } = &fetched {
            state
                .copies
                .insert((repository.into(), branch.into()), revision.clone());
        }
        fetched
    }

    /// `branch` at the repository's `origin` as the host's copy holds it,
    /// with no fetch: as the last fetch of it left it.
    pub fn origin_held(&self, repository: &str, branch: &str) -> OriginBranch {
        let state = lock(&self.state);
        if !state.origins.contains_key(repository) {
            return OriginBranch::NoOrigin;
        }
        match state
            .copies
            .get(&(repository.to_string(), branch.to_string()))
        {
            Some(revision) => OriginBranch::At {
                revision: revision.clone(),
            },
            None => OriginBranch::Lacks,
        }
    }

    pub fn delete_branch(&self, repository: &str, branch: &str) {
        lock(&self.state)
            .branches
            .remove(&(repository.to_string(), branch.to_string()));
    }

    pub fn branch_head(&self, repository: &str, branch: &str) -> Option<Revision> {
        lock(&self.state)
            .branches
            .get(&(repository.to_string(), branch.to_string()))
            .cloned()
    }

    /// A merge of `from` into `target`: a commit on `target` whose
    /// parents are its head and `from`.
    pub fn merge(&self, repository: &str, target: &str, from: &Revision) -> Revision {
        let mut state = lock(&self.state);
        let key = (repository.to_string(), target.to_string());
        let mut parents: Vec<Revision> = state.branches.get(&key).cloned().into_iter().collect();
        parents.push(from.clone());
        let revision = Self::node(&mut state, parents, &[]);
        state.branches.insert(key, revision.clone());
        revision
    }

    /// The base holds `commit`'s change by a commit of its own, as a
    /// change applied by hand or squashed in
    /// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
    pub fn apply(&self, commit: &Revision) {
        lock(&self.state).applied.insert(commit.clone());
    }

    /// After `reads` further reads of its head, `branch` moves to
    /// `revision`.
    pub fn move_after_reads(
        &self,
        repository: &str,
        branch: &str,
        reads: usize,
        revision: &Revision,
    ) {
        lock(&self.state).moves.insert(
            (repository.into(), branch.into()),
            (reads, revision.clone()),
        );
    }

    fn reachable(state: &GitState, from: &Revision) -> BTreeSet<Revision> {
        let mut seen = BTreeSet::new();
        let mut todo = vec![from.clone()];
        while let Some(revision) = todo.pop() {
            if seen.insert(revision.clone()) {
                if let Some(node) = state.commits.get(&revision) {
                    todo.extend(node.parents.iter().cloned());
                }
            }
        }
        seen
    }

    /// The commits `head` reaches and `start` does not, newest first.
    pub fn since(&self, head: &Revision, start: &Revision) -> Vec<Revision> {
        let state = lock(&self.state);
        Self::since_in(&state, head, start)
    }

    fn since_in(state: &GitState, head: &Revision, start: &Revision) -> Vec<Revision> {
        let before = Self::reachable(state, start);
        let mut commits: Vec<Revision> = Self::reachable(state, head)
            .into_iter()
            .filter(|revision| !before.contains(revision))
            .collect();
        commits.sort_by_key(|revision| std::cmp::Reverse(Self::number(revision)));
        commits
    }

    fn number(revision: &Revision) -> u64 {
        revision.0.trim_start_matches('c').parse().unwrap_or(0)
    }

    /// The commits of `branch` whose change `base` lacks.
    pub fn lacking(&self, repository: &str, branch: &str, base: &str) -> Vec<Revision> {
        let state = lock(&self.state);
        let key = |name: &str| (repository.to_string(), name.to_string());
        let (Some(head), Some(base)) = (
            state.branches.get(&key(branch)),
            state.branches.get(&key(base)),
        ) else {
            return vec![];
        };
        Self::since_in(&state, head, base)
            .into_iter()
            .filter(|revision| {
                !state.applied.contains(revision)
                    && state
                        .commits
                        .get(revision)
                        .is_some_and(|node| node.parents.len() < 2)
            })
            .collect()
    }

    pub fn branch_exists(&self, repository: &str, branch: &str) -> bool {
        self.branch_head(repository, branch).is_some()
    }

    fn read_head(&self, repository: &str, branch: &str) -> Option<Revision> {
        let mut state = lock(&self.state);
        let key = (repository.to_string(), branch.to_string());
        let head = state.branches.get(&key).cloned();
        if let Some((reads, revision)) = state.moves.remove(&key) {
            if reads <= 1 {
                state.branches.insert(key, revision);
            } else {
                state.moves.insert(key, (reads - 1, revision));
            }
        }
        head
    }

    fn newest_touching(&self, head: &Revision, start: &Revision, path: &str) -> Option<Touch> {
        let state = lock(&self.state);
        let mut touching: Vec<Revision> = Self::reachable(&state, head)
            .into_iter()
            .filter(|revision| {
                state.commits.get(revision).is_some_and(|node| {
                    node.touches.iter().any(|touched| touched.starts_with(path))
                })
            })
            .collect();
        touching.sort_by_key(|revision| std::cmp::Reverse(Self::number(revision)));
        let commit = touching.into_iter().next()?;
        let since = !Self::reachable(&state, start).contains(&commit);
        Some(Touch { commit, since })
    }

    fn touched_since(&self, head: &Revision, start: &Revision, path: &str) -> bool {
        let state = lock(&self.state);
        Self::since_in(&state, head, start).iter().any(|revision| {
            state
                .commits
                .get(revision)
                .is_some_and(|node| node.touches.iter().any(|touched| touched == path))
        })
    }

    /// Each path a commit `revision` reaches touched, in path order, as a
    /// revision's files (each-atom-is-bound-to-one-operation-of-one-seam).
    fn files(&self, revision: &Revision) -> Vec<String> {
        let state = lock(&self.state);
        let files: BTreeSet<String> = Self::reachable(&state, revision)
            .iter()
            .filter_map(|revision| state.commits.get(revision))
            .flat_map(|node| node.touches.iter().cloned())
            .collect();
        files.into_iter().collect()
    }

    /// The first-parent line from `revision` back, itself first.
    pub fn first_parents(&self, revision: &Revision) -> Vec<Revision> {
        let state = lock(&self.state);
        let mut line = vec![];
        let mut at = Some(revision.clone());
        while let Some(revision) = at {
            at = state
                .commits
                .get(&revision)
                .and_then(|node| node.parents.first().cloned());
            line.push(revision);
        }
        line
    }
}

/// git's history over the fake git, each read logged.
pub struct FakeHistory {
    git: Arc<FakeGit>,
    pub log: Log,
}

impl FakeHistory {
    pub fn new(git: Arc<FakeGit>) -> FakeHistory {
        FakeHistory {
            git,
            log: Log::default(),
        }
    }
}

impl History for FakeHistory {
    fn head(&self, repository: &str, branch: &str) -> Option<Revision> {
        self.log.push(format!("head {repository} {branch}"));
        self.git.read_head(repository, branch)
    }

    fn origin_branch(&self, repository: &str, branch: &str) -> OriginBranch {
        self.log
            .push(format!("origin_branch {repository} {branch}"));
        self.git.origin_branch(repository, branch)
    }

    fn origin_held(&self, repository: &str, branch: &str) -> OriginBranch {
        self.log.push(format!("origin_held {repository} {branch}"));
        self.git.origin_held(repository, branch)
    }

    /// The URL [`FakeGit::set_origin_url`] left; unlogged, since every
    /// launch reads it.
    fn origin_url(&self, repository: &str) -> Option<String> {
        self.git.origin_url(repository)
    }

    fn holds_since(&self, repository: &str, head: &Revision, start: &Revision) -> bool {
        self.log
            .push(format!("holds_since {repository} {head} {start}"));
        !self.git.since(head, start).is_empty()
    }

    fn commits_since(&self, repository: &str, head: &Revision, start: &Revision) -> Vec<Revision> {
        self.log
            .push(format!("commits_since {repository} {head} {start}"));
        self.git.since(head, start)
    }

    fn newest_touching(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> Option<Touch> {
        self.log.push(format!(
            "newest_touching {repository} {head} {start} {path}"
        ));
        self.git.newest_touching(head, start, path)
    }

    fn in_commit_since(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> bool {
        self.log.push(format!(
            "in_commit_since {repository} {head} {start} {path}"
        ));
        self.git.touched_since(head, start, path)
    }

    fn files(&self, repository: &str, revision: &Revision) -> Vec<String> {
        self.log.push(format!("files {repository} {revision}"));
        self.git.files(revision)
    }

    /// The repository's own `.git`, as for a repository with its main
    /// worktree; unlogged, since every start reads it.
    fn common_dir(&self, repository: &str) -> Option<String> {
        Some(format!("{repository}/.git"))
    }

    fn default_branch(&self, repository: &str) -> Result<String, String> {
        self.log.push(format!("default_branch {repository}"));
        self.git
            .default_branch(repository)
            .ok_or_else(|| format!("no default branch of {repository} was made"))
    }

    fn named_branch(&self, repository: &str) -> Option<String> {
        self.log.push(format!("named_branch {repository}"));
        self.git.named_branch(repository)
    }

    fn record_default_branch(&self, repository: &str) -> Result<String, String> {
        self.log.push(format!("record_default_branch {repository}"));
        self.git.record_default_branch(repository)
    }

    fn valid_branch(&self, name: &str) -> bool {
        self.log.push(format!("valid_branch {name}"));
        !name.is_empty()
            && !name.contains("..")
            && !name.contains(' ')
            && !name.starts_with('/')
            && !name.ends_with('/')
            && !name.ends_with(".lock")
            && !name
                .chars()
                .any(|c| c.is_control() || "~^:?*[\\".contains(c))
    }
}
