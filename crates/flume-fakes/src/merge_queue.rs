use crate::{lock, FakeGit, FakeHost, Gate, Log};
use flume_seams::{
    BaseLives, BaseRevision, BranchClosed, BranchHold, BranchOpened, Confirmed, Contester,
    CopiesRead, Forecast, Halted, Host, Inbox, LandsOn, LastRead, LaunchedBy, MergeQueue, Owed,
    PassedOver, PlaceRef, ReadAcross, RepositoryRead, RequestRead, Revision, Seconds, Stepped,
    Submission, SubmissionOf, SubmissionOutcome, SubmissionRead, SubmissionState, SubmitHead,
    Submitted, Withdrawal, WorktreeClaimed, WorktreeReleased,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// The words of a held record that carries none of the forge's.
pub const HELD_WITHOUT_WORDS: &str =
    "the forge refused its landing; the merge queue's record gives none of its words";

/// The words a submit whose answer is lost is refused with.
pub const ANSWER_LOST: &str = "the merge queue's answer to the submit could not be read";

/// The first submission of a place that a caller launched with no id, for a
/// test in which it is of no matter whose submission it is.
pub fn a_submission() -> SubmissionOf {
    SubmissionOf {
        place: "01jh0000000000000000000000".into(),
        launch: LaunchedBy::Caller { launch: None },
        number: 1,
        subject: None,
    }
}

/// What the fake merge queue does with a submission: refused or decided
/// at submit, or held and decided by the round that next reaches it.
#[derive(Clone, Debug)]
pub enum Plan {
    /// It lands, merged into its base.
    Land,
    Fail(String),
    /// It conflicts with its base on the files named, with the words.
    Conflict(Vec<String>, String),
    /// It conflicts on the files named, with the words, contested by the
    /// entries named, queued ahead of it, which its record and its
    /// outcome name
    /// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
    ConflictWith(Vec<String>, String, Vec<Contester>),
    /// Submit finds it in conflict with its base as it takes it in, on
    /// the files named, and answers with the outcome and its key, which
    /// it keeps owed to the place, so an inbox gives it too until the
    /// place confirms it.
    ConflictAtSubmit(Vec<String>, String),
    /// It is withdrawn, which no inbox gives.
    Withdraw,
    /// Submit refuses it with the reason.
    Refuse(String),
    /// It stays open through every round.
    Hold,
    /// The round that reaches it holds its landing, as a merge queue
    /// holds one the forge refused: its record held with `words` where
    /// `recorded`, else with words saying the merge queue's record gives
    /// none of the forge's, and a held outcome with `words` left in its
    /// place's inbox, as the merge queue's notice carries them. No round
    /// moves it after; pushed again it lands, and put back in the queue
    /// it lands at the next round unless decided otherwise
    /// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
    Held {
        words: String,
        recorded: bool,
    },
    /// Submit opens a request for the branch, or updates the one it
    /// opened, and makes no entry; `take_in` takes the request in as an
    /// entry, which comes to `then`, its outcome delivered to the request
    /// and left in the place's inbox as well only where `to_place`.
    Request {
        then: Box<Plan>,
        to_place: bool,
    },
    /// Submit makes it as the inner plan makes it, its request opened or
    /// its entry recorded and decided by its rounds, and answers it
    /// refused with [`ANSWER_LOST`], as a submit whose answer could not be
    /// read is answered. A take, a round and a decision read it as the
    /// inner plan.
    AnswerLost(Box<Plan>),
    /// Submit answers that it got no answer, with the words, and makes
    /// nothing.
    NoAnswer(String),
    /// Submit makes it as the inner plan makes it, as
    /// [`Plan::AnswerLost`] does, and answers that it got no answer, with
    /// the words.
    MadeWithNoAnswer(Box<Plan>, String),
}

/// What a request that was not taken in reads as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequestIs {
    Open,
    Closed,
    Gone,
    Draft,
    /// It cannot be read, with the words.
    Unreadable(String),
}

impl Plan {
    /// The plan a submission is made and decided by: this one, or the
    /// inner plan of a lost answer.
    fn made(&self) -> &Plan {
        match self {
            Plan::AnswerLost(inner) | Plan::MadeWithNoAnswer(inner, _) => inner.made(),
            plan => plan,
        }
    }
}

/// A request the fake opened for a branch, and what submit planned for
/// its next entry.
#[derive(Clone, Debug)]
struct Requested {
    number: String,
    target: String,
    location: String,
    /// The head and the priority its last submit gave.
    at: Revision,
    priority: i64,
    /// What the entry it is taken in as comes to, none once taken in.
    plan: Option<(Plan, bool)>,
}

/// The remote of the fake git that the fake merge queue lands each base
/// it is scripted at a revision on.
pub const QUEUE_REMOTE: &str = "queue";

/// The merge queue seam over the fake git: where each base lives, what
/// each submission comes to, every submission of each branch whoever
/// made it, and each place's pending outcomes. Submit holds no wait: a
/// submission is decided by a round, which `step` drives unless the
/// queue moves on its own, and its outcome is given through the place's
/// inbox under a key, `<id>:<state>`, at every inbox until the place
/// confirms it, logged as `confirm <key>`; or, where submit opens a
/// request, its entry is
/// made only once `take_in` takes the request in, and its outcome is
/// delivered to the request. A branch it is told it cannot read is passed
/// over by read-submission and the inbox, with its words, and decides
/// nothing of the others; the outcomes of submissions to it stay pending
/// until it reads again. It removes nothing of a place
/// (a-landed-submission-makes-the-work-over-and-flume-tidies-the-place-itself).
///
/// A base scripted at a revision lives on its remote [`QUEUE_REMOTE`] of
/// the fake git, which holds it there, and the host's fetcher reads its
/// head; a base scripted unlanded, or refused, is said so; every other
/// base lives in the host's own branch. It says where a base lives with
/// no call, logged as `base_lives <repository> <base>`, and fetches
/// nothing (flume-reads-whether-a-host-runs-sluice-from-one-fact).
///
/// A submission planned in conflict with entries ahead of it names them
/// on its record and its outcome, at the round that decides it, or a
/// take's at its submit. It reads one entry of a branch's queue by its
/// id, whoever made it, logged as `read_entry #<id> of <branch>`, none
/// where no submission to that branch holds the id
/// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
///
/// A test decides one entry by its id, takes one off the records, has the
/// branch's open one decided as the next submit is asked, before its
/// answer, and has the read of an entry by its id alone fail
/// (flume-confirms-an-outcome-only-once-it-acted-on-it). It reads a request
/// that it has not taken in as a test sets it, open where none did, logged
/// as `read_request #<n> of <branch>`
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
///
/// It forecasts a branch against its base as a test scripts it, each
/// answer standing until scripted again, or else clear at the base's
/// revision, logged as `forecast <branch> onto <base>`, adding no
/// submission.
///
/// It gives a place's checks as `queue-checks <base>`, naming no tool,
/// and logs no call for them, since forming a command is no act of the
/// merge queue
/// (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
///
/// It gives a place's refresh as `queue-refresh`, naming no tool, and
/// none once a test sets it to keep no copy, logging no call for either
/// (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
///
/// A landing it holds, as the forge refused it, stays held through every
/// round: `push_again` lands it as the same landing, `drop_held` puts it
/// back in the queue, and a later submit of its branch withdraws it
/// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
///
/// A test holds a branch on a check and a file with `hold_branch`, naming
/// the entries the hold keeps, and ends the hold with `release_branch`.
/// While it stands, those entries wait through every round, each read of
/// one gives the hold, and the inbox of the place that submitted one from
/// its worktree gives one notice of it under `<id>:held-<since>` until the
/// place confirms it. An entry by name, a take or one of a request has no
/// notice (a-key-the-tree-does-not-bear-out-holds-the-branch).
///
/// It opens and closes the branches it lands on for base places, as a
/// test scripts it or else by its own reading of the fake git, logged as
/// `open <branch> from <base>` and `close <branch> into <base>`; a branch
/// it opened is one it lands on. A submission by name, logged as `submit
/// <branch> named`, is decided in its record alone, its inbox giving
/// nothing for it (a-base-places-branch-is-the-merge-queues-to-make-and-close).
///
/// It takes a base into a branch it lands on as a test scripts it with
/// `plan_takes`, logged as `take <base> into <branch>`: landed where
/// nothing is scripted, the branch moved to a merge of the base's revision
/// taken; held under test until `decide_take` decides it; or failed, in
/// conflict at that revision, held by the forge, withdrawn or refused. A
/// take is recorded as a submission of the base targeted at the branch,
/// read back by read-taken, logged as `read_taken <branch> from <base>`,
/// or by its id, logged as `read_take #<id> of <base> into <branch>`,
/// and never as a submission of the branch itself; its outcome goes to no
/// inbox, and a close keeps a branch with a take open on it
/// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
///
/// It keeps each worktree's claim, by the place's location, with its
/// branch, until its release, logged as `claim_worktree <location> on
/// <branch>` and `release_worktree <location>`; a claim of a worktree it
/// holds is taken again. A test scripts each claim or each release
/// refused with words, nothing claimed or released then, or no claim
/// offered, as a merge queue that holds none, each claim and release then
/// answered not offered (a-worktree-names-its-one-submitter). A merge
/// queue it cannot read refuses no claim: only the script refuses one.
///
/// A test sets it silent with words, and answering again: while it is
/// silent, each read of a repository for status gives the last one it gave
/// whole, with when it gave it and the words, or could not read with the
/// words where it gave none. It keeps each such read's bound, apart from
/// its log. A submit, a take, a confirm or such a read that a test holds at
/// a gate ends halted once the test halts the gate, a submit or a take
/// making its entry all the same where the test chose so
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds). A test has
/// it answer a submit of a branch whose newest entry is open at the same
/// head and priority with that entry, as a merge queue that gives a live
/// entry back does. A later entry of a branch withdraws its live one, at
/// another head or another priority. Each submit and each take is logged
/// with the priority it was given, ` at <priority>` at its end, and each
/// entry's record gives its head and its priority
/// (a-submission-carries-its-places-priority).
///
/// It hears each repository's records as they stand, as a profile with a
/// subscription does, unless a test has it hear nothing; while it cannot be
/// read it hears nothing either. It logs a read of what was heard as `heard
/// <branch>`, and beside it `status <base>` only where the records of a base
/// that the branch was submitted to moved since they were last read so,
/// since that alone asks the merge queue. `asks` gives each call that asked
/// it (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
pub struct FakeMergeQueue {
    /// The plugin that it names, as scripted once.
    plugin: std::sync::OnceLock<String>,
    git: Arc<FakeGit>,
    state: Mutex<QueueState>,
    /// What runs once just before the next release of a worktree's claim
    /// is decided, where a test gave it.
    before_release: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    /// What a test has happen between the next submit's ask and the moment
    /// at which the queue takes it.
    before_taking: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    /// The gate each submit waits at, where a test set one, before it
    /// logs anything or reads the queue.
    submit_gate: Mutex<Option<Gate>>,
    /// The gate each confirm waits at, where a test set one, before it
    /// logs anything or reads the queue.
    confirm_gate: Mutex<Option<Gate>>,
    /// The gate each take waits at, where a test set one, before it logs
    /// anything or reads the queue.
    take_gate: Mutex<Option<Gate>>,
    /// The gate each read of a repository for status waits at, where a
    /// test set one, before it keeps its bound or reads the queue.
    read_gate: Mutex<Option<Gate>>,
    /// The host whose clock times each read of a repository it gives,
    /// where a test gave it one.
    clock: Mutex<Option<Arc<FakeHost>>>,
    pub log: Log,
}

