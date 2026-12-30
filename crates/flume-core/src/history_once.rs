//! Git's history as one pass reads it: once for each place that the pass
//! is over. A pass is one settle of a place, or one read of status. The head
//! of a place's branch is read at the pass's first question, and each later
//! question takes that head, and what was read at it, from the pass. So no
//! two facts of a pass are read at two heads
//! (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
//!
//! Nothing is kept from one pass to the next, nor outside a pass. Within
//! one, the reading is let go of where the branch may have moved with cause:
//! at an act of flume's on the place's agent, on its branch or after a wait,
//! and once an agent's exit is heard, since its last commit can be newer
//! than the head that was read
//! (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).
//!
//! Only what is read at the head of a pass's own place is kept. Each other
//! question, such as a base's revision or a branch at `origin`, is git's at
//! each ask, since an act within the pass can fetch it anew.

use crate::lock;
use flume_seams::{
    BranchRefs, ChangeRead, History, Identity, OriginBranch, PlaceRecord, Revision, StartHeld,
    Touch,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// Git's history, read once in a pass for each place of it.
pub(crate) struct HistoryOnce {
    git: Arc<dyn History>,
    passes: Mutex<Passes>,
}

/// A branch by its repository and its name.
type Branch = (String, String);

/// A question at a head: the repository, the head, and what it is asked
/// against.
type At<K> = (String, Revision, K);

/// The passes that run, and what they read.
#[derive(Default)]
struct Passes {
    /// The branch of each place of each pass that runs.
    of: Vec<Branch>,
    /// Moved each time that the reading is let go of, so an answer that was
    /// asked before is not kept after.
    turn: u64,
    /// The starts whose exit was heard.
    exits: BTreeSet<Identity>,
    heads: BTreeMap<Branch, Revision>,
    read: AtHeads,
}

/// What was read at the heads.
#[derive(Default)]
struct AtHeads {
    holds_since: BTreeMap<At<Revision>, bool>,
    commits_since: BTreeMap<At<Revision>, Vec<Revision>>,
    newest_touching: BTreeMap<At<(Revision, String)>, Option<Touch>>,
    in_commit_since: BTreeMap<At<(Revision, String)>, bool>,
    files: BTreeMap<At<()>, Vec<String>>,
    merge_base: BTreeMap<At<Revision>, Option<Revision>>,
    same_files: BTreeMap<At<Revision>, Option<bool>>,
    changes: BTreeMap<At<String>, ChangeRead>,
}

impl Passes {
    fn let_go(&mut self) {
        self.turn = self.turn.wrapping_add(1);
        self.heads.clear();
        self.read = AtHeads::default();
    }

    /// Whether `head` is the head of a place of a pass, as it read it.
    fn at(&self, repository: &str, head: &Revision) -> bool {
        let mut heads = self.heads.iter();
        heads.any(|((of, _), read)| of == repository && read == head)
    }
}

/// While it stands, its pass runs.
pub(crate) struct Pass<'a> {
    history: &'a HistoryOnce,
    of: Vec<Branch>,
}

impl Drop for Pass<'_> {
    fn drop(&mut self) {
        let mut passes = lock(&self.history.passes);
        for branch in &self.of {
            if let Some(at) = passes.of.iter().position(|of| of == branch) {
                passes.of.swap_remove(at);
            }
        }
        passes.exits.clear();
        passes.let_go();
    }
}

impl HistoryOnce {
    pub(crate) fn new(git: Arc<dyn History>) -> HistoryOnce {
        HistoryOnce {
            git,
            passes: Mutex::default(),
        }
    }

