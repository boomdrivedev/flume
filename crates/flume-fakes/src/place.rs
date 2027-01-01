use crate::{lock, FakeGit, Gate, Log};
use flume_seams::{
    Answered, BranchRemoved, Checkout, Holds, MakeOutcome, Moved, Place, PlaceRead, PlaceRef,
    Readiness, ReadyStep, Removed, Revision, TakenUp,
};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};

/// flume's own data directory on the fake host, where every place goes
/// (a-place-is-a-git-worktree-under-flumes-own-data-directory).
const DATA: &str = "/host/data/flume";

/// Where the fake place makes the place `place`, `<kind>--<name>`, of
/// `repository`: under the fake host's data directory by an id of the
/// repository's directory, so no place is in its repository's directory
/// (a-place-is-a-git-worktree-under-flumes-own-data-directory).
pub fn place_location(repository: &str, place: &str) -> String {
    under(DATA, repository, place)
}

/// The place `place` of `repository` under flume's data directory `data`,
/// by twelve hex digits of a digest of the repository's directory, as
/// the place profile names a repository by its id.
fn under(data: &str, repository: &str, place: &str) -> String {
    let mut digest = DefaultHasher::new();
    repository.hash(&mut digest);
    let id = &format!("{:016x}", digest.finish())[..12];
    format!("{data}/places/{id}/{place}")
}

/// The place seam over the fake git: worktrees by location, each
/// repository's readiness, what each place holds and how its teardown
/// goes; and a standing role's checkouts by location, each detached at a
/// revision, what each holds that a move would overwrite, and the
/// repositories whose checkout is refused.
pub struct FakePlace {
    git: Arc<FakeGit>,
    state: Mutex<PlaceState>,
    /// The gate each readiness waits at, where a test set one, before it
    /// logs anything or runs a step.
    ready_gate: Mutex<Option<Gate>>,
    /// The gate each removal waits at, where a test set one.
    remove_gate: Mutex<Option<Gate>>,
    /// The gate each make of a worktree waits at.
    make_gate: Mutex<Option<Gate>>,
    /// The gate each answer of a command waits at.
    answer_gate: Mutex<Option<Gate>>,
    pub log: Log,
}

#[derive(Default)]
struct PlaceState {
    worktrees: BTreeMap<String, (String, String)>,
    occupied: BTreeSet<String>,
    readiness: BTreeMap<String, Vec<ReadyStep>>,
    holds: BTreeMap<String, Holds>,
    teardown: BTreeMap<String, (String, String)>,
    /// Why the merge queue lets go of nothing that it holds for a place.
    held_fast: BTreeMap<String, (String, String)>,
    unreadable: BTreeMap<String, String>,
    refusal: Option<String>,
    /// Why git deletes no branch, where a test says so.
    branches_refused: Option<String>,
    unlocated: Option<String>,
    inside: bool,
    data: Option<String>,
    /// Each checkout by its location: its repository and the revision it
    /// stands detached at.
    checkouts: BTreeMap<String, (String, Revision)>,
    /// Each checkout holding a change a move would overwrite, with the
    /// words its move is kept with.
    in_the_way: BTreeMap<String, String>,
    /// Each repository whose checkout is refused, with why.
    refused_checkouts: BTreeMap<String, String>,
    /// What a command answers, by its last word.
    answers: BTreeMap<String, Answered>,
    /// What a command prints whose input holds the first of each two, before
    /// what its last word answers.
    answers_to: Vec<(String, String)>,
    /// The variables that each command was given, in the order run.
    answer_envs: Vec<BTreeMap<String, String>>,
    /// What each command of a repository read on its standard input.
    answer_inputs: Vec<String>,
}

/// The fake's word for a checkout's branch, which is none: git's own.
const DETACHED: &str = "(detached)";

impl FakePlace {
    pub fn new(git: Arc<FakeGit>) -> FakePlace {
        FakePlace {
            git,
            state: Mutex::default(),
            ready_gate: Mutex::default(),
            remove_gate: Mutex::default(),
            make_gate: Mutex::default(),
            answer_gate: Mutex::default(),
            log: Log::default(),
        }
    }