/// A repository's read as it was given whole: when, the newest submission
/// of each branch it holds, the branches it passed over, and its copies.
#[derive(Clone)]
struct Whole {
    at: Seconds,
    submissions: BTreeMap<String, ReadAcross>,
    copies: CopiesRead,
}

#[derive(Default)]
struct QueueState {
    /// How many reads of an inbox from now on give no outcome yet.
    late_inboxes: usize,
    bases: BTreeMap<(String, String), BaseRevision>,
    /// The bases that the host's copy lacks, wherever they live.
    copy_lacks: BTreeSet<(String, String)>,
    submits: VecDeque<Plan>,
    /// The place each submit was given, in order, its drive among it.
    given: Vec<PlaceRef>,
    /// Whose submission each submit was asked as, in order, those among them
    /// that had no answer.
    asked_as: Vec<SubmissionOf>,
    /// The entry that each submission was given, by the queue's reading of
    /// whose it is; none where it reads none.
    numbered: Option<Vec<(SubmissionOf, Submission)>>,
    submissions: BTreeMap<(String, String), Vec<Submission>>,
    /// Each submission's plan and the place it came from, by id.
    plans: BTreeMap<String, (Plan, Option<String>)>,
    /// Each place's outcomes not yet confirmed, by location, each with
    /// the branch its submission was to, none where it was left pending
    /// with no branch.
    inboxes: BTreeMap<String, Vec<(Option<String>, Owed)>>,
    /// Each branch's request, by repository and branch.
    requests: BTreeMap<(String, String), Requested>,
    unreadable: Option<String>,
    /// The words every confirm is refused with, none while confirms are
    /// taken.
    confirms_refused: Option<String>,
    /// The words of each branch it cannot read, by repository and branch.
    refused: BTreeMap<(String, String), String>,
    moves_on_its_own: bool,
    /// The answer scripted for each branch's open, by repository and
    /// branch.
    opens: BTreeMap<(String, String), BranchOpened>,
    /// The answer scripted for each branch's close, by repository and
    /// branch.
    closes: BTreeMap<(String, String), BranchClosed>,
    /// The answer scripted for each branch's forecast, by repository and
    /// branch.
    forecasts: BTreeMap<(String, String), Forecast>,
    /// The answer scripted for whether it lands each base, by repository
    /// and base; it lands every other.
    lands: BTreeMap<(String, String), LandsOn>,
    /// What each request reads as, by its repository and number; every
    /// other is open.
    request_reads: BTreeMap<(String, String), RequestIs>,
    /// What the branch's open entry comes to as the next submit is asked,
    /// before it is answered.
    before_submit: Option<Plan>,
    /// The words every read of an entry by its id fails with, none while
    /// each is answered.
    entries_unread: Option<String>,
    /// Whether a withdraw of an open entry is asked and not done at once.
    withdraws_later: bool,
    /// What the next takes come to, in order; each one not planned
    /// lands.
    takes: VecDeque<Plan>,
    /// The base's revision each take took, by the take's id.
    taken: BTreeMap<String, Revision>,
    /// Each worktree's claim, by its place's location, with its branch.
    worktree_claims: BTreeMap<String, String>,
    /// The words every claim is refused with, none while claims are
    /// taken.
    claims_refused: Option<String>,
    /// The words every release is refused with, none while releases are
    /// taken.
    releases_refused: Option<String>,
    /// It offers no claim, as a merge queue that holds none.
    no_claims: bool,
    /// It keeps no copy of a repository, and so names no refresh; the
    /// host's fetcher, not the merge queue, says whether flume fetches
    /// for itself.
    no_copy: bool,
    /// The answer scripted for each repository's copies; a repository
    /// not set has none.
    copies: BTreeMap<String, CopiesRead>,
    /// The words it is silent with, none while it answers.
    silent: Option<String>,
    /// The last read of each repository for status that it gave whole.
    whole: BTreeMap<String, Whole>,
    /// The time a test set for its reads, over its clock's.
    reads_at: Option<Seconds>,
    /// Each read of a repository for status, by its repository and its
    /// bound.
    bounds: Vec<(String, Instant)>,
    /// It hears nothing, as a merge queue with no subscription.
    hears_nothing: bool,
    /// The records of each base as they were last read of what was heard, by
    /// repository and base.
    heard_at: BTreeMap<(String, String), Vec<Submission>>,
    /// A halted submit or take makes its entry all the same.
    halted_makes: bool,
    /// A submit at the head of the branch's newest entry, open still, is
    /// answered with that entry.
    gives_back: bool,
    next: u64,
    next_request: u64,
}

impl FakeMergeQueue {
    /// It names `plugin` as the one that it gives an agent's program.
    pub fn names_plugin(&self, plugin: &str) {
        self.plugin.get_or_init(|| plugin.to_string());
    }

    pub fn new(git: Arc<FakeGit>) -> FakeMergeQueue {
        FakeMergeQueue {
            plugin: Default::default(),
            git,
            state: Mutex::default(),
            before_release: Mutex::default(),
            before_taking: Mutex::default(),
            submit_gate: Mutex::default(),
            confirm_gate: Mutex::default(),
            take_gate: Mutex::default(),
            read_gate: Mutex::default(),
            clock: Mutex::default(),
            log: Log::default(),
        }
    }

    /// It hears nothing from now on, until [`FakeMergeQueue::hear_again`].
    pub fn hear_nothing(&self) {
        lock(&self.state).hears_nothing = true;
    }

    /// It hears each repository's records again.
    pub fn hear_again(&self) {
        lock(&self.state).hears_nothing = false;
    }

    /// Each call in its log that asked the merge queue something: not what
    /// was heard, nor what the host's own copy or its policy answers.
    pub fn asks(&self) -> Vec<String> {
        let silent = ["heard", "base_held", "base_lives", "lands_on"];
        let mut calls = self.log.calls();
        calls.retain(|call| !silent.contains(&call.split(' ').next().unwrap_or_default()));
        calls
    }

    /// The host's copy still holds `base` at `revision`, which its remote
    /// [`QUEUE_REMOTE`] no longer does.
    pub fn copy_lags(&self, repository: &str, base: &str, revision: &Revision) {
        self.git.add_remote(repository, QUEUE_REMOTE);
        let held = BaseRevision::At {
            revision: revision.clone(),
        };
        lock(&self.state)
            .bases
            .insert((repository.into(), base.into()), held);
    }

    /// The host's copy holds no `base` of its remote's, which the remote may
    /// still hold. Where the repository has no branch `base` of its own
    /// either, no ref of it is left, and it is unlanded.
    pub fn copy_lacks(&self, repository: &str, base: &str) {
        let key = (repository.into(), base.into());
        lock(&self.state).copy_lacks.insert(key);
    }

    /// Where `base` lives, as `base_lives` and `base_held` answer it: at
    /// a revision, held by its remote [`QUEUE_REMOTE`] of the fake git
    /// there; unlanded; or refused.
    pub fn set_base(&self, repository: &str, base: &str, answer: BaseRevision) {
        if let BaseRevision::At { revision } = &answer {
            self.git
                .set_remote(repository, QUEUE_REMOTE, base, revision);
        }
        lock(&self.state)
            .bases
            .insert((repository.into(), base.into()), answer);
    }

    /// The copies of `repository` it keeps, as copies answers them; a
    /// repository not set has none.
    pub fn set_copies(&self, repository: &str, answer: CopiesRead) {
        lock(&self.state).copies.insert(repository.into(), answer);
    }

    /// Whether it lands `base` in `repository`, as lands-on answers it;
    /// it lands every base not set.
    pub fn set_lands_on(&self, repository: &str, base: &str, answer: LandsOn) {
        lock(&self.state)
            .lands
            .insert((repository.into(), base.into()), answer);
    }