    /// Begins a pass over `places`, which takes nothing that was read
    /// before, until what this gives drops.
    pub(crate) fn pass<'a>(&self, places: impl IntoIterator<Item = &'a PlaceRecord>) -> Pass<'_> {
        let places = places.into_iter();
        let of: Vec<Branch> = places
            .map(|place| (place.repository.clone(), place.branch.clone()))
            .collect();
        let mut passes = lock(&self.passes);
        passes.of.extend(of.iter().cloned());
        passes.let_go();
        Pass { history: self, of }
    }

    /// Lets go of what the pass read, as the branch may have moved since.
    pub(crate) fn anew(&self) {
        lock(&self.passes).let_go();
    }

    /// The exit of `start`'s agent was heard: at the first word of it in the
    /// pass, what was read before it is let go of.
    pub(crate) fn exit_heard(&self, start: &StartHeld) {
        let mut passes = lock(&self.passes);
        if !passes.of.is_empty() && passes.exits.insert(start.identity.clone()) {
            passes.let_go();
        }
    }

    /// The change `name` at `head`, which `read` reads, as the pass read it.
    pub(crate) fn change(
        &self,
        repository: &str,
        head: &Revision,
        name: &str,
        read: impl FnOnce() -> ChangeRead,
    ) -> ChangeRead {
        self.once(
            repository,
            head,
            name.to_string(),
            |read| &mut read.changes,
            read,
        )
    }

    /// The answer to one question at `head`, kept in `kept` by `against`:
    /// read once in the pass where `head` is that of a place of it, else as
    /// `read` reads it now.
    fn once<K: Ord, V: Clone>(
        &self,
        repository: &str,
        head: &Revision,
        against: K,
        kept: fn(&mut AtHeads) -> &mut BTreeMap<At<K>, V>,
        read: impl FnOnce() -> V,
    ) -> V {
        let key = (repository.to_string(), head.clone(), against);
        let turn = {
            let mut passes = lock(&self.passes);
            if let Some(answer) = kept(&mut passes.read).get(&key) {
                return answer.clone();
            }
            passes.at(repository, head).then_some(passes.turn)
        };
        // Read out of the lock, as places are read side by side.
        let answer = read();
        let mut passes = lock(&self.passes);
        if turn == Some(passes.turn) {
            kept(&mut passes.read).insert(key, answer.clone());
        }
        answer
    }

    /// The head of `branch` as the pass read it, else as `read` reads it now,
    /// kept where a pass is over it. A head that is not read is not kept.
    fn head_once<E>(
        &self,
        repository: &str,
        branch: &str,
        read: impl FnOnce() -> Result<Option<Revision>, E>,
    ) -> Result<Option<Revision>, E> {
        let key = (repository.to_string(), branch.to_string());
        let turn = {
            let passes = lock(&self.passes);
            if let Some(head) = passes.heads.get(&key) {
                return Ok(Some(head.clone()));
            }
            passes.of.contains(&key).then_some(passes.turn)
        };
        let head = read()?;
        let mut passes = lock(&self.passes);
        if let Some(head) = head.as_ref().filter(|_| turn == Some(passes.turn)) {
            passes.heads.insert(key, head.clone());
        }
        Ok(head)
    }
}

impl History for HistoryOnce {
    fn head(&self, repository: &str, branch: &str) -> Option<Revision> {
        let read = || Ok::<_, std::convert::Infallible>(self.git.head(repository, branch));
        self.head_once(repository, branch, read).ok().flatten()
    }

    fn branch_held(&self, repository: &str, branch: &str) -> Result<Option<Revision>, String> {
        self.head_once(repository, branch, || {
            self.git.branch_held(repository, branch)
        })
    }

    fn origin_held(&self, repository: &str, branch: &str) -> OriginBranch {
        self.git.origin_held(repository, branch)
    }

