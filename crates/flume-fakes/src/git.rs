use crate::{lock, Log};
use flume_seams::{BranchRefs, History, OriginBranch, RemoteHead, Revision, Touch, ORIGIN};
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
    /// Each repository's remotes by their names, `origin` among them: the
    /// branches each holds, or why a fetch of it fails; a remote named
    /// here by none the repository lacks.
    remotes: BTreeMap<String, BTreeMap<String, Remote>>,
    /// The repositories whose copy a record leaves naming no default
    /// branch, as a remote whose `HEAD` names none.
    unset_default: BTreeSet<String>,
    /// Each repository's `remote.origin.url` as its configuration would
    /// hold it; a repository named here by none has none.
    origin_urls: BTreeMap<String, String>,
    /// The repositories whose copy names no default branch of `origin`
    /// until a record of it.
    unrecorded: BTreeSet<String>,
    /// The host's copy of each repository's remotes, each branch by the
    /// repository, the remote and the branch, as the last fetch of it left
    /// it.
    copies: BTreeMap<(String, String, String), Revision>,
    /// The commits whose files no read gives.
    unread: BTreeSet<Revision>,
    /// The branches whose head no read of the core's gives.
    heads_unread: BTreeSet<(String, String)>,
    /// The branches, by their repository, whose ref of origin's no read gives.
    origins_unread: BTreeSet<(String, String)>,
    /// The repositories whose refs no read gives.
    refs_unread: BTreeSet<String>,
}

/// A remote's branches, or why a fetch of it fails.
type Remote = Result<BTreeMap<String, Revision>, String>;

struct Node {
    parents: Vec<Revision>,
    touches: Vec<String>,
    /// The commit whose files it holds: its own, but where a test names
    /// another's.
    files_of: Revision,
}

/// The revision of the commit number `number` that a fake git made, counted
/// from 1 over all its repositories.
pub fn commit(number: u64) -> Revision {
    Revision(format!("c{number:039}"))
}

impl FakeGit {
    pub fn new() -> Arc<FakeGit> {
        Arc::new(FakeGit::default())
    }

    fn node(state: &mut GitState, parents: Vec<Revision>, touches: &[&str]) -> Revision {
        state.next += 1;
        let revision = commit(state.next);
        state.commits.insert(
            revision.clone(),
            Node {
                parents,
                touches: touches.iter().map(|path| path.to_string()).collect(),
                files_of: revision.clone(),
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
            .remotes
            .entry(repository.into())
            .or_default()
            .entry(ORIGIN.into())
            .or_insert_with(|| Ok(BTreeMap::new()));
        state.unrecorded.insert(repository.into());
    }

    /// The repository's default branch recorded in its copy from its
    /// `origin`, as a fetch of it sets `origin/HEAD`: the one it was made
    /// with, the copy holding each of origin's branches as the fetch found
    /// it. Refused, the copy left naming none, where a fetch of `origin`
    /// fails, with the reason [`FakeGit::origin_fails`] gave and the
    /// command that records it with no call. A repository with no
    /// `origin` is answered recorded with no call. A record that finds no
    /// default branch sets none and is answered recorded, as a fetch that
    /// sets no `origin/HEAD` is.
    pub fn record_default_branch(&self, repository: &str) -> Result<(), String> {
        let mut state = lock(&self.state);
        let fetched = match Self::remote_of(&state, repository, ORIGIN) {
            None => return Ok(()),
            Some(Err(reason)) => {
                return Err(format!(
                    "{reason}; `git -C {repository}/.git remote set-head origin <branch>` records it with no call"
                ))
            }
            Some(Ok(branches)) => branches.clone(),
        };
        Self::bring_copy(&mut state, repository, ORIGIN, fetched);
        if !state.unset_default.contains(repository) {
            state.unrecorded.remove(repository);
        }
        Ok(())
    }

    /// The repository's copy made to keep naming no default branch after
    /// a record, as a remote whose `HEAD` names none leaves it.
    pub fn record_sets_none(&self, repository: &str) {
        lock(&self.state).unset_default.insert(repository.into());
    }

    fn remote_of<'a>(state: &'a GitState, repository: &str, remote: &str) -> Option<&'a Remote> {
        state.remotes.get(repository)?.get(remote)
    }