    /// The place each submit was given, in order, as the core handed it,
    /// its drive among it (a-submissions-drive-is-the-one-its-caller-names).
    pub fn given(&self) -> Vec<PlaceRef> {
        lock(&self.state).given.clone()
    }

    /// A submission asked again is the one that it made at first from now
    /// on, whatever its head, as a merge queue that reads whose each is.
    pub fn reads_numbers(&self) {
        lock(&self.state).numbered = Some(vec![]);
    }

    /// Whose submission each submit was asked as, in order, those among them
    /// that had no answer.
    pub fn asked_as(&self) -> Vec<SubmissionOf> {
        lock(&self.state).asked_as.clone()
    }

    /// What the next submissions come to, in order; each one not planned
    /// lands.
    pub fn plan_submits(&self, plans: Vec<Plan>) {
        lock(&self.state).submits.extend(plans);
    }

    /// What the next takes come to, in order; each one not planned lands
    /// at once. One planned as a request is never taken in.
    pub fn plan_takes(&self, plans: Vec<Plan>) {
        lock(&self.state).takes.extend(plans);
    }

    /// The newest take into `branch` that is open or held decided now by
    /// `plan`, as the merge queue's own round would decide it: landed as a
    /// merge of the base's revision it took into the branch, failed, in
    /// conflict at that revision, or withdrawn.
    pub fn decide_take(&self, repository: &str, branch: &str, plan: Plan) {
        let take = {
            let queue = lock(&self.state);
            queue
                .submissions
                .iter()
                .filter(|((at, _), _)| at == repository)
                .flat_map(|(_, all)| all.iter())
                .filter(|submission| {
                    submission.target == branch
                        && queue.taken.contains_key(&submission.id)
                        && (submission.state.open()
                            || matches!(submission.state, SubmissionState::Held { .. }))
                })
                .max_by_key(|submission| submission.id.parse::<u64>().unwrap_or(0))
                .cloned()
        };
        if let Some(take) = take {
            lock(&self.state)
                .plans
                .entry(take.id.clone())
                .or_insert((Plan::Land, None))
                .0 = plan.made().clone();
            self.settle(repository, &take);
        }
    }

    /// The request `number` of `repository` reads as `is` from now on; one
    /// not set is open.
    pub fn set_request(&self, repository: &str, number: &str, is: RequestIs) {
        lock(&self.state)
            .request_reads
            .insert((repository.into(), number.into()), is);
    }

    /// The entry `id`, whichever branch's it is, decided now by `plan`, as
    /// a round would decide it.
    pub fn decide_entry(&self, repository: &str, id: &str, plan: Plan) {
        let entry = lock(&self.state)
            .submissions
            .iter()
            .filter(|((at, _), _)| at == repository)
            .flat_map(|(_, all)| all.iter())
            .find(|submission| submission.id == id)
            .cloned();
        if let Some(entry) = entry {
            self.plan_entry(id, plan);
            self.settle(repository, &entry);
        }
    }

    /// The branch's open or held entry decided by `plan` once the next
    /// submit is asked, before its answer: after whatever its caller read
    /// first.
    pub fn decide_at_next_submit(&self, plan: Plan) {
        lock(&self.state).before_submit = Some(plan);
    }

    /// Every read of an entry by its id fails with `words` from now on,
    /// and every other call answers; none answers them again.
    pub fn refuse_entry_reads(&self, words: Option<&str>) {
        lock(&self.state).entries_unread = words.map(str::to_string);
    }

    /// Every withdraw of an open entry answers asked from now on, the entry
    /// left in the queue until the test lets it go with
    /// [`FakeMergeQueue::decide_entry`]; or, where not `later`, takes it out
    /// at once again.
    pub fn withdraw_later(&self, later: bool) {
        lock(&self.state).withdraws_later = later;
    }

    /// Each worktree's claim it holds, by its place's location, with its
    /// branch (a-worktree-names-its-one-submitter).
    pub fn worktree_claims(&self) -> BTreeMap<String, String> {
        lock(&self.state).worktree_claims.clone()
    }

    /// Every claim refused with `words` from now on, nothing claimed; none
    /// takes claims again.
    pub fn refuse_worktree_claims(&self, words: Option<&str>) {
        lock(&self.state).claims_refused = words.map(str::to_string);
    }

    /// Every release refused with `words` from now on, the claim kept;
    /// none takes releases again.
    pub fn refuse_worktree_releases(&self, words: Option<&str>) {
        lock(&self.state).releases_refused = words.map(str::to_string);
    }