    fn refs_held(
        &self,
        repository: &str,
        branches: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, BranchRefs>, String> {
        self.git.refs_held(repository, branches)
    }

    fn origin_url(&self, repository: &str) -> Option<String> {
        self.git.origin_url(repository)
    }

    /// A head holds nothing that it lacks itself, so that asks git nothing.
    fn holds_since(&self, repository: &str, head: &Revision, start: &Revision) -> bool {
        head != start
            && self.once(
                repository,
                head,
                start.clone(),
                |read| &mut read.holds_since,
                || self.git.holds_since(repository, head, start),
            )
    }

    fn commits_since(&self, repository: &str, head: &Revision, start: &Revision) -> Vec<Revision> {
        if head == start {
            return vec![];
        }
        self.once(
            repository,
            head,
            start.clone(),
            |read| &mut read.commits_since,
            || self.git.commits_since(repository, head, start),
        )
    }

    fn newest_touching(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> Option<Touch> {
        self.once(
            repository,
            head,
            (start.clone(), path.to_string()),
            |read| &mut read.newest_touching,
            || self.git.newest_touching(repository, head, start, path),
        )
    }

    fn files(&self, repository: &str, revision: &Revision) -> Vec<String> {
        self.once(
            repository,
            revision,
            (),
            |read| &mut read.files,
            || self.git.files(repository, revision),
        )
    }

    fn merge_base(&self, repository: &str, a: &Revision, b: &Revision) -> Option<Revision> {
        self.once(
            repository,
            a,
            b.clone(),
            |read| &mut read.merge_base,
            || self.git.merge_base(repository, a, b),
        )
    }

    fn same_files(&self, repository: &str, a: &Revision, b: &Revision) -> Option<bool> {
        self.once(
            repository,
            a,
            b.clone(),
            |read| &mut read.same_files,
            || self.git.same_files(repository, a, b),
        )
    }

    fn in_commit_since(
        &self,
        repository: &str,
        head: &Revision,
        start: &Revision,
        path: &str,
    ) -> bool {
        self.once(
            repository,
            head,
            (start.clone(), path.to_string()),
            |read| &mut read.in_commit_since,
            || self.git.in_commit_since(repository, head, start, path),
        )
    }

    fn common_dir(&self, repository: &str) -> Option<String> {
        self.git.common_dir(repository)
    }

    fn default_branch(&self, repository: &str) -> Result<String, String> {
        self.git.default_branch(repository)
    }

    fn named_branch(&self, repository: &str) -> Option<String> {
        self.git.named_branch(repository)
    }

    fn valid_branch(&self, name: &str) -> bool {
        self.git.valid_branch(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::tests::{World, REPOSITORY};

    const BRANCH: &str = "fix/one";

    /// A world with the place `one`, its record and its history as an engine
    /// reads it.
    fn over(world: &World) -> (PlaceRecord, HistoryOnce) {
        let id = world.launch("one");
        let held = world.store.held(&id).expect("the place");
        world.history.log.clear();
        (
            held.place.clone(),
            HistoryOnce::new(world.history.clone() as Arc<dyn History>),
        )
    }

    #[test]
    fn a_pass_asks_git_each_question_once_and_the_next_pass_asks_anew() {
        let world = World::new();
        let (place, history) = over(&world);
        let base = place.base_revision.clone();
        let first = world.git.commit(REPOSITORY, BRANCH, &["a.rs"]);
        let ask = || {
            let head = history.head(REPOSITORY, BRANCH).expect("a head");
            let held = history.branch_held(REPOSITORY, BRANCH);
            assert_eq!(held, Ok(Some(head.clone())), "one head for both");
            assert!(history.holds_since(REPOSITORY, &head, &base));
            assert!(!history.holds_since(REPOSITORY, &head, &head));
            assert!(history.in_commit_since(REPOSITORY, &head, &base, "a.rs"));
            head
        };
        {
            let _pass = history.pass([&place]);
            assert_eq!(ask(), first);
            world.git.commit(REPOSITORY, BRANCH, &["b.rs"]);
            assert_eq!(ask(), first, "the pass goes on at its head");
            assert_eq!(world.history.log.calls().len(), 3);
        }
        let second = world.git.branch_head(REPOSITORY, BRANCH);
        {
            let _pass = history.pass([&place]);
            assert_eq!(Some(ask()), second, "the next pass");
            assert_eq!(world.history.log.calls().len(), 6);
        }
        world.history.log.clear();
        ask();
        ask();
        assert_eq!(world.history.log.calls().len(), 8, "no pass keeps nothing");
    }

    #[test]
    fn a_pass_reads_anew_after_an_act_and_after_the_first_word_of_an_exit() {
        let world = World::new();
        let (place, history) = over(&world);
        let id = world.launch("two");
        let held = world.store.held(&id).expect("the place");
        let start = held.stages[0].start.clone().expect("its start");
        let _pass = history.pass([&place]);
        let head = || history.head(REPOSITORY, BRANCH);
        head();
        let late = world.git.commit(REPOSITORY, BRANCH, &["a.rs"]);
        history.exit_heard(&start);
        assert_eq!(head(), Some(late.clone()), "the agent's last commit");
        let later = world.git.commit(REPOSITORY, BRANCH, &["b.rs"]);
        history.exit_heard(&start);
        assert_eq!(head(), Some(late), "the same exit again");
        history.anew();
        assert_eq!(head(), Some(later), "after an act");
    }

    #[test]
    fn a_pass_keeps_nothing_of_another_branch_or_of_what_is_not_read() {
        let world = World::new();
        let (place, history) = over(&world);
        let _pass = history.pass([&place]);
        for _ in 0..2 {
            history.head(REPOSITORY, "main");
        }
        assert_eq!(world.history.log.count("head"), 2, "the base's head");
        world.git.head_unread(REPOSITORY, BRANCH, true);
        assert_eq!(history.head(REPOSITORY, BRANCH), None);
        world.git.head_unread(REPOSITORY, BRANCH, false);
        assert!(history.head(REPOSITORY, BRANCH).is_some());
    }
}