    /// Each readiness from now on waits at a gate until the test opens it,
    /// as a repository's readiness that runs for minutes holds its
    /// caller; it answers the gate.
    pub fn hold_readiness(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.ready_gate) = Some(gate.clone());
        gate
    }

    /// Each make of a worktree from now on waits at a gate until the test
    /// opens it, once it is logged; it answers the gate.
    pub fn hold_makes(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.make_gate) = Some(gate.clone());
        gate
    }

    /// A command of a repository whose input holds `asked` prints `text`.
    pub fn set_answer_to(&self, asked: &str, text: &str) {
        let mut state = lock(&self.state);
        state.answers_to.retain(|(held, _)| held != asked);
        state.answers_to.push((asked.into(), text.into()));
    }

    /// Each command of a repository from now on waits at a gate until the
    /// test opens it, once it is logged; it answers the gate.
    pub fn hold_answers(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.answer_gate) = Some(gate.clone());
        gate
    }

    /// A command whose last word is `word` prints `text`.
    pub fn set_answer(&self, word: &str, text: &str) {
        let text = text.into();
        lock(&self.state)
            .answers
            .insert(word.into(), Answered::Printed { text });
    }

    /// A command whose last word is `word` gives no text, for `why`.
    pub fn fail_answer(&self, word: &str, why: &str) {
        let why = why.into();
        lock(&self.state)
            .answers
            .insert(word.into(), Answered::Not { why });
    }

    /// What each command of a repository read on its standard input, in the
    /// order run.
    pub fn answer_inputs(&self) -> Vec<String> {
        lock(&self.state).answer_inputs.clone()
    }

    /// The variables that each command of a repository was given, in the
    /// order run.
    pub fn answer_envs(&self) -> Vec<BTreeMap<String, String>> {
        lock(&self.state).answer_envs.clone()
    }

    /// Each removal of a place from now on waits at a gate until the test
    /// opens it, once it is logged; it answers the gate.
    pub fn hold_removals(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.remove_gate) = Some(gate.clone());
        gate
    }

    /// The readiness steps `repository` declares, each passing or failing
    /// with its words.
    pub fn set_readiness(&self, repository: &str, steps: &[(&str, bool, &str)]) {
        lock(&self.state).readiness.insert(
            repository.into(),
            steps
                .iter()
                .map(|(step, passed, words)| ReadyStep {
                    step: step.to_string(),
                    passed: *passed,
                    words: words.to_string(),
                })
                .collect(),
        );
    }

    /// Something stands at `location` that no worktree of flume's made.
    pub fn occupy(&self, location: &str) {
        lock(&self.state).occupied.insert(location.into());
    }

    pub fn set_holds(&self, location: &str, holds: Holds) {
        lock(&self.state).holds.insert(location.into(), holds);
    }

    /// The place's teardown fails at `step` with `words`.
    pub fn fail_teardown(&self, location: &str, step: &str, words: &str) {
        lock(&self.state)
            .teardown
            .insert(location.into(), (step.into(), words.into()));
    }

    pub fn mend_teardown(&self, location: &str) {
        lock(&self.state).teardown.remove(location);
    }

    /// The merge queue does not let go of what it holds for the place, at
    /// `step` with `words`.
    pub fn fail_let_go(&self, location: &str, step: &str, words: &str) {
        lock(&self.state)
            .held_fast
            .insert(location.into(), (step.into(), words.into()));
    }

    pub fn mend_let_go(&self, location: &str) {
        lock(&self.state).held_fast.remove(location);
    }

    /// Every delete of a branch refused with git's words `reason`, or none
    /// refused any more.
    pub fn refuse_branches(&self, reason: Option<&str>) {
        lock(&self.state).branches_refused = reason.map(str::to_string);
    }

    pub fn unreadable(&self, location: &str, reason: &str) {
        lock(&self.state)
            .unreadable
            .insert(location.into(), reason.into());
    }

    /// The place at `location` reads again.
    pub fn readable(&self, location: &str) {
        lock(&self.state).unreadable.remove(location);
    }

    /// Every make refused with `reason`, as a full disk would.
    pub fn refuse_makes(&self, reason: &str) {
        lock(&self.state).refusal = Some(reason.into());
    }

    /// No place given a location, for `reason`, as a host with no data
    /// directory would.
    pub fn refuse_locations(&self, reason: &str) {
        lock(&self.state).unlocated = Some(reason.into());
    }

    /// Each place given a location in its repository's directory,
    /// `<repository>/places/<place>`, while `inside` holds, as flume gave
    /// one before it made each place under its own data directory
    /// (a-place-is-a-git-worktree-under-flumes-own-data-directory).
    pub fn locate_inside(&self, inside: bool) {
        lock(&self.state).inside = inside;
    }

    /// Each place given a location under `data` for flume's data
    /// directory, as a test whose terminal opens the place's real
    /// directory needs.
    pub fn locate_under(&self, data: &str) {
        lock(&self.state).data = Some(data.into());
    }

    /// The worktree or the checkout at `location` removed by another than
    /// flume, as a merge queue that removes a landed place does, or as a
    /// make that died before it made it.
    pub fn vanish(&self, location: &str) {
        let mut state = lock(&self.state);
        state.worktrees.remove(location);
        state.checkouts.remove(location);
        state.holds.remove(location);
    }

    pub fn exists(&self, location: &str) -> bool {
        let state = lock(&self.state);
        state.worktrees.contains_key(location) || state.checkouts.contains_key(location)
    }

    /// The revision the checkout at `location` stands at, none where no
    /// checkout stands there.
    pub fn checkout(&self, location: &str) -> Option<Revision> {
        lock(&self.state)
            .checkouts
            .get(location)
            .map(|(_, revision)| revision.clone())
    }

    /// The checkout at `location` holds a change a move would overwrite,
    /// its move kept with `words`, until [`FakePlace::out_of_the_way`].
    pub fn in_the_way(&self, location: &str, words: &str) {
        let mut state = lock(&self.state);
        state.in_the_way.insert(location.into(), words.into());
        state.holds.insert(
            location.into(),
            Holds {
                uncommitted: vec!["in-the-way.md".into()],
                ..Holds::default()
            },
        );
    }

    /// The change in the checkout at `location` is gone.
    pub fn out_of_the_way(&self, location: &str) {
        let mut state = lock(&self.state);
        state.in_the_way.remove(location);
        state.holds.remove(location);
    }

    /// Every checkout of `repository` refused with `reason`.
    pub fn refuse_checkouts(&self, repository: &str, reason: &str) {
        lock(&self.state)
            .refused_checkouts
            .insert(repository.into(), reason.into());
    }

    /// The removal of `place`, logged as `operation`, or the step of those that
    /// `fails` gives that keeps it.
    fn taken_down(
        &self,
        operation: &str,
        place: &PlaceRef,
        fails: impl Fn(&PlaceState) -> &BTreeMap<String, (String, String)>,
    ) -> Removed {
        self.log.push(format!("{operation} {}", place.location));
        let gate = lock(&self.remove_gate).clone();
        if let Some(gate) = gate {
            gate.pass();
        }
        let mut state = lock(&self.state);
        if let Some((step, words)) = fails(&state).get(&place.location) {
            return Removed::Refused {
                step: step.clone(),
                words: words.clone(),
            };
        }
        // Git keeps a worktree that is locked, but for what a cut off make of
        // the place left.
        let lock = state.holds.get(&place.location);
        let lock = lock.and_then(|holds| holds.lock.clone());
        if let Some(lock) = lock.filter(|lock| lock != "initializing") {
            return Removed::Refused {
                step: "remove".into(),
                words: format!("{} is locked: {lock}", place.location),
            };
        }
        state.worktrees.remove(&place.location);
        state.holds.remove(&place.location);
        Removed::Removed
    }
}