    /// `act` runs once, just before the next release of a worktree's
    /// claim is decided, so a test reads what stands as it is asked.
    pub fn before_next_worktree_release(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_release).push(Box::new(act));
    }

    /// `act` happens once the next submit was asked and before the queue
    /// takes it, as a commit made while a busy merge queue comes to it.
    pub fn before_next_taking(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_taking).push(Box::new(act));
    }

    /// Each submit from now on waits at a gate until the test opens it, as
    /// a merge queue that has not yet answered holds its caller; it
    /// answers the gate.
    pub fn hold_submits(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.submit_gate) = Some(gate.clone());
        gate
    }

    /// Each confirm from now on waits at a gate until the test opens it,
    /// as [`FakeMergeQueue::hold_submits`] holds each submit; it answers
    /// the gate.
    pub fn hold_confirms(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.confirm_gate) = Some(gate.clone());
        gate
    }

    /// Each take from now on waits at a gate until the test opens it, as
    /// [`FakeMergeQueue::hold_submits`] holds each submit; it answers the
    /// gate.
    pub fn hold_takes(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.take_gate) = Some(gate.clone());
        gate
    }

    /// Each read of a repository for status from now on waits at a gate
    /// until the test opens it, as [`FakeMergeQueue::hold_submits`] holds
    /// each submit; it answers the gate.
    pub fn hold_repository_reads(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.read_gate) = Some(gate.clone());
        gate
    }

    /// Submits, takes, confirms and reads for status wait at no gate from
    /// now on, as those of a host started again, whose halt is not set.
    pub fn hold_none(&self) {
        for gate in [
            &self.submit_gate,
            &self.confirm_gate,
            &self.take_gate,
            &self.read_gate,
        ] {
            *lock(gate) = None;
        }
    }

    /// Whether a submit or a take halted at its gate makes its entry all
    /// the same, as a merge queue that took the ask and could not answer;
    /// it makes none until a test sets so.
    pub fn halted_makes_its_entry(&self, makes: bool) {
        lock(&self.state).halted_makes = makes;
    }

    /// A submit of a branch whose newest entry is open and at the same head
    /// is answered with that entry from now on, making none and taking no
    /// plan.
    pub fn give_open_entries_back(&self) {
        lock(&self.state).gives_back = true;
    }

    /// Each read of a repository for status is timed by `host`'s clock; at
    /// 0 where it has none.
    pub fn time_reads_by(&self, host: &Arc<FakeHost>) {
        *lock(&self.clock) = Some(host.clone());
    }

    /// Each read of a repository for status is timed at `at` from now on,
    /// over the clock's.
    pub fn read_at(&self, at: Seconds) {
        lock(&self.state).reads_at = Some(at);
    }

    /// It answers no read of a repository for status from now on, `words`
    /// saying why: each gives the last that it gave whole, or could not
    /// read. Every other call answers as before.
    pub fn go_silent(&self, words: &str) {
        lock(&self.state).silent = Some(words.into());
    }

    /// It answers again.
    pub fn answer_again(&self) {
        lock(&self.state).silent = None;
    }

    /// Each read of a repository for status it was asked, in order: its
    /// repository, and the moment it was to answer by.
    pub fn bounds(&self) -> Vec<(String, Instant)> {
        lock(&self.state).bounds.clone()
    }

    /// The time a read is given at: the one a test set, else its clock's,
    /// else 0.
    fn now(&self) -> Seconds {
        let set = lock(&self.state).reads_at;
        set.or_else(|| lock(&self.clock).as_ref().map(|host| host.now()))
            .unwrap_or_default()
    }

    /// The last read of `repository` it gave whole, for `branches`, with
    /// `words` saying why it is no newer; could not read where it gave
    /// none.
    fn last_whole(&self, repository: &str, branches: &[&str], words: &str) -> RepositoryRead {
        match lock(&self.state).whole.get(repository) {
            Some(whole) => RepositoryRead {
                submissions: branches
                    .iter()
                    .map(|branch| {
                        whole
                            .submissions
                            .get(*branch)
                            .cloned()
                            .unwrap_or_else(|| SubmissionRead::None.into())
                    })
                    .collect(),
                copies: whole.copies.clone(),
                last_read: Some(LastRead {
                    at: whole.at,
                    words: words.into(),
                }),
            },
            None => RepositoryRead {
                submissions: branches
                    .iter()
                    .map(|_| {
                        SubmissionRead::CouldNotRead {
                            reason: words.into(),
                        }
                        .into()
                    })
                    .collect(),
                copies: CopiesRead::CouldNotRead {
                    reason: words.into(),
                },
                last_read: None,
            },
        }
    }

    /// The newest submission of `branch` as the queue holds it, passing
    /// over each branch it cannot read.
    fn newest_of(queue: &QueueState, repository: &str, branch: &str) -> ReadAcross {
        if let Some(reason) = &queue.unreadable {
            return SubmissionRead::CouldNotRead {
                reason: reason.clone(),
            }
            .into();
        }
        let passed_over = Self::passed_over(queue, repository);
        let read = queue
            .submissions
            .get(&(repository.to_string(), branch.to_string()))
            .and_then(|all| {
                all.iter().rev().find(|submission| {
                    !passed_over
                        .iter()
                        .any(|over| over.branch == submission.target)
                })
            })
            .map_or(SubmissionRead::None, |submission| SubmissionRead::Found {
                submission: submission.clone(),
            });
        ReadAcross { read, passed_over }
    }

    /// Keeps what it holds of `repository` now as its last whole read, for
    /// every branch it holds a submission of; nothing while it cannot be
    /// read.
    fn keep_whole(&self, repository: &str) {
        let at = self.now();
        let mut queue = lock(&self.state);
        if queue.unreadable.is_some() {
            return;
        }
        let submissions = queue
            .submissions
            .keys()
            .filter(|(named, _)| named == repository)
            .map(|(_, branch)| (branch.clone(), Self::newest_of(&queue, repository, branch)))
            .collect();
        let copies = queue
            .copies
            .get(repository)
            .cloned()
            .unwrap_or(CopiesRead::Read { copies: vec![] });
        queue.whole.insert(
            repository.into(),
            Whole {
                at,
                submissions,
                copies,
            },
        );
    }

    /// It offers no claim from now on, as a merge queue that holds none:
    /// each claim and each release answered not offered.
    pub fn offer_no_worktree_claim(&self) {
        lock(&self.state).no_claims = true;
    }

    /// It keeps no copy from now on, as a merge queue whose profile names
    /// no refresh: refresh names none.
    pub fn keep_no_copy(&self) {
        lock(&self.state).no_copy = true;
    }

    /// Submit, inbox, step and read-submission each answer that the merge
    /// queue could not be read.
    pub fn unreadable(&self, reason: &str) {
        lock(&self.state).unreadable = Some(reason.into());
    }

    /// Every confirm answers that the merge queue could not be read, with
    /// `words`, leaving its outcome pending; none takes confirms again.
    pub fn refuse_confirms(&self, words: Option<&str>) {
        lock(&self.state).confirms_refused = words.map(str::to_string);
    }

    pub fn readable(&self) {
        lock(&self.state).unreadable = None;
    }

    /// `branch` cannot be read from now on, refused with `words`: read-
    /// submission and the inbox pass it over, and read every other branch
    /// still.
    pub fn refuse_branch(&self, repository: &str, branch: &str, words: &str) {
        lock(&self.state)
            .refused
            .insert((repository.into(), branch.into()), words.into());
    }

    /// `branch` reads again.
    pub fn read_branch(&self, repository: &str, branch: &str) {
        lock(&self.state)
            .refused
            .remove(&(repository.to_string(), branch.to_string()));
    }

    /// The queue moves on its own, as one a driver runs: step drives
    /// nothing, and a test runs each round with `run_round`.
    pub fn moves_on_its_own(&self) {
        lock(&self.state).moves_on_its_own = true;
    }

    /// Open of `branch` answers `answer` from now on, as given, making
    /// nothing; unscripted, open makes the branch at its base's revision,
    /// and refuses a branch already present or a base it cannot read.
    pub fn answer_open(&self, repository: &str, branch: &str, answer: BranchOpened) {
        lock(&self.state)
            .opens
            .insert((repository.into(), branch.into()), answer);
    }

    /// Close of `branch` answers `answer` from now on, as given, removing
    /// nothing; unscripted, close removes the branch, keeps one with a
    /// submission open or a commit its base lacks in its words, and
    /// answers gone where there is none.
    pub fn answer_close(&self, repository: &str, branch: &str, answer: BranchClosed) {
        lock(&self.state)
            .closes
            .insert((repository.into(), branch.into()), answer);
    }

    /// Forecast of `branch` answers `answer` at every ask from now on,
    /// until scripted again, adding no submission; unscripted, it is clear
    /// at its base's revision, the branch's head as the fake git holds it.
    pub fn answer_forecast(&self, repository: &str, branch: &str, answer: Forecast) {
        lock(&self.state)
            .forecasts
            .insert((repository.into(), branch.into()), answer);
    }

    /// A hand's submission of `branch` to `target`, in `state`.
    pub fn hand_submission(
        &self,
        repository: &str,
        branch: &str,
        target: &str,
        state: SubmissionState,
    ) -> Submission {
        let head = self.git.branch_head(repository, branch);
        let mut queue = lock(&self.state);
        Self::record(
            &mut queue,
            repository,
            branch,
            target,
            state,
            None,
            (head, 0),
        )
    }

    /// The head of the entry `id` of `repository` as its record names it from
    /// now on: another commit, or none, as an older merge queue names none.
    pub fn records_head(&self, repository: &str, id: &str, head: Option<&Revision>) {
        let mut queue = lock(&self.state);
        for ((at, _), all) in &mut queue.submissions {
            let entries = all
                .iter_mut()
                .filter(|one| at == repository && one.id == id);
            entries.for_each(|one| one.head = head.cloned());
        }
    }

    /// The entry `id` of `repository` held no longer, as a merge queue
    /// that let its record go.
    pub fn forget_entry(&self, repository: &str, id: &str) {
        let mut queue = lock(&self.state);
        for ((at, _), all) in &mut queue.submissions {
            if at == repository {
                all.retain(|submission| submission.id != id);
            }
        }
    }

    /// The entry `submission` of `repository` in `state` from now on, as
    /// the merge queue came to it on its own.
    pub fn comes_to(&self, repository: &str, submission: &Submission, state: SubmissionState) {
        self.set_state(repository, submission, state);
    }

    /// The submission `id`, a hand's among them, decided by `plan` at the
    /// round that next reaches it; `Plan::Hold` keeps it open through
    /// every round until it is decided.
    pub fn plan_entry(&self, id: &str, plan: Plan) {
        lock(&self.state)
            .plans
            .entry(id.into())
            .or_insert((Plan::Land, None))
            .0 = plan;
    }

    /// A hand's submission of `branch` to `target` that lands.
    pub fn hand_landing(&self, repository: &str, branch: &str, target: &str) -> Revision {
        let head = self.git.branch_head(repository, branch).expect("branch");
        let commit = self.git.merge(repository, target, &head);
        let mut queue = lock(&self.state);
        Self::record(
            &mut queue,
            repository,
            branch,
            target,
            SubmissionState::Landed {
                commit: commit.clone(),
            },
            None,
            (Some(head), 0),
        );
        commit
    }

    /// The newest open or held submission of `branch` decided now by
    /// `plan`, as a round the queue ran on its own would, or a hand
    /// withdrawing a held landing does.
    pub fn decide(&self, repository: &str, branch: &str, plan: Plan) {
        let open = self
            .submissions(repository, branch)
            .into_iter()
            .rev()
            .find(|submission| {
                submission.state.open() || matches!(submission.state, SubmissionState::Held { .. })
            });
        if let Some(submission) = open {
            lock(&self.state)
                .plans
                .entry(submission.id.clone())
                .or_insert((Plan::Land, None))
                .0 = plan.made().clone();
            self.settle(repository, &submission);
        }
    }

    /// `branch` of `repository` held on `hold`'s check and file since its
    /// time, keeping the open entries `entries`, by their ids, waiting: a
    /// take into the branch among them. Holding it again on the same hold
    /// with another entry has the hold keep that one too.
    pub fn hold_branch(&self, repository: &str, branch: &str, hold: &BranchHold, entries: &[&str]) {
        let mut queue = lock(&self.state);
        let mut told = vec![];
        for ((at, _), all) in &mut queue.submissions {
            for entry in all.iter_mut() {
                if at == repository
                    && entry.target == branch
                    && entry.state.open()
                    && entries.contains(&entry.id.as_str())
                    && entry.branch_hold.as_ref() != Some(hold)
                {
                    entry.state = SubmissionState::Waiting;
                    entry.branch_hold = Some(hold.clone());
                    if entry.request.is_none() {
                        told.push(entry.id.clone());
                    }
                }
            }
        }
        for id in told {
            let Some((_, Some(location))) = queue.plans.get(&id).cloned() else {
                continue;
            };
            let notice = SubmissionOutcome::BranchHeld {
                branch: branch.into(),
                hold: hold.clone(),
            };
            queue
                .inboxes
                .entry(location)
                .or_default()
                .push((Some(branch.into()), Self::handed(&id, notice)));
        }
    }

    /// The hold on `branch` of `repository` ended: its entries move at the
    /// next round, no record gives the hold and no inbox its notice.
    pub fn release_branch(&self, repository: &str, branch: &str) {
        let mut queue = lock(&self.state);
        let kept: Vec<String> = queue
            .submissions
            .iter_mut()
            .filter(|((at, _), _)| at == repository)
            .flat_map(|(_, all)| all.iter_mut())
            .filter(|entry| entry.target == branch && entry.branch_hold.is_some())
            .map(|entry| {
                entry.branch_hold = None;
                entry.id.clone()
            })
            .collect();
        Self::drop_notices(&mut queue, &kept);
    }

    /// The notices of a hold to the entries `ids`, given no more.
    fn drop_notices(queue: &mut QueueState, ids: &[String]) {
        for pending in queue.inboxes.values_mut() {
            pending.retain(|(_, handed)| {
                !(matches!(handed.outcome, SubmissionOutcome::BranchHeld { .. })
                    && ids.contains(&handed.submission))
            });
        }
        queue.inboxes.retain(|_, pending| !pending.is_empty());
    }

    /// One round of `base`'s queue: every open submission to it decided by
    /// its plan, one planned to stay open or that a hold on the branch
    /// keeps left open, and a held landing, which is not open, left held.
    pub fn run_round(&self, repository: &str, base: &str) {
        let open: Vec<Submission> = lock(&self.state)
            .submissions
            .iter()
            .filter(|((at, _), _)| at == repository)
            .flat_map(|(_, all)| all.iter())
            .filter(|submission| {
                submission.target == base
                    && submission.state.open()
                    && submission.branch_hold.is_none()
            })
            .cloned()
            .collect();
        for submission in open {
            self.settle(repository, &submission);
        }
    }

    /// The landing of `branch`'s held submission pushed again, as the
    /// operator pushes it: it lands as the same landing, merging the
    /// commit it was sent at, its outcome landed in its place's inbox.
    pub fn push_again(&self, repository: &str, branch: &str) -> Option<Revision> {
        let held = self.newest_held(repository, branch)?;
        let head = held.head.clone().unwrap_or_else(|| {
            self.git
                .branch_head(repository, branch)
                .expect("a submitted branch")
        });
        let commit = self.git.merge(repository, &held.target, &head);
        self.set_state(
            repository,
            &held,
            SubmissionState::Landed {
                commit: commit.clone(),
            },
        );
        self.deliver(
            &held,
            SubmissionOutcome::Landed {
                commit: commit.clone(),
            },
        );
        Some(commit)
    }

    /// `branch`'s held submission put back in the queue, waiting, as a
    /// held landing is dropped once another of its submissions left: its
    /// next round decides it by its plan, a landing unless a test decides
    /// it otherwise.
    pub fn drop_held(&self, repository: &str, branch: &str) {
        if let Some(held) = self.newest_held(repository, branch) {
            self.set_state(repository, &held, SubmissionState::Waiting);
        }
    }

    /// `branch`'s newest submission where it is held.
    fn newest_held(&self, repository: &str, branch: &str) -> Option<Submission> {
        self.submissions(repository, branch)
            .pop()
            .filter(|submission| matches!(submission.state, SubmissionState::Held { .. }))
    }

    /// `outcome` left in the inbox of the place `submission` came from,
    /// where it came from one.
    fn deliver(&self, submission: &Submission, outcome: SubmissionOutcome) {
        let mut queue = lock(&self.state);
        let Some((_, Some(location))) = queue.plans.get(&submission.id).cloned() else {
            return;
        };
        queue.inboxes.entry(location).or_default().push((
            Some(submission.target.clone()),
            Self::handed(&submission.id, outcome),
        ));
    }

    pub fn submissions(&self, repository: &str, branch: &str) -> Vec<Submission> {
        lock(&self.state)
            .submissions
            .get(&(repository.to_string(), branch.to_string()))
            .cloned()
            .unwrap_or_default()
    }

    /// The next `reads` of an inbox give no outcome, as reads made just
    /// before the merge queue decided.
    pub fn late_outcomes(&self, reads: usize) {
        lock(&self.state).late_inboxes = reads;
    }

    /// The outcomes pending for the place at `location`, unconfirmed.
    pub fn pending(&self, location: &str) -> Vec<SubmissionOutcome> {
        lock(&self.state)
            .inboxes
            .get(location)
            .into_iter()
            .flatten()
            .map(|(_, handed)| handed.outcome.clone())
            .collect()
    }

    /// `outcome` of `submission` left pending for the place at
    /// `location`, as a merge queue leaves one it could not deliver to
    /// its request, or one a place never confirmed.
    pub fn leave_pending(&self, location: &str, submission: &str, outcome: SubmissionOutcome) {
        lock(&self.state)
            .inboxes
            .entry(location.into())
            .or_default()
            .push((None, Self::handed(submission, outcome)));
    }

    /// An outcome as the inbox gives it, under its key.
    fn handed(submission: &str, outcome: SubmissionOutcome) -> Owed {
        let state = match &outcome {
            SubmissionOutcome::Landed { .. } => "landed".to_string(),
            SubmissionOutcome::Failed { .. } => "failed".to_string(),
            SubmissionOutcome::Conflict { .. } => "conflict".to_string(),
            SubmissionOutcome::Held { .. } => "held".to_string(),
            SubmissionOutcome::BranchHeld { hold, .. } => format!("held-{}", hold.since),
        };
        Owed {
            submission: submission.into(),
            key: Some(format!("{submission}:{state}")),
            outcome,
        }
    }

    /// `branch`'s request taken in as an entry, as an intake on whichever
    /// host takes the base's requests in does, coming to what submit
    /// planned for it; nothing where no request waits to be taken in.
    pub fn take_in(&self, repository: &str, branch: &str) -> Option<Submission> {
        let mut queue = lock(&self.state);
        let key = (repository.to_string(), branch.to_string());
        let request = queue.requests.get_mut(&key)?;
        let (plan, to_place) = request.plan.take()?;
        let (number, target, location, at) = (
            request.number.clone(),
            request.target.clone(),
            request.location.clone(),
            (Some(request.at.clone()), request.priority),
        );
        let submission = Self::record(
            &mut queue,
            repository,
            branch,
            &target,
            SubmissionState::Waiting,
            Some(number),
            at,
        );
        queue
            .plans
            .insert(submission.id.clone(), (plan, to_place.then_some(location)));
        Some(submission)
    }

    fn record(
        queue: &mut QueueState,
        repository: &str,
        branch: &str,
        target: &str,
        state: SubmissionState,
        request: Option<String>,
        (head, priority): (Option<Revision>, i64),
    ) -> Submission {
        queue.next += 1;
        let submission = Submission {
            id: queue.next.to_string(),
            branch: branch.into(),
            target: target.into(),
            state,
            request,
            head,
            priority: Some(priority),
            branch_hold: None,
        };
        queue
            .submissions
            .entry((repository.into(), branch.into()))
            .or_default()
            .push(submission.clone());
        submission
    }

    /// Each branch of `repository` it cannot read, with its words.
    fn passed_over(queue: &QueueState, repository: &str) -> Vec<PassedOver> {
        queue
            .refused
            .iter()
            .filter(|((at, _), _)| at == repository)
            .map(|((_, branch), words)| PassedOver {
                branch: branch.clone(),
                words: words.clone(),
            })
            .collect()
    }

    fn set_state(&self, repository: &str, submission: &Submission, state: SubmissionState) {
        let mut queue = lock(&self.state);
        if let Some(found) = queue
            .submissions
            .get_mut(&(repository.to_string(), submission.branch.clone()))
            .and_then(|all| all.iter_mut().find(|one| one.id == submission.id))
        {
            found.state = state;
            // A hold keeps only what waits in the queue.
            if !found.state.open() && found.branch_hold.take().is_some() {
                Self::drop_notices(&mut queue, std::slice::from_ref(&submission.id));
            }
        }
    }

    /// Whether no ref of `base` is left, so that no policy names it: where a
    /// merge queue lands a branch is read from the branch's own refs.
    fn no_ref_left(&self, repository: &str, base: &str) -> bool {
        let key = (repository.to_string(), base.to_string());
        let lacks = lock(&self.state).copy_lacks.contains(&key);
        lacks && !self.git.branch_exists(repository, base)
    }

    /// Where `base`'s revision is, as `base_held` answers it, unlogged.
    fn where_base(&self, repository: &str, base: &str) -> BaseRevision {
        if self.no_ref_left(repository, base) {
            return BaseRevision::Unlanded;
        }
        let key = (repository.to_string(), base.to_string());
        if lock(&self.state).copy_lacks.contains(&key) {
            return BaseRevision::Refused {
                reason: format!("the host's copy of {repository} holds no {base}"),
            };
        }
        if let Some(answer) = lock(&self.state)
            .bases
            .get(&(repository.to_string(), base.to_string()))
        {
            return answer.clone();
        }
        match self.git.branch_head(repository, base) {
            Some(revision) => BaseRevision::At { revision },
            None => BaseRevision::Refused {
                reason: format!("no branch {base} in {repository}"),
            },
        }
    }

    /// Decides an open submission by its plan, and leaves its outcome in
    /// its place's inbox; a take merges, or conflicts at, the base's
    /// revision it took.
    fn settle(&self, repository: &str, submission: &Submission) {
        let (plan, location, taken) = {
            let queue = lock(&self.state);
            let (plan, location) = queue
                .plans
                .get(&submission.id)
                .cloned()
                .unwrap_or((Plan::Land, None));
            (plan, location, queue.taken.get(&submission.id).cloned())
        };
        let (state, outcome) = match plan.made().clone() {
            Plan::Hold
            | Plan::Refuse(_)
            | Plan::ConflictAtSubmit(..)
            | Plan::Request { .. }
            | Plan::AnswerLost(_)
            | Plan::NoAnswer(_)
            | Plan::MadeWithNoAnswer(..) => return,
            Plan::Land => {
                let sent = taken.clone().or_else(|| submission.head.clone());
                let head = sent.unwrap_or_else(|| {
                    self.git
                        .branch_head(repository, &submission.branch)
                        .expect("a submitted branch")
                });
                let commit = self.git.merge(repository, &submission.target, &head);
                (
                    SubmissionState::Landed {
                        commit: commit.clone(),
                    },
                    Some(SubmissionOutcome::Landed { commit }),
                )
            }
            Plan::Fail(words) => (
                SubmissionState::Failed {
                    words: words.clone(),
                },
                Some(SubmissionOutcome::Failed { words }),
            ),
            Plan::Conflict(files, words) | Plan::ConflictWith(files, words, _) => {
                let with = match plan.made() {
                    Plan::ConflictWith(_, _, with) => with.clone(),
                    _ => vec![],
                };
                let base = taken.clone().unwrap_or_else(|| {
                    self.git
                        .branch_head(repository, &submission.target)
                        .expect("a base")
                });
                (
                    SubmissionState::Conflict {
                        files: files.clone(),
                        base: Some(base.clone()),
                        words: words.clone(),
                        with: with.clone(),
                    },
                    Some(SubmissionOutcome::Conflict {
                        files,
                        base,
                        words,
                        with,
                    }),
                )
            }
            Plan::Withdraw => (SubmissionState::Withdrawn, None),
            Plan::Held { words, recorded } => {
                // Held once: back in the queue, it lands at its next
                // round unless decided otherwise.
                if let Some(planned) = lock(&self.state).plans.get_mut(&submission.id) {
                    planned.0 = Plan::Land;
                }
                (
                    SubmissionState::Held {
                        words: if recorded {
                            words.clone()
                        } else {
                            HELD_WITHOUT_WORDS.into()
                        },
                    },
                    Some(SubmissionOutcome::Held { words }),
                )
            }
        };
        self.set_state(repository, submission, state);
        if let (Some(outcome), Some(location)) = (outcome, location) {
            lock(&self.state)
                .inboxes
                .entry(location)
                .or_default()
                .push((
                    Some(submission.target.clone()),
                    Self::handed(&submission.id, outcome),
                ));
        }
    }

    /// A submit of `branch` made as `plan` makes it, `location` the
    /// place whose inbox its outcomes are left in, none for a submission
    /// by name: refused, decided as it is taken in, a request opened, or
    /// an entry recorded for its rounds to decide.
    fn make(
        &self,
        queue: &mut QueueState,
        place: &PlaceRef,
        branch: &str,
        location: Option<String>,
        plan: Plan,
        (at, priority): (&Revision, i64),
    ) -> Submitted {
        if let Plan::Refuse(reason) = plan {
            return Submitted::Refused { reason };
        }
        if let Plan::NoAnswer(reason) = plan {
            return Submitted::Unanswered { reason };
        }
        // A later submission of the branch to its base withdraws its live
        // one there, held or open; a request is no entry yet, so it leaves
        // an open one.
        let requests = matches!(plan, Plan::Request { .. });
        if let Some(held) = queue
            .submissions
            .get_mut(&(place.repository.clone(), branch.to_string()))
            .and_then(|all| all.last_mut())
            .filter(|newest| {
                newest.target == place.base
                    && ((newest.state.open() && !requests)
                        || matches!(newest.state, SubmissionState::Held { .. }))
            })
        {
            held.state = SubmissionState::Withdrawn;
            let kept = held.branch_hold.take().map(|_| held.id.clone());
            Self::drop_notices(queue, kept.as_slice());
        }
        if let Plan::ConflictAtSubmit(files, words) = plan {
            let base = self
                .git
                .branch_head(&place.repository, &place.base)
                .expect("a base");
            let submission = Self::record(
                queue,
                &place.repository,
                branch,
                &place.base,
                SubmissionState::Conflict {
                    files: files.clone(),
                    base: Some(base.clone()),
                    words: words.clone(),
                    with: vec![],
                },
                None,
                (Some(at.clone()), priority),
            );
            let outcome = SubmissionOutcome::Conflict {
                files,
                base,
                words,
                with: vec![],
            };
            // Owed to the place it came from until it confirms it; a
            // submission by name has no place to owe it to.
            let key = match location {
                Some(location) => {
                    let handed = Self::handed(&submission.id, outcome.clone());
                    let key = handed.key.clone();
                    queue
                        .inboxes
                        .entry(location)
                        .or_default()
                        .push((Some(place.base.clone()), handed));
                    key
                }
                None => None,
            };
            return Submitted::Decided {
                submission,
                outcome,
                key,
            };
        }
        if let Plan::Request { then, to_place } = plan {
            let key = (place.repository.clone(), branch.to_string());
            let number = match queue.requests.get(&key) {
                Some(open) => open.number.clone(),
                None => {
                    queue.next_request += 1;
                    queue.next_request.to_string()
                }
            };
            queue.requests.insert(
                key,
                Requested {
                    number: number.clone(),
                    target: place.base.clone(),
                    location: place.location.clone(),
                    at: at.clone(),
                    priority,
                    plan: Some((*then, to_place && location.is_some())),
                },
            );
            return Submitted::Requested { request: number };
        }
        let submission = Self::record(
            queue,
            &place.repository,
            branch,
            &place.base,
            SubmissionState::Waiting,
            None,
            (Some(at.clone()), priority),
        );
        queue.plans.insert(submission.id.clone(), (plan, location));
        Submitted::Submitted { submission }
    }

    /// A submit past its gate. One of a worktree is of the commit that the
    /// worktree stands at as the queue takes it, whatever commit its asker
    /// read before, and its answer says so where that is another.
    fn submit_now(
        &self,
        place: &PlaceRef,
        of: &SubmissionOf,
        head: &SubmitHead,
        priority: i64,
    ) -> Submitted {
        // A submission by name comes from no worktree, so its outcome is
        // left in no place's inbox.
        let (branch, location) = match head {
            SubmitHead::Worktree { head } => {
                self.log.push(format!(
                    "submit {} {head} {} at {priority}",
                    place.branch, place.base
                ));
                (place.branch.clone(), Some(place.location.clone()))
            }
            SubmitHead::Branch { branch, .. } => {
                self.log
                    .push(format!("submit {branch} named at {priority}"));
                (branch.clone(), None)
            }
        };
        let acts: Vec<_> = lock(&self.before_taking).drain(..).collect();
        for act in acts {
            act();
        }
        let first = lock(&self.state).before_submit.take();
        if let Some(plan) = first {
            self.decide(&place.repository, &branch, plan);
        }
        let mut queue = lock(&self.state);
        queue.given.push(place.clone());
        if let Some(reason) = &queue.unreadable {
            return Submitted::Refused {
                reason: reason.clone(),
            };
        }
        let (asked, at) = match head {
            SubmitHead::Worktree { head } => {
                let stands = self.git.branch_head(&place.repository, &branch);
                (head, stands.unwrap_or_else(|| head.clone()))
            }
            SubmitHead::Branch { revision, .. } => (revision, revision.clone()),
        };
        let at = &at;
        let made_as = |submission: Submission| match submission.head.as_ref() == Some(asked) {
            true => Submitted::Submitted { submission },
            false => Submitted::Another { submission },
        };
        // A submit at the head of the branch's open entry gives it back.
        let numbered = queue.numbered.iter().flatten();
        let mut numbered = numbered.filter(|(made_as, _)| made_as.same_as(of));
        if let Some((_, submission)) = numbered.next().cloned() {
            return made_as(submission);
        }
        let open = queue
            .submissions
            .get(&(place.repository.clone(), branch.clone()))
            .and_then(|all| all.last())
            .filter(|newest| {
                newest.state.open()
                    && newest.head.as_ref() == Some(at)
                    && newest.priority == Some(priority)
            })
            .cloned();
        if let (Some(submission), true) = (open, queue.gives_back) {
            return made_as(submission);
        }
        let planned = queue.submits.pop_front().unwrap_or(Plan::Land);
        let made = self.make(
            &mut queue,
            place,
            &branch,
            location,
            planned.made().clone(),
            (at, priority),
        );
        if let (Some(numbered), Submitted::Submitted { submission }) = (&mut queue.numbered, &made)
        {
            numbered.push((of.clone(), submission.clone()));
        }
        match planned {
            Plan::AnswerLost(_) => Submitted::Refused {
                reason: ANSWER_LOST.into(),
            },
            Plan::MadeWithNoAnswer(_, reason) => Submitted::Unanswered { reason },
            _ => match made {
                Submitted::Submitted { submission } => made_as(submission),
                made => made,
            },
        }
    }

    /// A take past its gate.
    fn take_now(&self, place: &PlaceRef, revision: &Revision, priority: i64) -> Submitted {
        self.log.push(format!(
            "take {} into {} at {priority}",
            place.base, place.branch
        ));
        let repository = &place.repository;
        let (submission, lands_now) = {
            let mut queue = lock(&self.state);
            queue.given.push(place.clone());
            if let Some(reason) = &queue.unreadable {
                return Submitted::Refused {
                    reason: reason.clone(),
                };
            }
            let plan = queue.takes.pop_front().unwrap_or(Plan::Land).made().clone();
            let lands_now = matches!(plan, Plan::Land);
            let state = match &plan {
                Plan::Refuse(reason) => {
                    return Submitted::Refused {
                        reason: reason.clone(),
                    }
                }
                Plan::NoAnswer(reason) => {
                    return Submitted::Unanswered {
                        reason: reason.clone(),
                    }
                }
                Plan::Request { .. } => {
                    queue.next_request += 1;
                    let request = queue.next_request.to_string();
                    return Submitted::Requested { request };
                }
                Plan::Land | Plan::Hold | Plan::AnswerLost(_) | Plan::MadeWithNoAnswer(..) => {
                    SubmissionState::UnderTest
                }
                Plan::Fail(words) => SubmissionState::Failed {
                    words: words.clone(),
                },
                Plan::Conflict(files, words) | Plan::ConflictAtSubmit(files, words) => {
                    SubmissionState::Conflict {
                        files: files.clone(),
                        base: Some(revision.clone()),
                        words: words.clone(),
                        with: vec![],
                    }
                }
                Plan::ConflictWith(files, words, with) => SubmissionState::Conflict {
                    files: files.clone(),
                    base: Some(revision.clone()),
                    words: words.clone(),
                    with: with.clone(),
                },
                Plan::Withdraw => SubmissionState::Withdrawn,
                Plan::Held { words, recorded } => SubmissionState::Held {
                    words: if *recorded {
                        words.clone()
                    } else {
                        HELD_WITHOUT_WORDS.into()
                    },
                },
            };
            let submission = Self::record(
                &mut queue,
                repository,
                &place.base,
                &place.branch,
                state,
                None,
                (Some(revision.clone()), priority),
            );
            queue.taken.insert(submission.id.clone(), revision.clone());
            // A take held stays under test until a test decides it; a held
            // landing lands once decided.
            let rounds = match plan {
                Plan::Hold => Plan::Hold,
                _ => Plan::Land,
            };
            queue.plans.insert(submission.id.clone(), (rounds, None));
            (submission, lands_now)
        };
        if !lands_now {
            return Submitted::Submitted { submission };
        }
        self.settle(repository, &submission);
        let landed = self
            .submissions(repository, &place.base)
            .into_iter()
            .find(|one| one.id == submission.id)
            .unwrap_or(submission);
        Submitted::Submitted { submission: landed }
    }
}