    /// The host's copy of `remote` brought to `fetched`, as a pruned fetch
    /// of every branch leaves it.
    fn bring_copy(
        state: &mut GitState,
        repository: &str,
        remote: &str,
        fetched: BTreeMap<String, Revision>,
    ) {
        state
            .copies
            .retain(|(named, of, _), _| named != repository || of != remote);
        for (branch, revision) in fetched {
            state
                .copies
                .insert((repository.into(), remote.into(), branch), revision);
        }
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

    /// `commit` made to hold the files of `of`, as a commit that takes a
    /// change back, or a merge that takes one side whole, does.
    pub fn holds_files_of(&self, commit: &Revision, of: &Revision) {
        let mut state = lock(&self.state);
        let Some(files_of) = state.commits.get(of).map(|node| node.files_of.clone()) else {
            return;
        };
        if let Some(node) = state.commits.get_mut(commit) {
            node.files_of = files_of;
        }
    }

    /// The files of `commit` made such that no read gives them.
    pub fn files_unread(&self, commit: &Revision) {
        lock(&self.state).unread.insert(commit.clone());
    }

    /// Whether no read of the core's gives the head of `branch`, as git that
    /// cannot be read now.
    pub fn head_unread(&self, repository: &str, branch: &str, unread: bool) {
        let mut state = lock(&self.state);
        let key = (repository.to_string(), branch.to_string());
        match unread {
            true => state.heads_unread.insert(key),
            false => state.heads_unread.remove(&key),
        };
    }

    /// Whether [`History::refs_held`] says that origin's ref of `branch`, as
    /// the host's copy holds it, cannot be read.
    pub fn origin_unread(&self, repository: &str, branch: &str, unread: bool) {
        let mut state = lock(&self.state);
        let key = (repository.to_string(), branch.to_string());
        match unread {
            true => state.origins_unread.insert(key),
            false => state.origins_unread.remove(&key),
        };
    }

    /// Whether [`History::refs_held`] says that `repository` cannot be read.
    pub fn refs_unread(&self, repository: &str, unread: bool) {
        let mut state = lock(&self.state);
        match unread {
            true => state.refs_unread.insert(repository.to_string()),
            false => state.refs_unread.remove(repository),
        };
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
        self.add_remote(repository, ORIGIN);
    }

    /// The repository given a remote `remote` holding no branch, where it
    /// has none, and one out of reach made to answer.
    pub fn add_remote(&self, repository: &str, remote: &str) {
        let mut state = lock(&self.state);
        let held = state
            .remotes
            .entry(repository.into())
            .or_default()
            .entry(remote.into())
            .or_insert_with(|| Ok(BTreeMap::new()));
        if held.is_err() {
            *held = Ok(BTreeMap::new());
        }
    }

    /// The repository's `origin` holding `branch` at `revision`, a commit
    /// the repository holds, as a fetch would leave it.
    pub fn set_origin(&self, repository: &str, branch: &str, revision: &Revision) {
        self.set_remote(repository, ORIGIN, branch, revision);
    }

    /// The repository's `remote` holding `branch` at `revision`, a commit
    /// the repository holds, the host's copy as a fetch would leave it.
    pub fn set_remote(&self, repository: &str, remote: &str, branch: &str, revision: &Revision) {
        self.push_remote(repository, remote, branch, revision);
        lock(&self.state).copies.insert(
            (repository.into(), remote.into(), branch.into()),
            revision.clone(),
        );
    }

    /// `branch` gone from the repository's `remote`, as another clone's push
    /// leaves it.
    pub fn drop_remote_branch(&self, repository: &str, remote: &str, branch: &str) {
        if let Some(Ok(branches)) = lock(&self.state)
            .remotes
            .get_mut(repository)
            .and_then(|remotes| remotes.get_mut(remote))
        {
            branches.remove(branch);
        }
    }

    /// The repository's `remote` holding `branch` at `revision`, as a push
    /// from another clone leaves it: the host's copy is left as it was
    /// until a fetch.
    pub fn push_remote(&self, repository: &str, remote: &str, branch: &str, revision: &Revision) {
        self.add_remote(repository, remote);
        if let Some(Ok(branches)) = lock(&self.state)
            .remotes
            .get_mut(repository)
            .and_then(|remotes| remotes.get_mut(remote))
        {
            branches.insert(branch.into(), revision.clone());
        }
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
        self.remote_fails(repository, ORIGIN, reason);
    }

    /// Every fetch of the repository's `remote` fails with `reason`.
    pub fn remote_fails(&self, repository: &str, remote: &str, reason: &str) {
        lock(&self.state)
            .remotes
            .entry(repository.into())
            .or_default()
            .insert(remote.into(), Err(reason.into()));
    }

    /// `branch` as the repository's `remote` holds it, fetched: the host's
    /// copy of the remote left as a pruned fetch of every branch found it.
    pub fn remote_head(&self, repository: &str, remote: &str, branch: &str) -> RemoteHead {
        let mut state = lock(&self.state);
        let fetched = match Self::remote_of(&state, repository, remote) {
            None => return RemoteHead::NoRemote,
            Some(Err(reason)) => {
                return RemoteHead::Refused {
                    reason: reason.clone(),
                }
            }
            Some(Ok(branches)) => branches.clone(),
        };
        let head = match fetched.get(branch) {
            Some(revision) => RemoteHead::At {
                revision: revision.clone(),
            },
            None => RemoteHead::Lacks,
        };
        Self::bring_copy(&mut state, repository, remote, fetched);
        head
    }

    /// Whether the repository has a remote `remote`, as its configuration
    /// holds it.
    pub fn has_remote(&self, repository: &str, remote: &str) -> bool {
        Self::remote_of(&lock(&self.state), repository, remote).is_some()
    }

    /// `branch` of the repository's `remote` as the host's copy holds it,
    /// with no fetch: as the last fetch of it left it.
    pub fn remote_held(&self, repository: &str, remote: &str, branch: &str) -> Option<Revision> {
        lock(&self.state)
            .copies
            .get(&(repository.into(), remote.into(), branch.into()))
            .cloned()
    }

    /// `branch` at the repository's `origin` as the host's copy holds it,
    /// with no fetch: as the last fetch of it left it.
    pub fn origin_held(&self, repository: &str, branch: &str) -> OriginBranch {
        if !self.has_remote(repository, ORIGIN) {
            return OriginBranch::NoOrigin;
        }
        match self.remote_held(repository, ORIGIN, branch) {
            Some(revision) => OriginBranch::At { revision },
            None => OriginBranch::Lacks,
        }
    }

    /// The refs of each of `branches` as the host's copy holds them, one that no
    /// read gives with words that say so.
    fn refs_held(
        &self,
        repository: &str,
        branches: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, BranchRefs>, String> {
        let state = lock(&self.state);
        if state.refs_unread.contains(repository) {
            return Err(format!("{repository} could not be read"));
        }
        let unread = |name: String| {
            let why = format!("the ref {name} could not be read");
            (name, Err(why))
        };
        let refs = |branch: &String| -> BranchRefs {
            let key = (repository.to_string(), branch.clone());
            let own = state
                .branches
                .get(&key)
                .map(|head| (format!("refs/heads/{branch}"), Ok(head.clone())));
            let copies = state
                .copies
                .iter()
                .filter(|((at, _, of), _)| at == repository && of == branch)
                .map(|((_, remote, _), head)| {
                    (format!("refs/remotes/{remote}/{branch}"), Ok(head.clone()))
                });
            let mut refs: BranchRefs = own.into_iter().chain(copies).collect();
            if state.heads_unread.contains(&key) {
                refs.extend([unread(format!("refs/heads/{branch}"))]);
            }
            if state.origins_unread.contains(&key) {
                refs.extend([unread(format!("refs/remotes/{ORIGIN}/{branch}"))]);
            }
            refs
        };
        Ok(branches
            .iter()
            .map(|branch| (branch.clone(), refs(branch)))
            .collect())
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

    /// The newest commit that both `a` and `b` reach; none where they
    /// reach none in common, or where the repository lacks either.
    fn merge_base(&self, a: &Revision, b: &Revision) -> Option<Revision> {
        let state = lock(&self.state);
        if ![a, b]
            .iter()
            .all(|named| state.commits.contains_key(*named))
        {
            return None;
        }
        let of_b = Self::reachable(&state, b);
        Self::reachable(&state, a)
            .into_iter()
            .filter(|revision| of_b.contains(revision))
            .max_by_key(Self::number)
    }

    /// Whether `a` and `b` hold the same files; none where the repository
    /// lacks either, or no read gives its files.
    fn same_files(&self, a: &Revision, b: &Revision) -> Option<bool> {
        let state = lock(&self.state);
        let files = |named: &Revision| {
            let node = state.commits.get(named)?;
            (!state.unread.contains(named)).then(|| node.files_of.clone())
        };
        Some(files(a)? == files(b)?)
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

    /// Whether the test made no read give the head of `branch`.
    fn is_head_unread(&self, repository: &str, branch: &str) -> bool {
        let key = (repository.to_string(), branch.to_string());
        lock(&self.state).heads_unread.contains(&key)
    }

    fn read_head(&self, repository: &str, branch: &str) -> Option<Revision> {
        let mut state = lock(&self.state);
        let key = (repository.to_string(), branch.to_string());
        if state.heads_unread.contains(&key) {
            return None;
        }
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

    fn branch_held(&self, repository: &str, branch: &str) -> Result<Option<Revision>, String> {
        self.log.push(format!("branch_held {repository} {branch}"));
        if self.git.is_head_unread(repository, branch) {
            return Err(format!("{branch} cannot be read in {repository}"));
        }
        Ok(self.git.read_head(repository, branch))
    }

    fn origin_held(&self, repository: &str, branch: &str) -> OriginBranch {
        self.log.push(format!("origin_held {repository} {branch}"));
        self.git.origin_held(repository, branch)
    }

    fn refs_held(
        &self,
        repository: &str,
        branches: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, BranchRefs>, String> {
        self.log.push(format!("refs_held {repository}"));
        self.git.refs_held(repository, branches)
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

    fn merge_base(&self, repository: &str, a: &Revision, b: &Revision) -> Option<Revision> {
        self.log.push(format!("merge_base {repository} {a} {b}"));
        self.git.merge_base(a, b)
    }

    fn same_files(&self, repository: &str, a: &Revision, b: &Revision) -> Option<bool> {
        self.log.push(format!("same_files {repository} {a} {b}"));
        self.git.same_files(a, b)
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