impl Place for FakePlace {
    /// Whether anything stands at `location` or under it: a place, a
    /// checkout or what no make put there.
    fn stands(&self, location: &str) -> bool {
        let state = lock(&self.state);
        let under = format!("{location}/");
        let at = |held: &str| held == location || held.starts_with(&under);
        state.worktrees.keys().any(|held| at(held))
            || state.checkouts.keys().any(|held| at(held))
            || state.occupied.iter().any(|held| at(held))
    }

    fn cut_off(&self, place: &PlaceRef) -> Option<String> {
        match self.read(place) {
            PlaceRead::Live { holds, .. } if holds.lock.as_deref() == Some("initializing") => {
                Some("a make was cut off there".into())
            }
            _ => None,
        }
    }

    fn location(&self, repository: &str, place: &str) -> Result<String, String> {
        let state = lock(&self.state);
        match &state.unlocated {
            Some(reason) => Err(reason.clone()),
            None if state.inside => Ok(format!("{repository}/places/{place}")),
            None => Ok(under(
                state.data.as_deref().unwrap_or(DATA),
                repository,
                place,
            )),
        }
    }

    fn make(
        &self,
        repository: &str,
        revision: &Revision,
        branch: &str,
        location: &str,
    ) -> MakeOutcome {
        self.log
            .push(format!("make {repository} {revision} {branch} {location}"));
        let gate = lock(&self.make_gate).clone();
        if let Some(gate) = gate {
            gate.pass();
        }
        let mut state = lock(&self.state);
        if let Some(reason) = &state.refusal {
            return MakeOutcome::Refused {
                reason: reason.clone(),
            };
        }
        if self.git.branch_exists(repository, branch) {
            return MakeOutcome::BranchExists;
        }
        if state.worktrees.contains_key(location) || state.occupied.contains(location) {
            return MakeOutcome::LocationExists;
        }
        self.git.set_branch(repository, branch, revision);
        state
            .worktrees
            .insert(location.into(), (repository.into(), branch.into()));
        MakeOutcome::Made
    }

    fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp {
        self.log
            .push(format!("take_up {repository} {branch} {head} {location}"));
        let mut state = lock(&self.state);
        if let Some(reason) = &state.refusal {
            return TakenUp::Refused {
                reason: reason.clone(),
            };
        }
        match self.git.branch_head(repository, branch) {
            Some(standing) if &standing == head => {}
            standing => return TakenUp::NotAt { head: standing },
        }
        if state.worktrees.contains_key(location) || state.occupied.contains(location) {
            return TakenUp::LocationExists;
        }
        // As git does, a branch that a worktree stands on is on no other.
        let on = (repository.to_string(), branch.to_string());
        if let Some((at, _)) = state.worktrees.iter().find(|(_, held)| **held == on) {
            return TakenUp::Refused {
                reason: format!("'{branch}' is already used by worktree at '{at}'"),
            };
        }
        state.worktrees.insert(location.into(), on);
        TakenUp::Made
    }

    fn set_aside(&self, repository: &str, branch: &str, to: &str) -> Result<Revision, String> {
        self.log
            .push(format!("set_aside {repository} {branch} {to}"));
        if let Some(reason) = &lock(&self.state).refusal {
            return Err(reason.clone());
        }
        let Some(head) = self.git.branch_head(repository, branch) else {
            return Err(format!("no branch named '{branch}'"));
        };
        if self.git.branch_exists(repository, to) {
            return Err(format!("a branch named '{to}' already exists"));
        }
        self.git.set_branch(repository, to, &head);
        self.git.delete_branch(repository, branch);
        Ok(head)
    }

    fn ready(&self, place: &PlaceRef, revision: &Revision) -> Readiness {
        let gate = lock(&self.ready_gate).clone();
        if let Some(gate) = gate {
            gate.pass();
        }
        self.log
            .push(format!("ready {} {revision}", place.location));
        let state = lock(&self.state);
        let mut steps = vec![];
        for step in state
            .readiness
            .get(&place.repository)
            .cloned()
            .unwrap_or_default()
        {
            let passed = step.passed;
            steps.push(step);
            if !passed {
                break;
            }
        }
        Readiness { steps }
    }