impl MergeQueue for FakeMergeQueue {
    fn plugin(&self) -> Option<&str> {
        self.plugin.get().map(String::as_str)
    }

    fn submit(
        &self,
        place: &PlaceRef,
        of: &SubmissionOf,
        head: &SubmitHead,
        priority: i64,
    ) -> Submitted {
        lock(&self.state).asked_as.push(of.clone());
        let halted = lock(&self.submit_gate)
            .clone()
            .and_then(|gate| gate.wait().err());
        if let Some(words) = halted {
            if lock(&self.state).halted_makes {
                self.submit_now(place, of, head, priority);
            }
            Halted::end(words);
        }
        self.submit_now(place, of, head, priority)
    }

    fn inbox(&self, place: &PlaceRef) -> Inbox {
        self.log.push(format!("inbox {}", place.location));
        let mut queue = lock(&self.state);
        if let Some(reason) = &queue.unreadable {
            return Inbox::CouldNotRead {
                reason: reason.clone(),
            };
        }
        if queue.late_inboxes > 0 {
            queue.late_inboxes -= 1;
            return Inbox::Outcomes {
                outcomes: vec![],
                passed_over: vec![],
            };
        }
        let passed_over = Self::passed_over(&queue, &place.repository);
        let refused = |target: &Option<String>| {
            target.as_ref().is_some_and(|target| {
                passed_over
                    .iter()
                    .any(|over| over.branch.as_str() == target.as_str())
            })
        };
        let outcomes = queue
            .inboxes
            .get(&place.location)
            .into_iter()
            .flatten()
            .filter(|(target, _)| !refused(target))
            .map(|(_, handed)| handed.clone())
            .collect();
        Inbox::Outcomes {
            outcomes,
            passed_over,
        }
    }

    fn confirm(&self, place: &PlaceRef, key: &str) -> Confirmed {
        let gate = lock(&self.confirm_gate).clone();
        if let Some(gate) = gate {
            gate.pass();
        }
        self.log.push(format!("confirm {key}"));
        let mut queue = lock(&self.state);
        if let Some(reason) = queue
            .unreadable
            .as_ref()
            .or(queue.confirms_refused.as_ref())
        {
            return Confirmed::CouldNotRead {
                reason: reason.clone(),
            };
        }
        if let Some(pending) = queue.inboxes.get_mut(&place.location) {
            pending.retain(|(_, handed)| handed.key.as_deref() != Some(key));
            if pending.is_empty() {
                queue.inboxes.remove(&place.location);
            }
        }
        Confirmed::Confirmed
    }

    fn read_submissions(&self, repository: &str, branches: &[&str]) -> Vec<ReadAcross> {
        self.log.push(format!(
            "read_submission {repository} {}",
            branches.join(" ")
        ));
        let queue = lock(&self.state);
        branches
            .iter()
            .map(|branch| Self::newest_of(&queue, repository, branch))
            .collect()
    }

    fn heard(&self, repository: &str, base: &str, branch: &str) -> Option<ReadAcross> {
        self.log.push(format!("heard {branch}"));
        let mut queue = lock(&self.state);
        if queue.hears_nothing || queue.unreadable.is_some() {
            return None;
        }
        let own = queue
            .submissions
            .get(&(repository.to_string(), branch.to_string()));
        let mut bases: BTreeSet<String> = own
            .into_iter()
            .flatten()
            .map(|submission| submission.target.clone())
            .collect();
        if !bases.is_empty() {
            bases.insert(base.to_string());
        }
        for base in bases {
            let records: Vec<Submission> = queue
                .submissions
                .iter()
                .filter(|((at, _), _)| at == repository)
                .flat_map(|(_, all)| all.iter().filter(|one| one.target == base))
                .cloned()
                .collect();
            let key = (repository.to_string(), base);
            if queue.heard_at.get(&key) != Some(&records) {
                // A base with no record yet has none to ask for.
                if !records.is_empty() {
                    self.log.push(format!("status {}", key.1));
                }
                queue.heard_at.insert(key, records);
            }
        }
        Some(Self::newest_of(&queue, repository, branch))
    }