    /// The command logged by the place's location and its words, answered as
    /// scripted for what it is asked, else for its last word, and failing where nothing is.
    fn answer(
        &self,
        place: &PlaceRef,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Answered {
        self.log
            .push(format!("answer {} {}", place.location, words.join(" ")));
        lock(&self.state).answer_envs.push(env.clone());
        lock(&self.state).answer_inputs.push(input.into());
        let gate = lock(&self.answer_gate).clone();
        if let Some(gate) = gate {
            gate.pass();
        }
        let last = words.last().cloned().unwrap_or_default();
        let state = lock(&self.state);
        let to = state
            .answers_to
            .iter()
            .find(|(asked, _)| input.contains(asked.as_str()));
        if let Some((_, text)) = to {
            return Answered::Printed { text: text.clone() };
        }
        state
            .answers
            .get(&last)
            .cloned()
            .unwrap_or_else(|| Answered::Not {
                why: format!("nothing is scripted for {last}"),
            })
    }

    fn read(&self, place: &PlaceRef) -> PlaceRead {
        self.log.push(format!("read {}", place.location));
        let state = lock(&self.state);
        if let Some(reason) = state.unreadable.get(&place.location) {
            return PlaceRead::CouldNotRead {
                reason: reason.clone(),
            };
        }
        if let Some((_, revision)) = state.checkouts.get(&place.location) {
            return PlaceRead::Live {
                branch: DETACHED.into(),
                head: revision.clone(),
                holds: state
                    .holds
                    .get(&place.location)
                    .cloned()
                    .unwrap_or_default(),
            };
        }
        let Some((repository, branch)) = state.worktrees.get(&place.location) else {
            return PlaceRead::Gone;
        };
        let Some(head) = self.git.branch_head(repository, branch) else {
            return PlaceRead::Gone;
        };
        PlaceRead::Live {
            branch: branch.clone(),
            head,
            holds: state
                .holds
                .get(&place.location)
                .cloned()
                .unwrap_or_default(),
        }
    }

    fn remove(&self, place: &PlaceRef) -> Removed {
        self.taken_down("remove", place, |state| &state.teardown)
    }

    fn let_go(&self, place: &PlaceRef) -> Removed {
        self.taken_down("let_go", place, |state| &state.held_fast)
    }

    fn remove_branch(
        &self,
        repository: &str,
        branch: &str,
        base: &str,
        ended_at: Option<&Revision>,
    ) -> BranchRemoved {
        self.log
            .push(format!("remove_branch {repository} {branch} {base}"));
        if !self.git.branch_exists(repository, branch) {
            return BranchRemoved::Gone;
        }
        // A branch at the commit its work ended at goes unjudged.
        let ended = ended_at
            .is_some_and(|at| self.git.branch_head(repository, branch).as_ref() == Some(at));
        if !ended {
            let commits = self.git.lacking(repository, branch, base);
            if !commits.is_empty() {
                return BranchRemoved::Kept { commits };
            }
        }
        if let Some(reason) = lock(&self.state).branches_refused.clone() {
            return BranchRemoved::Refused { reason };
        }
        self.git.delete_branch(repository, branch);
        BranchRemoved::Removed
    }

    fn unmerged_head(&self, repository: &str, branch: &str, base: &str) -> Option<Revision> {
        self.log
            .push(format!("unmerged_head {repository} {branch} {base}"));
        let head = self.git.branch_head(repository, branch)?;
        let lacking = self.git.lacking(repository, branch, base);
        (!lacking.is_empty()).then_some(head)
    }

    fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome {
        let each: Vec<String> = checkouts
            .iter()
            .map(|checkout| format!("{}@{}", checkout.folder, checkout.revision))
            .collect();
        self.log
            .push(format!("make_checkouts {location} {}", each.join(" ")));
        if let Some(reason) = &lock(&self.state).refusal {
            return MakeOutcome::Refused {
                reason: reason.clone(),
            };
        }
        if self.stands(location) {
            return MakeOutcome::LocationExists;
        }
        let mut state = lock(&self.state);
        if let Some((checkout, reason)) = checkouts.iter().find_map(|checkout| {
            state
                .refused_checkouts
                .get(&checkout.repository)
                .map(|reason| (checkout, reason))
        }) {
            // All or nothing: no checkout is made.
            return MakeOutcome::Refused {
                reason: format!(
                    "the checkout of {} could not be made: {reason}",
                    checkout.repository
                ),
            };
        }
        for checkout in checkouts {
            state.checkouts.insert(
                format!("{location}/{}", checkout.folder),
                (checkout.repository.clone(), checkout.revision.clone()),
            );
        }
        MakeOutcome::Made
    }

    fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved {
        self.log
            .push(format!("move_checkout {} {revision}", checkout.location));
        let mut state = lock(&self.state);
        if let Some(words) = state.in_the_way.get(&checkout.location) {
            return Moved::Kept {
                reason: words.clone(),
            };
        }
        match state.checkouts.get_mut(&checkout.location) {
            Some((_, at)) => {
                *at = revision.clone();
                Moved::Moved
            }
            None => Moved::Gone,
        }
    }

    fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed {
        self.log.push(format!("remove_checkouts {location}"));
        let mut state = lock(&self.state);
        for checkout in checkouts {
            let at = format!("{location}/{}", checkout.folder);
            if let Some(reason) = state.unreadable.get(&at) {
                return Removed::Refused {
                    step: "remove".into(),
                    words: reason.clone(),
                };
            }
            if state.holds.get(&at).is_some_and(Holds::any) {
                return Removed::Refused {
                    step: "remove".into(),
                    words: format!("{at} holds work"),
                };
            }
        }
        let under = format!("{location}/");
        state.checkouts.retain(|held, _| !held.starts_with(&under));
        state.holds.retain(|held, _| !held.starts_with(&under));
        state.occupied.remove(location);
        Removed::Removed
    }
}