    /// The seam's own form while it answers, whatever the bound, which it
    /// keeps for the test; its last whole read while it is silent.
    fn read_repository(
        &self,
        repository: &str,
        branches: &[&str],
        until: Instant,
    ) -> RepositoryRead {
        let gate = lock(&self.read_gate).clone();
        if let Some(gate) = gate {
            gate.pass();
        }
        lock(&self.state).bounds.push((repository.into(), until));
        let silent = lock(&self.state).silent.clone();
        if let Some(words) = silent {
            return self.last_whole(repository, branches, &words);
        }
        let read = RepositoryRead {
            submissions: match branches {
                [] => vec![],
                branches => self.read_submissions(repository, branches),
            },
            copies: self.copies(repository),
            last_read: None,
        };
        self.keep_whole(repository);
        read
    }

    /// The entry `id` among the submissions to `branch`, whoever made it,
    /// a take into it among them, logged as `read_entry #<id> of
    /// <branch>`; none where no submission to `branch` holds that id.
    /// A conflict's record names no revision of the base here, as a merge
    /// queue records none for one it finds as it takes an entry in.
    fn read_entry(&self, repository: &str, branch: &str, id: &str) -> SubmissionRead {
        self.log.push(format!("read_entry #{id} of {branch}"));
        let queue = lock(&self.state);
        if let Some(reason) = queue.unreadable.as_ref().or(queue.entries_unread.as_ref()) {
            return SubmissionRead::CouldNotRead {
                reason: reason.clone(),
            };
        }
        if let Some(words) = queue
            .refused
            .get(&(repository.to_string(), branch.to_string()))
        {
            return SubmissionRead::CouldNotRead {
                reason: format!("{branch}: {words}"),
            };
        }
        queue
            .submissions
            .iter()
            .filter(|((at, _), _)| at == repository)
            .flat_map(|(_, all)| all.iter())
            .find(|submission| submission.target == branch && submission.id == id)
            .map_or(SubmissionRead::None, |submission| {
                let mut submission = submission.clone();
                if let SubmissionState::Conflict { base, .. } = &mut submission.state {
                    *base = None;
                }
                SubmissionRead::Found { submission }
            })
    }

    /// The entry `id` of `base`'s queue taken out where it is open or its
    /// landing is held, logged as `withdraw #<id> of <base>`; asked and left
    /// where a test has it so; decided where it left the queue first, and
    /// refused where the queue holds no such entry or cannot be read.
    fn withdraw(&self, repository: &str, base: &str, id: &str) -> Withdrawal {
        self.log.push(format!("withdraw #{id} of {base}"));
        let (entry, later) = {
            let queue = lock(&self.state);
            if let Some(reason) = &queue.unreadable {
                return Withdrawal::Refused {
                    reason: reason.clone(),
                };
            }
            let entry = queue
                .submissions
                .iter()
                .filter(|((at, _), _)| at == repository)
                .flat_map(|(_, all)| all.iter())
                .find(|submission| submission.target == base && submission.id == id)
                .cloned();
            (entry, queue.withdraws_later)
        };
        let Some(entry) = entry else {
            return Withdrawal::Refused {
                reason: format!("{base} has no entry #{id}"),
            };
        };
        match entry.state {
            SubmissionState::Withdrawn => Withdrawal::Withdrawn,
            SubmissionState::Waiting
            | SubmissionState::UnderTest
            | SubmissionState::Held { .. } => {
                if later {
                    return Withdrawal::Asked;
                }
                self.set_state(repository, &entry, SubmissionState::Withdrawn);
                Withdrawal::Withdrawn
            }
            SubmissionState::Landed { .. }
            | SubmissionState::Failed { .. }
            | SubmissionState::Conflict { .. } => Withdrawal::Decided,
        }
    }

    /// The take `id` of `base` into `branch`, whoever made it, as
    /// read-taken gives the newest, logged as `read_take #<id> of <base>
    /// into <branch>`; none where no take holds that id.
    fn read_take(&self, repository: &str, branch: &str, base: &str, id: &str) -> SubmissionRead {
        self.log
            .push(format!("read_take #{id} of {base} into {branch}"));
        let queue = lock(&self.state);
        if let Some(reason) = &queue.unreadable {
            return SubmissionRead::CouldNotRead {
                reason: reason.clone(),
            };
        }
        if let Some(words) = queue
            .refused
            .get(&(repository.to_string(), branch.to_string()))
        {
            return SubmissionRead::CouldNotRead {
                reason: format!("{branch}: {words}"),
            };
        }
        queue
            .submissions
            .get(&(repository.to_string(), base.to_string()))
            .into_iter()
            .flatten()
            .find(|submission| submission.target == branch && submission.id == id)
            .map_or(SubmissionRead::None, |submission| SubmissionRead::Found {
                submission: submission.clone(),
            })
    }

    /// The request `request` as a test set it, open where none did, logged
    /// as `read_request #<n> of <branch>`.
    fn read_request(&self, place: &PlaceRef, request: &str) -> RequestRead {
        self.log
            .push(format!("read_request #{request} of {}", place.branch));
        let queue = lock(&self.state);
        if let Some(reason) = &queue.unreadable {
            return RequestRead::CouldNotRead {
                reason: reason.clone(),
            };
        }
        let is = queue
            .request_reads
            .get(&(place.repository.clone(), request.to_string()));
        let why = match is {
            None | Some(RequestIs::Open) => return RequestRead::Held,
            Some(RequestIs::Unreadable(reason)) => {
                return RequestRead::CouldNotRead {
                    reason: reason.clone(),
                }
            }
            Some(RequestIs::Closed) => "is closed",
            Some(RequestIs::Gone) => "is gone",
            Some(RequestIs::Draft) => "is a draft",
        };
        RequestRead::NotHeld {
            words: format!("request #{request} {why}"),
        }
    }

    fn step(&self, repository: &str, base: &str) -> Stepped {
        self.log.push(format!("step {repository} {base}"));
        {
            let queue = lock(&self.state);
            if let Some(reason) = &queue.unreadable {
                return Stepped::CouldNotRead {
                    reason: reason.clone(),
                };
            }
            if queue.moves_on_its_own {
                return Stepped::MovesOnItsOwn;
            }
        }
        self.run_round(repository, base);
        Stepped::Stepped
    }

    /// Where the base lives, as [`FakeMergeQueue::set_base`] scripted it:
    /// on [`QUEUE_REMOTE`] where it was scripted at a revision, and in the
    /// host's own branch where it was not scripted. Unlanded where no ref of
    /// it is left.
    fn base_lives(&self, repository: &str, base: &str) -> BaseLives {
        self.log.push(format!("base_lives {repository} {base}"));
        if self.no_ref_left(repository, base) {
            return BaseLives::Unlanded;
        }
        match lock(&self.state)
            .bases
            .get(&(repository.to_string(), base.to_string()))
        {
            Some(BaseRevision::At { .. }) => BaseLives::Remote {
                remote: QUEUE_REMOTE.into(),
            },
            Some(BaseRevision::Unlanded) => BaseLives::Unlanded,
            Some(BaseRevision::Refused { reason }) => BaseLives::Refused {
                reason: reason.clone(),
            },
            None => BaseLives::Local,
        }
    }

    /// Where the base's revision is, as [`FakeMergeQueue::set_base`]
    /// scripted it or the fake git holds it, with no call.
    fn base_held(&self, repository: &str, base: &str) -> BaseRevision {
        self.log.push(format!("base_held {repository} {base}"));
        self.where_base(repository, base)
    }

    fn copies(&self, repository: &str) -> CopiesRead {
        self.log.push(format!("copies {repository}"));
        lock(&self.state)
            .copies
            .get(repository)
            .cloned()
            .unwrap_or(CopiesRead::Read { copies: vec![] })
    }

    fn lands_on(&self, repository: &str, base: &str) -> LandsOn {
        self.log.push(format!("lands_on {repository} {base}"));
        lock(&self.state)
            .lands
            .get(&(repository.to_string(), base.to_string()))
            .cloned()
            .unwrap_or(LandsOn::Lands)
    }

    fn open(&self, repository: &str, branch: &str, base: &str) -> BranchOpened {
        self.log.push(format!("open {branch} from {base}"));
        {
            let queue = lock(&self.state);
            if let Some(reason) = &queue.unreadable {
                return BranchOpened::Refused {
                    reason: reason.clone(),
                };
            }
            if let Some(answer) = queue
                .opens
                .get(&(repository.to_string(), branch.to_string()))
            {
                return answer.clone();
            }
        }
        if self.git.branch_exists(repository, branch) {
            return BranchOpened::Refused {
                reason: format!("{branch} already exists in {repository}"),
            };
        }
        let revision = match self.where_base(repository, base) {
            BaseRevision::At { revision } => revision,
            BaseRevision::Refused { reason } => return BranchOpened::Refused { reason },
            BaseRevision::Unlanded => match self.git.branch_head(repository, base) {
                Some(revision) => revision,
                None => {
                    return BranchOpened::Refused {
                        reason: format!("no branch {base} in {repository}"),
                    }
                }
            },
        };
        self.git.set_branch(repository, branch, &revision);
        BranchOpened::Made { revision }
    }

    fn close(&self, repository: &str, branch: &str, into: &str) -> BranchClosed {
        self.log.push(format!("close {branch} into {into}"));
        let key = (repository.to_string(), branch.to_string());
        {
            let queue = lock(&self.state);
            if let Some(reason) = &queue.unreadable {
                return BranchClosed::Kept {
                    reason: reason.clone(),
                };
            }
            if let Some(answer) = queue.closes.get(&key) {
                return answer.clone();
            }
            if let Some(open) = queue
                .submissions
                .get(&key)
                .into_iter()
                .flatten()
                .find(|submission| submission.state.open())
            {
                return BranchClosed::Kept {
                    reason: format!("{branch} has submission #{} open", open.id),
                };
            }
            // A take queued on the branch keeps it, as the merge queue
            // keeps a branch its queue still holds.
            if let Some(take) = queue
                .submissions
                .iter()
                .filter(|((at, _), _)| at == repository)
                .flat_map(|(_, all)| all.iter())
                .find(|submission| {
                    submission.target == branch
                        && queue.taken.contains_key(&submission.id)
                        && submission.state.open()
                })
            {
                return BranchClosed::Kept {
                    reason: format!("{branch} has take #{} of {} open", take.id, take.branch),
                };
            }
        }
        if !self.git.branch_exists(repository, branch) {
            return BranchClosed::Gone;
        }
        let lacking = self.git.lacking(repository, branch, into);
        if !lacking.is_empty() {
            let commits: Vec<String> = lacking.iter().map(ToString::to_string).collect();
            return BranchClosed::Kept {
                reason: format!("{branch} holds {} that {into} lacks", commits.join(", ")),
            };
        }
        self.git.delete_branch(repository, branch);
        BranchClosed::Removed
    }

    fn take(&self, place: &PlaceRef, revision: &Revision, priority: i64) -> Submitted {
        let halted = lock(&self.take_gate)
            .clone()
            .and_then(|gate| gate.wait().err());
        if let Some(words) = halted {
            if lock(&self.state).halted_makes {
                self.take_now(place, revision, priority);
            }
            Halted::end(words);
        }
        self.take_now(place, revision, priority)
    }

    fn read_taken(&self, repository: &str, branch: &str, base: &str) -> ReadAcross {
        self.log.push(format!("read_taken {branch} from {base}"));
        let queue = lock(&self.state);
        if let Some(reason) = &queue.unreadable {
            return SubmissionRead::CouldNotRead {
                reason: reason.clone(),
            }
            .into();
        }
        if let Some(words) = queue
            .refused
            .get(&(repository.to_string(), branch.to_string()))
        {
            return SubmissionRead::CouldNotRead {
                reason: format!("{branch}: {words}"),
            }
            .into();
        }
        queue
            .submissions
            .get(&(repository.to_string(), base.to_string()))
            .and_then(|all| all.iter().rev().find(|one| one.target == branch))
            .map_or(SubmissionRead::None, |submission| SubmissionRead::Found {
                submission: submission.clone(),
            })
            .into()
    }

    fn claim_worktree(&self, place: &PlaceRef) -> WorktreeClaimed {
        self.log.push(format!(
            "claim_worktree {} on {}",
            place.location, place.branch
        ));
        let mut queue = lock(&self.state);
        if queue.no_claims {
            return WorktreeClaimed::NotOffered;
        }
        if let Some(reason) = &queue.claims_refused {
            return WorktreeClaimed::Refused {
                reason: reason.clone(),
            };
        }
        queue
            .worktree_claims
            .insert(place.location.clone(), place.branch.clone());
        WorktreeClaimed::Taken
    }

    fn release_worktree(&self, place: &PlaceRef) -> WorktreeReleased {
        self.log
            .push(format!("release_worktree {}", place.location));
        let acts: Vec<Box<dyn FnOnce() + Send>> = lock(&self.before_release).drain(..).collect();
        for act in acts {
            act();
        }
        let mut queue = lock(&self.state);
        if queue.no_claims {
            return WorktreeReleased::NotOffered;
        }
        if let Some(reason) = &queue.releases_refused {
            return WorktreeReleased::Refused {
                reason: reason.clone(),
            };
        }
        queue.worktree_claims.remove(&place.location);
        WorktreeReleased::Released
    }

    fn checks(&self, place: &PlaceRef) -> String {
        format!("queue-checks {}", place.base)
    }

    fn refresh(&self, _place: &PlaceRef) -> Option<String> {
        (!lock(&self.state).no_copy).then(|| "queue-refresh".to_string())
    }

    fn forecast(&self, repository: &str, branch: &str, base: &str) -> Forecast {
        self.log.push(format!("forecast {branch} onto {base}"));
        {
            let queue = lock(&self.state);
            if let Some(reason) = &queue.unreadable {
                return Forecast::CouldNotRead {
                    reason: reason.clone(),
                };
            }
            if let Some(answer) = queue
                .forecasts
                .get(&(repository.to_string(), branch.to_string()))
            {
                return answer.clone();
            }
        }
        let Some(head) = self.git.branch_head(repository, branch) else {
            return Forecast::CouldNotRead {
                reason: format!("no branch {branch} in {repository}"),
            };
        };
        match self.where_base(repository, base) {
            BaseRevision::At { revision } => Forecast::Clear {
                head,
                onto: revision,
            },
            BaseRevision::Refused { reason } => Forecast::CouldNotRead { reason },
            BaseRevision::Unlanded => Forecast::CouldNotRead {
                reason: format!("the merge queue lands no {base} in {repository}"),
            },
        }
    }
}
