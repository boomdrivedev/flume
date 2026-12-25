//! A stage's start. Its settings are resolved from their eight layers, or
//! the stage is refused naming the setting
//! (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
//! It takes a fresh identity and secret. Its prompt is filled, or the
//! stage is refused naming the part. One agent opens through the agent
//! seam's command in its stream's terminal, never while another of the
//! place's agents is live, and only under the host's bound
//! (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
//! Each file that the command lists is written into the place's folder
//! before the terminal opens the agent. A start whose command lists a
//! file outside that folder is not opened.

use crate::accounts::{Choice, Programs};
use crate::batch::Carries;
use crate::live::LiveRead;
use crate::open_sessions::told;
use crate::prompt::{
    after_roles, asks, group_text, may_name, notes_path, render, session_part, way_to_stop_short,
};
use crate::room::Admit;
use crate::settings::{cannot_run, kind_started, program_name, with_drive, Resolution, RunsOn};
use crate::start_record::{record_path, start_record, RECORD_VARIABLE};
use crate::{repository_id, Engine, Step};
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A start written as live, its agent or its command still to open.
pub(crate) enum Claim {
    Agent(Box<AgentClaim>),
    /// A command stage's run, which is no agent.
    Run(Box<RunClaim>),
}

/// A command stage's run written as live, its script still to run: its
/// identity and secret, the place and its id in flume's store, which the
/// run reads as `FLUME_PLACE_ID`, the revision its place's newest
/// submission conflicts with, which it reads as `FLUME_CONFLICT_REVISION`,
/// the command's words, the terminal of its stream and the session it
/// runs in.
pub(crate) struct RunClaim {
    identity: Identity,
    secret: Secret,
    /// The words of its hold, which its terminal runs its program after.
    hold: Vec<String>,
    place: PlaceRef,
    /// The place's id in flume's store, the `store_id` status gives it
    /// (a-place-is-named-in-flumes-store-by-its-trace).
    place_id: String,
    /// The base's revision that the merge queue tested against, where the
    /// place's newest submission stood in conflict at the claim
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    conflict: Option<Revision>,
    words: Vec<String>,
    terminal: Arc<dyn Terminal>,
    opens_in: Option<SessionHeld>,
}

/// A start written as live, its agent still to open.
pub(crate) struct AgentClaim {
    identity: Identity,
    secret: Secret,
    /// The words of its hold, which its terminal runs its program after.
    hold: Vec<String>,
    text: String,
    place: PlaceRef,
    /// The settings the agent starts with.
    settings: Settings,
    /// The environment its account gives, each value read against the
    /// login environment.
    env: BTreeMap<String, String>,
    /// The start's record as the held state keeps it.
    record: StartRecord,
    agent: Arc<dyn Agent>,
    /// The session name the agent carries: a role's run's address.
    session: Option<String>,
    /// The terminal it opens in, its stream's as the host's
    /// configuration stands now.
    terminal: Arc<dyn Terminal>,
    /// The terminal's session the agent opens in, none when it opens
    /// beside the pane its settings name.
    opens_in: Option<SessionHeld>,
    /// The account the start runs under.
    account: Option<AccountHeld>,
    /// The value its agent profile passes for its mode, none when no
    /// layer gives one.
    mode: Option<String>,
    /// The session it resumes, carrying the conversation of the stage's
    /// start whose agent stopped at its account's usage limit, or whose
    /// conversation was reported lost.
    resume: Option<String>,
    /// Its program's own settings as the layers resolved them, which its
    /// profile takes, none when they give none.
    own: BTreeMap<String, serde_json::Value>,
}

impl Claim {
    /// The account the start runs under, none when it has no pool, and
    /// none for a command's run, which takes no account.
    pub(crate) fn account(&self) -> Option<&AccountHeld> {
        match self {
            Claim::Agent(claim) => claim.account.as_ref(),
            Claim::Run(_) => None,
        }
    }
}

/// What a start came to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Start {
    Opened(Identity),
    /// The terminal read the start held at a question its program asks
    /// before it starts, which flume does not answer: the start waits on
    /// a person with the question's words.
    Held(Identity),
    /// The terminal read the start's program not come up: never begun at
    /// once.
    NeverBegun(Identity),
    /// The host has no room, or stages waiting rank ahead of it.
    WaitingForRoom,
    /// The prompt asks for a part with nothing to fill it.
    Refused(PromptPart),
    /// Another run holds the place, with the words that name it: its
    /// stage, its run and its state. Nothing is opened, and a wait for
    /// room of a stage that does not hold the place ends
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    Holds(String),
    /// The session's stage no longer works at the entry it was recorded
    /// for, with the words that say so: nothing is written and nothing
    /// opened
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    Over(String),
    /// The terminal refused to open the agent.
    NotOpened(String),
    /// The terminal gave the open, or the run, no answer in time, with
    /// the words that say so: the stage is closed, and the start holds
    /// what its open may have left until the terminal answers for it.
    Unanswered(String),
    /// flume's store refused the start's run, with its words: no start is
    /// written and nothing opened, and the stage waits to start again at
    /// the next settle, its words kept. Where the store refused the wait
    /// too, no wait is written, and the next settle starts the stage
    /// (an-act-is-done-only-after-its-event-is-committed).
    Unrecorded(String),
    /// The place's lease is past its expiry by the host's clock, with the
    /// words that say so: nothing is written and nothing opened, and the
    /// stage starts at a settle once a renewal moves the expiry
    /// (a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing).
    Lapsed(String),
    /// The stage's settings name a program no agent profile answers for,
    /// or a variable the host user's login environment lacks.
    Unresolved(String),
    NoPlace,
}

/// Why flume starts a stage afresh on its own, with words of its own in
/// its prompt when it asks for `{{words}}`. Such a start counts toward no
/// bound of the kind's and waits on no caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StartReason {
    /// The stage's earlier agent stopped at its account's usage limit.
    Spent,
    /// The stage's earlier agent began without the settings its start
    /// recorded.
    Unsettled,
    /// The stage's earlier agent stopped at its account's usage limit, and
    /// this start resumes its conversation: its prompt is these words and
    /// the way to stop short alone.
    Carried,
    /// The stage, a conversation, was reported lost and its caller
    /// retried it, and this start resumes its conversation: its prompt is
    /// these words, the retry's words and the way to stop short.
    Resumed,
    /// The stage, a conversation, was reported lost and its caller
    /// retried it, and its conversation could not be carried: these words
    /// stand before the retry's in the stage's prompt.
    Lost,
    /// The stage's agent hibernated and a resume could not carry its
    /// conversation: these words stand before the resume's in the stage's
    /// prompt.
    Hibernated,
    /// The stage's agent hibernated and its caller resumed it with no
    /// words: these are the resume's words, before the way to stop short.
    Woken,
}

impl StartReason {
    /// flume's words for the fresh start.
    pub(crate) fn words(self) -> String {
        match self {
            StartReason::Spent => "The stage's earlier agent stopped at its account's usage limit, and this agent starts the stage afresh. What it committed is on the place's branch and what it left is in the place: read them and carry the stage on from there.".into(),
            StartReason::Unsettled => "The stage's earlier agent began without the settings its start recorded and was ended, and this agent starts the stage afresh. Anything it committed is on the place's branch and anything it left is in the place: read them and carry the stage on from there.".into(),
            StartReason::Carried => "Your last turn stopped at your account's usage limit. This session now goes on under an account of the pool, with its conversation as it stood: carry on from where you stopped.".into(),
            StartReason::Resumed => "Your session was lost and goes on here, with its conversation as it stood. Anything you had running then has stopped: read the place again before you carry on.".into(),
            StartReason::Lost => "The stage's earlier agent was lost, and its conversation could not be carried, so this agent starts the stage afresh. What it committed is on the place's branch and what it left is in the place: read them and carry the stage on from there.".into(),
            StartReason::Hibernated => "The stage's earlier agent hibernated, and its conversation could not be carried, so this agent starts the stage afresh. What it committed is on the place's branch and what it left is in the place: read them and carry the stage on from there.".into(),
            StartReason::Woken => "Your session hibernated and resumes here, with its conversation as it stood. Anything you had running in it then has stopped: read the place again before you carry on.".into(),
        }
    }
}

impl StartReason {
    /// flume's words for the fresh start after `start`, then the words
    /// `start` was given and each answer it took in its session, so none
    /// is lost with its agent.
    pub(crate) fn after(self, held: &HeldState, start: &StartHeld) -> String {
        then_words(self.words(), told(held, start).as_deref())
    }
}

/// The run that holds the place `held` against a start of the stage at
/// `index`, by its index, with words that name its stage, its run and its
/// state: for a simple kind's place, its live start, whichever stage's,
/// or its current stage, another than `index`, while it waits for room;
/// for a statechart kind's place, the session's own live start, since its
/// sessions run side by side as their join says, or the start of any
/// session of the same stage whose open went unanswered and is not exited,
/// since what it left may be an agent of that stage. None where no run
/// holds it (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
pub(crate) fn holding(held: &HeldState, index: usize) -> Option<(usize, String)> {
    let live = if held.place.kind.is_statechart() {
        let path = |at: usize| {
            held.stages[at]
                .session
                .as_ref()
                .map(|session| session.stage.as_str())
        };
        held.live_starts().find(|(at, _)| *at == index).or_else(|| {
            held.live_starts().find(|(at, start)| {
                start.unanswered.is_some() && path(*at).is_some() && path(*at) == path(index)
            })
        })
    } else {
        held.live_starts().next()
    };
    let (at, run) = match live {
        Some((at, start)) => (at, start.n),
        None if held.place.kind.is_statechart() => return None,
        None => {
            let at = held
                .current
                .filter(|&at| at != index && held.stages[at].state == StageState::WaitingForRoom)?;
            // The run that waits is the start its stage will make, or the
            // hibernated start a resume goes on with.
            let stage = &held.stages[at];
            let last = stage.start.as_ref().map_or(0, |start| start.n);
            let resumes = stage
                .room
                .as_ref()
                .and_then(|room| room.carry.as_ref())
                .is_some_and(|carry| carry.cause == CarryCause::Hibernated);
            let run = if resumes { last } else { last + 1 };
            (at, run)
        }
    };
    let stage = &held.stages[at];
    // An unanswered start holds its stage for what its open left, which the
    // stage's own state does not say.
    if let Some(words) = stage
        .start
        .as_ref()
        .filter(|start| !start.exited())
        .and_then(|start| start.unanswered.as_ref())
    {
        return Some((
            at,
            format!(
                "the stage {}'s run {run} holds the place {}: {words}, and no other try of the stage opens until nothing of it runs",
                stage.name, held.place.id
            ),
        ));
    }
    Some((
        at,
        format!(
            "the stage {}'s run {run} holds the place {}, {}: a place runs one stage at a time",
            stage.name,
            held.place.id,
            stage.state.word()
        ),
    ))
}

/// Takes the stage out of its wait for room, its words and its carry
/// gone with it, so the write that does so ends the wait in flume's store
/// (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
/// So is what a stage not reached kept of a wait that the store refused
/// ([`Engine::wait_or_due`]). Any other stage is left as it stands.
pub(crate) fn end_wait(stage: &mut StageHeld) {
    if matches!(
        stage.state,
        StageState::WaitingForRoom | StageState::NotReached
    ) {
        stage.state = StageState::NotReached;
        stage.room = None;
    }
}

/// The words that a settle starts a stage not reached with: those of the
/// wait that the store refused, where the stage kept it
/// ([`Engine::wait_or_due`]), else what a retry gave that no agent read.
pub(crate) fn due_words(stage: &StageHeld) -> Option<String> {
    match &stage.room {
        Some(room) => room.words.clone(),
        None => crate::acts::untaken_words(stage),
    }
}

/// `first`, then `words` when there are any, joined by a blank line.
fn then_words(first: String, words: Option<&str>) -> String {
    match words {
        Some(words) => format!("{first}\n\n{words}"),
        None => first,
    }
}

/// The words of a fresh start of `stage`: what the stage was sent back
/// with, then `words`, the start's own. Each fresh start is given the first
/// from the held stage alone, so no start and no wait for room keeps it
/// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
pub(crate) fn fresh_words(stage: &StageHeld, words: Option<&str>) -> Option<String> {
    match &stage.sent_back {
        Some(sent_back) => Some(then_words(sent_back.clone(), words)),
        None => words.map(str::to_string),
    }
}

/// Why a start after a spent agent carries no conversation when its
/// agent profile offers no carry.
pub(crate) const CARRIES_NONE: &str = "its agent profile carries no conversation";

/// Whether the start after `after`, the stage's start whose agent stopped
/// at its account's usage limit or whose conversation was reported lost,
/// carries that agent's conversation, as `carry`, its profile's answer
/// for the account chosen, says; or why not: the profile's words, or the
/// wait's when it may not carry, or that no account was chosen to carry
/// it to.
fn conversation(after: &CarryFrom, carry: Option<&Carry>) -> Conversation {
    let why = match carry {
        Some(Carry::Yes { .. }) => None,
        Some(Carry::No { why }) => Some(why.clone()),
        Some(Carry::NotOffered) => Some(CARRIES_NONE.to_string()),
        None => Some(
            after
                .why
                .clone()
                .filter(|_| !after.carry)
                .unwrap_or_else(|| "its start runs under no account".to_string()),
        ),
    };
    Conversation {
        from: after.start.start,
        cause: after.cause,
        carried: why.is_none(),
        why,
    }
}

/// A stage's settings as a start reads them before its account is
/// chosen: resolved as they stand, a layer above flume's default naming
/// its program or its stream having no pool; or, where neither holds, for
/// each program of its pool's accounts.
enum Resolving {
    Named(Box<Resolution>),
    Pool(RunsOn),
}

/// Why a start does not carry the conversation of a start that ran
/// `earlier`: the account chosen, `account`, runs `program`, and no
/// profile reads another program's session as its own.
fn another_program(account: &str, program: &str, earlier: &str) -> String {
    format!(
        "the account chosen, {account}, runs {program}, another program than its conversation's {earlier}"
    )
}

/// Begins the count of `stage` at its entry where it holds none: a stage
/// that waits to make the start `start`, at `at`, the branch's head then
/// `head`, `made_from` lines of `made.jsonl` held then and, for a stage
/// that proposes, Boom's last log entry then, `boom`. So what is made in
/// the place while the stage waits for room counts as its own, and a
/// stage that started at once counts from that start, as
/// [`carried_count`] begins it
/// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
fn entered(
    stage: &mut StageHeld,
    start: u32,
    at: Seconds,
    (head, made_from, boom): (&Revision, usize, Option<&BoomEntry>),
) {
    if stage.counts.is_none() {
        stage.counts = Some(Counted {
            start,
            at,
            head: head.clone(),
            made_from,
            boom: boom.cloned(),
        });
    }
}

/// The count a start of `stage` carries, its own point `own` where it
/// begins one: a stage with no count, never started, delivered since, sent
/// back to by a fix round or held before stages kept their count, begins
/// its count at this start, which carries none, unless it waited for room
/// since, which began its count at its entry; a repetition given a group
/// carries the count of the stage's last start where that start was given
/// the same group, by number and title, and counts from itself otherwise;
/// every other start, a repetition given no group among them, carries the
/// stage's count. Nothing asks why the stage starts.
fn carried_count(
    stage: &mut StageHeld,
    group: Option<&GroupHeld>,
    own: Counted,
) -> Option<Counted> {
    let Some(counts) = stage.counts.clone() else {
        stage.counts = Some(own);
        return None;
    };
    match group {
        Some(group) => stage
            .start
            .as_ref()
            .filter(|last| {
                last.group
                    .as_ref()
                    .is_some_and(|given| same_group(given, group))
            })
            .map(StartHeld::counted),
        None => Some(counts),
    }
}

/// Whether two repetitions were given the same group, by its number and
/// its title, as a group is read at the head.
fn same_group(one: &GroupHeld, other: &GroupHeld) -> bool {
    one.number == other.number && one.title == other.title
}

/// What readiness came to, as a prompt's `{{unready}}` gives it.
fn unready(readiness: &Readiness) -> String {
    match readiness.failed() {
        Some(step) => format!(
            "The place's readiness failed at {}: {}",
            step.step, step.words
        ),
        None if readiness.steps.is_empty() => "The repository declares no readiness.".into(),
        None => "The place's readiness passed.".into(),
    }
}

impl Engine {
    /// A report's path: under the place's own folder for `{{state}}`, or
    /// inside the place. Only a place launched before a report had to lie
    /// in the place's own folder holds one inside it, and it reads it there
    /// as its launch read its kind
    /// (a-steps-report-is-written-where-no-gate-reads,
    /// a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    pub(crate) fn report_path(&self, place: &PlaceRecord, path: &str) -> String {
        match path.strip_prefix("{{state}}") {
            Some(rest) => format!("{}{rest}", self.store.folder(&place.id)),
            None => format!("{}/{path}", place.location),
        }
    }

    /// A repository's id: of its common git directory, or of its
    /// location when git cannot say.
    pub(crate) fn repository_id_of(&self, repository: &str) -> String {
        let common = self
            .history
            .common_dir(repository)
            .unwrap_or_else(|| repository.to_string());
        repository_id(&common)
    }

    /// The identity of the stage's next start, its repository named by
    /// its id: a fresh run numbered one past the stage's last start in the
    /// held document, from 1. A run that flume's store took while its
    /// start's write did not land is numbered again so, and committed again
    /// as a repeat (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
    pub(crate) fn next_identity(&self, held: &HeldState, index: usize) -> Identity {
        let last = held.stages[index].start.as_ref().map_or(0, |start| start.n);
        Identity {
            repository: self.repository_id_of(&held.place.repository),
            place: held.place.short(),
            stage: held.declared(index).name.clone(),
            start: last + 1,
            resume: 0,
        }
    }

    /// The roles a stop-short of the place may name, read from the host's
    /// sources as they stand now: every role they declare with words of
    /// what it answers, but the place's own when it is a role's run, its
    /// stream's first.
    pub(crate) fn may_name(&self, held: &HeldState) -> Vec<AnsweringRole> {
        may_name(
            self.host.answering(),
            &held.place.stream.name,
            held.role.as_deref(),
        )
    }

    /// The kinds a role's place's entry names its projects' kinds by,
    /// each with its words, as the host's sources' roles give them now,
    /// as `may_name` reads the roles; none for a place of no role's, or
    /// whose address no source gives a run.
    pub(crate) fn kinds_named(&self, held: &HeldState) -> BTreeMap<String, String> {
        let Some(address) = held.role.as_deref() else {
            return BTreeMap::new();
        };
        match self.host.roles().declared(address) {
            Ok(RoleEntry::Run(run)) => run.kinds,
            _ => BTreeMap::new(),
        }
    }

    /// The stage's prompt filled for `identity`'s start, or the first
    /// part it asks for with nothing to fill it
    /// (a-prompt-is-filled-whole-and-never-sent-with-a-blank). The way to
    /// stop short is in every prompt, as `agent`, the profile of the
    /// stage's program, gives it, saying it is the agent's one way to ask
    /// (each-prompt-gives-its-agent-the-one-way-to-stop-short). A first
    /// stage started in a place that could not be made ready carries the
    /// step and its words. A repeating stage fills `{{group}}` with
    /// `group`, the start's, which is none when the change could not be
    /// read, and `{{notes}}` with its notes' path. A stage that does not
    /// repeat fills neither. The roles in `listed`, which a stop-short may
    /// name, come last, after every part the stage's repetitions share,
    /// and after them the kinds `kinds` that a role's entry names
    /// (a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
    /// The start's `batch`, what waits at the address of the place's agent,
    /// comes just before the way to stop short, wherever its template puts
    /// that way.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fill(
        &self,
        held: &HeldState,
        index: usize,
        identity: &Identity,
        words: Option<&str>,
        agent: Option<&dyn Agent>,
        group: Option<Option<&GroupHeld>>,
        listed: &[AnsweringRole],
        kinds: &BTreeMap<String, String>,
        batch: Option<&str>,
    ) -> Result<String, PromptPart> {
        let place = &held.place;
        let stage = held.declared(index);
        let bound = self.bound(place).ok();
        let change = bound.as_ref().and_then(|bound| bound.change.clone());
        // The place's checks are its bound merge queue's, formed and never
        // run; a place with no branch, a standing role's, has none
        // (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
        let checks = bound
            .and_then(|bound| bound.merge_queue)
            .filter(|_| !place.branch.is_empty())
            .map(|merge_queue| merge_queue.checks(&place.place_ref()));
        // A stage that proposes is told its origin and its wait on the
        // person's round just before the way to stop short, wherever its
        // template puts that way
        // (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
        let proposing = place
            .claims_origin
            .as_deref()
            .filter(|_| stage.proposes() || stage.talk())
            .map(|origin| match stage.proposes() {
                true => crate::prompt::proposing_text(origin),
                false => crate::prompt::talk_text(origin),
            });
        let stop_short = agent.map(|agent| {
            let way = way_to_stop_short(agent, identity);
            [batch, proposing.as_deref(), Some(&way)]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("\n\n")
        });
        let fill = |part: PromptPart| -> Option<String> {
            match part {
                PromptPart::Brief => place.brief.clone(),
                PromptPart::Name => Some(place.name.clone()),
                PromptPart::Kind => Some(place.kind.name.clone()),
                PromptPart::Stage => Some(stage.name.clone()),
                PromptPart::Branch => Some(place.branch.clone()),
                PromptPart::Base => Some(place.base.clone()),
                PromptPart::Place => Some(place.location.clone()),
                PromptPart::Change => change.as_ref().map(|change| change.path(&place.name)),
                PromptPart::Report => match stage.deliverables.first() {
                    Some(Deliverable::Report { path }) => Some(self.report_path(place, path)),
                    Some(Deliverable::CommittedReport { path }) => Some(path.clone()),
                    _ => None,
                },
                PromptPart::Words => words.map(str::to_string),
                PromptPart::Unready => Some(unready(&held.readiness)),
                PromptPart::Needs => stop_short.clone(),
                PromptPart::Made => (!stage.makes.is_empty()).then(|| self.made_path(&place.id)),
                PromptPart::Group => group.filter(|_| stage.repeats).map(group_text),
                PromptPart::Notes => stage
                    .repeats
                    .then(|| notes_path(&self.store.folder(&place.id), &stage.name)),
                PromptPart::Session | PromptPart::File => {
                    session_part(part, held.stages[index].session.as_ref())
                }
                PromptPart::Checks => checks.clone(),
            }
        };
        let mut text = render(&stage.prompt, fill)?;
        if !asks(&stage.prompt, PromptPart::Needs) {
            text.push_str("\n\n");
            text.push_str(&stop_short.clone().ok_or(PromptPart::Needs)?);
        }
        if index == 0
            && held.readiness.failed().is_some()
            && !asks(&stage.prompt, PromptPart::Unready)
        {
            text.push_str("\n\n");
            text.push_str(&unready(&held.readiness));
        }
        if let Some(after) =
            agent.and_then(|agent| after_roles(listed, kinds, &place.stream.name, agent))
        {
            text.push_str("\n\n");
            text.push_str(&after);
        }
        Ok(text)
    }

    /// The task group a start of the stage at `index` takes at `head`,
    /// for a repeating stage: the first of the change's groups holding a
    /// task unticked there, or none when every task is ticked or the
    /// change holds none. None for a stage that does not repeat,
    /// and for a change that cannot be read at `head`, which gives a
    /// repetition nothing to work from.
    pub(crate) fn group_at(
        &self,
        held: &HeldState,
        index: usize,
        head: &Revision,
    ) -> Option<Option<GroupHeld>> {
        let place = &held.place;
        if !held.declared(index).repeats {
            return None;
        }
        let change = self.bound(place).ok()?.change?;
        let ChangeRead::Read { facts } = change.read_change(&place.repository, head, &place.name)
        else {
            return None;
        };
        Some(facts.first_unticked_group().map(|at| {
            let group = &facts.groups[at];
            GroupHeld {
                index: at,
                number: group.number.clone(),
                title: group.title.clone(),
                tasks: facts.tasks_of(at).map(|task| task.text.clone()).collect(),
            }
        }))
    }

    /// Starts the stage at `index` with one fresh agent and `words` in
    /// its prompt, admitted under the host's room lock. The start is
    /// written to held state as live while there is room and no stage
    /// waiting ranks ahead of it. So two acts at once open one agent, and
    /// two settles at once never start past the bound
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
    /// The agent is opened once the lock is released. Otherwise the stage
    /// waits for room with its words.
    pub(crate) fn start_stage(&self, id: &PlaceId, index: usize, words: Option<String>) -> Start {
        let claimed = {
            let _room = self.host.room();
            let queue = self.queue();
            self.claim(id, index, words, Admit::Queue(&queue))
        };
        match claimed {
            Ok(claim) => self.open(id, claim),
            Err(start) => start,
        }
    }

    /// Claims the stage's start in held state, called under the room lock.
    /// The start is refused naming the part its prompt cannot fill, left
    /// waiting for room when `admit` says so with its wait to carry a
    /// conversation kept, or written as live. A start after its stage's
    /// agent stopped at its account's usage limit, or after its caller's
    /// retry of a conversation reported lost, resumes that agent's
    /// conversation when the stage's profile answers that the chosen
    /// account reaches it. Its prompt is then flume's words, a lost one's
    /// retry's words, and the way to stop short, and its record names the
    /// session. Otherwise it starts afresh, saying why. Such a start, and a
    /// lost conversation's fresh start, waits for room while the profile's
    /// live reads a process running the conversation, or cannot read
    /// whether one does, or while the agent that the terminal brought back
    /// in the lost start's pane stands
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    /// Every agent's start first ends, once quiet, each copy the terminal
    /// brought back under an earlier start of the place whose exit was
    /// heard, and waits for room while one stands not quiet, unread or in
    /// a conversation's pane, its wait naming it
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    /// A resume of a hibernated start is read as a lost conversation's
    /// retry is: the account its agent ran under comes first while it is
    /// usable, the profile is asked, and the wait holds while a process
    /// runs the conversation. When it carries, the start is that start's
    /// resume. Its identity is the start's number with the next resume's,
    /// the stage's starts are kept, and what the start was given and took
    /// is taken over with the resume appended. Its prompt is the resume's
    /// words, then the way to stop short. When it does not carry, it is the
    /// next start, with the stage's prompt and flume's words before the
    /// resume's (a-resume-goes-on-with-the-hibernating-stages-own-session).
    pub(crate) fn claim(
        &self,
        id: &PlaceId,
        index: usize,
        words: Option<String>,
        admit: Admit<'_>,
    ) -> Result<Claim, Start> {
        let Some(read) = self.store.read(id) else {
            return Err(Start::NoPlace);
        };
        if let Some(words) = self.lease_lapsed(&read.state) {
            return Err(Start::Lapsed(words));
        }
        // A session of a statechart stage's entry that is over starts no
        // agent, whatever would start it: a retry, a wait for room, or the
        // start after a spent account or an unsettled agent. Before any
        // other session starts, the agent of each such session is ended as
        // a stop with no force would, so none works on beside it
        // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
        if let Some(words) = crate::chart::over(&read.state, index) {
            return Err(Start::Over(words));
        }
        if read.state.chart.is_some() {
            self.end_over_agents(id, &read.state, index);
        }
        // A command stage's session is no agent's: its run takes a path of
        // its own.
        if read.state.stages[index]
            .session
            .as_ref()
            .is_some_and(|session| !session.command.is_empty())
        {
            return self.claim_run(id, index, admit.queue());
        }
        // Before an agent's start opens, each copy the terminal brought
        // back under an earlier start of the place whose exit was heard is
        // ended once quiet, and one that stands holds the start, after
        // what holds a carried conversation
        // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
        let copies = self.end_copies(id, &read.state, index);
        let place = &read.state.place;
        let queue = admit.queue();
        // A stream whose labels are at fault, or whose multiplexer names a
        // terminal profile the resolver does not carry, starts no stage:
        // its words refuse the start before its settings are resolved.
        // When the settings name no pane and no session, the stream's word
        // for the stage's kind or the stage is read once they are
        // resolved, and refuses the start when that word is at fault.
        // A stage whose settings name no program above flume's default, on
        // a pool, is read for each program of its pool's accounts, the
        // session it opens in read from its settings before the program,
        // which name none; every other is resolved as it stands
        // (flume-runs-every-program-its-terminal-can-start-under-a-profile).
        let stage = read.state.declared(index);
        let pool_room = queue
            .stream_pool(&place.stream.name)
            .and_then(|(_, room)| room);
        let reading = match (
            queue.stream(&place.stream.name).fault,
            self.stream_terminal(&place.stream.name),
        ) {
            (Some(fault), _) | (None, Err(fault)) => Err(fault),
            (None, Ok(terminal)) => self.resolve(place, stage, None).and_then(|resolved| {
                let opens_in = queue.session_of(
                    &place.stream.name,
                    &place.kind.name,
                    &stage.name,
                    &resolved.settings,
                )?;
                let reading = match pool_room {
                    Some(room) if !resolved.names_program() => Resolving::Pool(
                        self.runs_on(
                            place,
                            stage,
                            room.accounts
                                .iter()
                                .map(|room| room.account.program.as_str()),
                        ),
                    ),
                    _ => Resolving::Named(Box::new(self.checked(resolved, stage)?)),
                };
                Ok((reading, terminal, opens_in))
            }),
        };
        let now = self.host.now();
        let programs = match &reading {
            Ok((Resolving::Pool(runs), _, _)) => Programs::of_pool(runs),
            Ok((Resolving::Named(resolution), _, _)) => {
                Programs::named(resolution.resolved.settings.program.as_deref())
            }
            Err(_) => Programs::default(),
        };
        let stage_name = &stage.name;
        // A stage waiting after its agent stopped at its account's usage
        // limit, or after its caller's retry of a conversation reported
        // lost: its profile is asked, under the room lock once an account
        // is chosen, whether that account reaches the agent's conversation.
        let after = read.state.stages[index]
            .room
            .as_ref()
            .and_then(|room| room.carry.clone());
        let lost = after
            .as_ref()
            .is_some_and(|after| after.cause == CarryCause::Lost);
        // A resume of a hibernated start, read as a lost conversation's
        // retry is.
        let hibernated = after
            .as_ref()
            .is_some_and(|after| after.cause == CarryCause::Hibernated);
        // The lost or hibernated start, while it is the stage's last: the
        // account it ran under holds its conversation.
        let lost_start = read.state.stages[index]
            .start
            .as_ref()
            .filter(|start| {
                (lost || hibernated)
                    && after
                        .as_ref()
                        .is_some_and(|after| after.start == start.identity)
            })
            .cloned();
        let chosen = match &reading {
            Ok(_) => self.choose_account(
                place,
                stage_name,
                &programs,
                lost_start.as_ref().and_then(|start| start.account.as_ref()),
                queue,
            ),
            Err(_) => Choice::NoPool,
        };
        // The resolution of the program the account chosen runs, or, while
        // the stage waits for an account, of the first program of its
        // pool's that can run it, so its prompt is filled as a start would
        // fill it.
        let resolution = reading.and_then(|(reading, terminal, opens_in)| {
            let resolution = match reading {
                Resolving::Named(resolution) => Ok(*resolution),
                Resolving::Pool(runs) => {
                    let chosen = match &chosen {
                        Choice::Chose { account, .. } => Some(account.program.as_str()),
                        _ => None,
                    };
                    let pool = queue.pool_of(&place.stream.name).unwrap_or_default();
                    let refused = cannot_run(stage_name, pool, &programs.refused);
                    runs.into_iter()
                        .filter(|(program, _)| chosen.is_none_or(|chosen| chosen == program))
                        .find_map(|(_, resolution)| resolution.ok())
                        .ok_or(refused)
                }
            };
            resolution.map(|resolution| (resolution, terminal, opens_in))
        });
        let program = resolution
            .as_ref()
            .ok()
            .and_then(|(resolution, _, _)| resolution.resolved.settings.program.clone());
        let env = match &chosen {
            Choice::Chose { account, .. } => self.account_env(account, stage_name),
            _ => Ok(BTreeMap::new()),
        };
        let resolution = match (&chosen, env.as_ref()) {
            (Choice::Undeclared(reason) | Choice::NoAccount(reason), _) | (_, Err(reason)) => {
                Err(reason.clone())
            }
            _ => resolution,
        };
        let mut env = env.unwrap_or_default();
        // Each drive variable joins the account's variables, or none under
        // no pool, set to the place's drive, before the start's record,
        // the terminal, a carry and the claim read them, so every agent
        // profile passes them as they stand; an account that gives one of
        // the same name refuses the stage until a retry
        // (an-agents-settings-give-it-its-places-drive).
        let account = match &chosen {
            Choice::Chose { account, .. } => Some(account.name.as_str()),
            _ => None,
        };
        let resolution = resolution.and_then(|(resolution, terminal, opens_in)| {
            with_drive(&mut env, &resolution.resolved, account, place, stage_name)?;
            Ok((resolution, terminal, opens_in))
        });
        // The terminal the start records is asked whether it starts the
        // agent's program's kind under the chosen account's environment,
        // since an account's environment may move the program's home; a
        // refusal leaves the stage refused until a retry
        // (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
        let resolution = resolution.and_then(|(resolution, terminal, opens_in)| {
            kind_started(terminal.0.as_ref(), &resolution, stage_name, &env)?;
            Ok((resolution, terminal, opens_in))
        });
        // The program of the start whose conversation the start would
        // carry: its profile alone reads that conversation, so a start on
        // an account of another program carries it not, asking no profile.
        let earlier = after.as_ref().and_then(|after| {
            read.state
                .index_of(&after.start)
                .and_then(|at| read.state.stages[at].start.as_ref())
                .filter(|start| start.identity == after.start)
                .map(|start| start.program.clone())
        });
        let elsewhere = match (&chosen, &earlier, &program) {
            (Choice::Chose { account, .. }, Some(earlier), Some(program))
                if program_name(earlier) != program_name(program) =>
            {
                Some(another_program(&account.name, program, earlier))
            }
            _ => None,
        };
        // A lost conversation's start under no pool asks the profile of
        // the login environment's, an empty one; a spent agent always ran
        // under an account.
        let carry = match (&after, &chosen, &resolution) {
            (Some(after), Choice::Chose { .. }, Ok(_)) if after.carry && elsewhere.is_some() => {
                elsewhere.clone().map(|why| Carry::No { why })
            }
            (Some(after), Choice::Chose { .. }, Ok((resolution, _, _))) if after.carry => Some(
                resolution
                    .agent
                    .carry(&self.store.folder(id), &after.start, &env),
            ),
            (Some(after), Choice::NoPool, Ok((resolution, _, _)))
                if after.carry && (lost || hibernated) =>
            {
                Some(
                    resolution
                        .agent
                        .carry(&self.store.folder(id), &after.start, &BTreeMap::new()),
                )
            }
            _ => None,
        };
        let conversation = after
            .as_ref()
            .map(|after| conversation(after, carry.as_ref()));
        let resume = match carry {
            Some(Carry::Yes { session }) => Some(session),
            _ => None,
        };
        // A start that carries a conversation, and a lost conversation's
        // fresh start, opens only while no process runs that conversation:
        // live is asked of every home the host declares for the program,
        // and the stage waits while one runs it or live cannot read whether
        // one does. flume adopts, ends and sends nothing to such a process.
        let ask = matches!(
            (&after, &chosen, &resolution),
            (Some(_), Choice::Chose { .. } | Choice::NoPool, Ok(_))
        ) && (resume.is_some() || lost || hibernated);
        let session = match &after {
            Some(after) => self.session_holds(
                id,
                after,
                lost_start.as_ref(),
                earlier
                    .as_deref()
                    .or(program.as_deref())
                    .unwrap_or_default(),
                queue,
                ask,
            ),
            // A conversation's retry beside an agent left in its
            // never-begun start's pane waits while that agent stands.
            None => self.left_holds(id, &read.state.stages[index]),
        }
        .or(copies);
        let fresh = if lost {
            Some(then_words(StartReason::Lost.words(), words.as_deref()))
        } else if hibernated {
            Some(then_words(
                StartReason::Hibernated.words(),
                words.as_deref(),
            ))
        } else {
            words.clone()
        };
        // The hibernated start a carried resume resumes: its identity's
        // next resume, and what it was given and took over.
        let resumes = lost_start
            .as_ref()
            .filter(|_| hibernated && resume.is_some())
            .cloned();
        let resumed_by = after
            .as_ref()
            .and_then(|after| after.resumed_by)
            .unwrap_or(ResumedBy::Caller);
        let made_from = self.store.made(id).len();
        // Boom's last log entry, read beside the lines of `made.jsonl`
        // before the claim's write, for a stage that proposes; a resume
        // takes over its start's
        // (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
        let boom = resumes
            .is_none()
            .then(|| self.boom_entry(&read.state, index))
            .flatten();
        let label = self.label_of(place);
        // The roles a stop-short may name, read once for the start before
        // its claim, so a claim written again reads no file again.
        let listed = self.may_name(&read.state);
        let kinds = self.kinds_named(&read.state);
        // Every start's prompt carries what waits at the address of the
        // place's agent, claimed under the start's own identity before the
        // start is written, and let go of when the start is not made with
        // it: a fresh session everything unconfirmed, and one that goes on
        // with a conversation what that has not read
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        let batched = match (Self::address_of(&read.state), &resolution) {
            (Some(address), Ok(_)) => {
                let identity = match &resumes {
                    Some(from) => Identity {
                        resume: from.identity.resume + 1,
                        ..from.identity.clone()
                    },
                    None => self.next_identity(&read.state, index),
                };
                let carries = match resume {
                    Some(_) => Carries::Unread,
                    None => Carries::Unconfirmed,
                };
                self.claim_for_start(&address, &identity, carries)
            }
            _ => None,
        };
        let claimed = self.update_or_why(id, |held| {
            if let Admit::Waiting(_) = admit {
                if held.phase != Phase::Live
                    || held.stages[index].state != StageState::WaitingForRoom
                {
                    return Step::Keep(Err(Start::NoPlace));
                }
            }
            match (&session, admit) {
                (Some(session), Admit::Waiting(_)) => {
                    let room = held.stages[index]
                        .room
                        .get_or_insert_with(RoomWait::default);
                    session.hold(room);
                    return Step::Write(Err(Start::WaitingForRoom));
                }
                (Some(session), Admit::Queue(queue)) => {
                    let stage = &mut held.stages[index];
                    stage.state = StageState::WaitingForRoom;
                    let left = stage.room.as_ref().and_then(|room| room.left.clone());
                    let mut room = RoomWait {
                        order: queue.next_order(),
                        words: words.clone(),
                        carry: after.clone(),
                        left,
                        ..RoomWait::default()
                    };
                    session.hold(&mut room);
                    stage.room = Some(room);
                    held.current = Some(index);
                    return Step::Write(Err(Start::WaitingForRoom));
                }
                (None, _) => {
                    // Read no longer running: the wait holds no process.
                    if let Some(room) = held.stages[index].room.as_mut() {
                        LiveRead::default().hold(room);
                    }
                }
            }
            // A simple kind's place has one run at a time, a run that waits
            // for room among them; a statechart kind's runs one per session,
            // never two of the same. A start beside it is refused, naming
            // the run that holds the place, and a wait for room that is not
            // that run ends, so no wait outlives the start it would make
            // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
            // A statechart session beside an unanswered start of its stage
            // waits for its exit instead, as beside an over entry's agent.
            let chart = held.place.kind.is_statechart();
            let holder = holding(held, index);
            let beside = chart && holder.as_ref().is_some_and(|(holder, _)| *holder != index);
            if let Some((holder, words)) = holder.filter(|_| !beside) {
                if holder != index {
                    end_wait(&mut held.stages[index]);
                }
                return Step::Write(Err(Start::Holds(words)));
            }
            // A statechart session waits while the agent of a session whose
            // entry is over stands, read not quiet when it was to be ended
            // above. Its count has not begun, so nothing that agent commits
            // counts as this session's
            // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
            // a-deliverable-counts-only-when-made-since-its-stage-started).
            if beside
                || chart
                    && held
                        .live_starts()
                        .any(|(at, _)| !crate::chart::works(held, at))
            {
                if let Admit::Queue(queue) = admit {
                    let stage = &mut held.stages[index];
                    stage.state = StageState::WaitingForRoom;
                    stage.room = Some(RoomWait {
                        order: queue.next_order(),
                        words: words.clone(),
                        carry: after.clone(),
                        ..RoomWait::default()
                    });
                    held.current = Some(index);
                }
                return Step::Write(Err(Start::WaitingForRoom));
            }
            let (resolution, (terminal, named), opens_in) = match &resolution {
                Ok((resolution, terminal, opens_in)) => (resolution, terminal, opens_in),
                Err(reason) => {
                    let stage = &mut held.stages[index];
                    stage.state = StageState::Refused;
                    stage.refused_part = None;
                    stage.refused_setting = Some(reason.clone());
                    stage.room = None;
                    held.current = Some(index);
                    return Step::Write(Err(Start::Unresolved(reason.clone())));
                }
            };
            let head = self
                .history
                .head(&held.place.repository, &held.place.branch)
                .unwrap_or_else(|| held.place.base_revision.clone());
            let group = self.group_at(held, index, &head);
            let identity = match &resumes {
                Some(from) => Identity {
                    resume: from.identity.resume + 1,
                    ..from.identity.clone()
                },
                None => self.next_identity(held, index),
            };
            let agent = resolution.agent.as_ref();
            // A start that carries its conversation is sent flume's words,
            // a lost conversation's retry's words after them, and the way
            // to stop short, nothing of the stage's prompt filled; a lost
            // conversation's fresh start is given flume's words before the
            // retry's as its words. A fresh start's prompt has the words
            // its stage was sent back with before all of them, and its
            // record has them not. A lost carried start keeps the retry's
            // words, so a fresh start after it that did not begin is given
            // them again.
            let stream = &held.place.stream.name;
            let way = |first: String| {
                let way = format!("{first}\n\n{}", way_to_stop_short(agent, &identity));
                match after_roles(&listed, &kinds, stream, agent) {
                    Some(after) => format!("{way}\n\n{after}"),
                    None => way,
                }
            };
            let batch = batched
                .as_ref()
                .filter(|batched| batched.identity == identity)
                .map(|batched| batched.words.as_str());
            let then_batch = |first: String| match batch {
                Some(batch) => format!("{first}\n\n{batch}"),
                None => first,
            };
            let (text, started_with) = match &resume {
                Some(_) if lost => {
                    let resumed = then_words(StartReason::Resumed.words(), words.as_deref());
                    (way(then_batch(resumed)), words.clone())
                }
                // A resume of a hibernated start is sent the resume's words,
                // then what is unread at its agent's address, or flume's
                // for a bare resume where neither is, and the way to stop
                // short, and keeps the words its start was given.
                Some(_) if hibernated => {
                    let resumed = match (&words, batch) {
                        (Some(words), _) => then_batch(words.clone()),
                        (None, Some(batch)) => batch.to_string(),
                        (None, None) => StartReason::Woken.words(),
                    };
                    let given = resumes.as_ref().and_then(|from| from.words.clone());
                    (way(resumed), given)
                }
                Some(_) => {
                    let words = StartReason::Carried.words();
                    (way(then_batch(words.clone())), Some(words))
                }
                None => match self.fill(
                    held,
                    index,
                    &identity,
                    fresh_words(&held.stages[index], fresh.as_deref()).as_deref(),
                    Some(agent),
                    group.as_ref().map(Option::as_ref),
                    &listed,
                    &kinds,
                    batch,
                ) {
                    Err(part) => {
                        let stage = &mut held.stages[index];
                        stage.state = StageState::Refused;
                        stage.refused_part = Some(part.name().into());
                        stage.refused_setting = None;
                        stage.room = None;
                        return Step::Write(Err(Start::Refused(part)));
                    }
                    Ok(text) => (text, fresh.clone()),
                },
            };
            if let (Admit::Waiting(_), Choice::Wait) = (admit, &chosen) {
                return Step::Write(Err(Start::WaitingForRoom));
            }
            if let Admit::Queue(queue) = admit {
                if matches!(chosen, Choice::Wait)
                    || queue.must_wait(
                        id,
                        crate::drive::drive_of(&held.place),
                        &held.place.stream.name,
                        label.as_ref().map(|label| label.name.as_str()),
                        Some(&programs.able),
                        held.priority,
                    )
                {
                    let stage = &mut held.stages[index];
                    stage.state = StageState::WaitingForRoom;
                    stage.room = Some(RoomWait {
                        order: queue.next_order(),
                        words: words.clone(),
                        carry: after.clone(),
                        ..RoomWait::default()
                    });
                    if resumes.is_none() {
                        entered(
                            stage,
                            identity.start,
                            now,
                            (&head, made_from, boom.as_ref()),
                        );
                    }
                    held.current = Some(index);
                    return Step::Write(Err(Start::WaitingForRoom));
                }
            }
            // A fresh run is committed to flume's store before the claim
            // writes its start, and a resume goes on with its start's run,
            // committing nothing. Where the store refuses, no start is
            // written and nothing opens: the stage waits to start, its words
            // and its carry kept and current at it, as a wait for room keeps
            // them, so the next settle starts it, whichever act started it
            // (an-act-is-done-only-after-its-event-is-committed).
            if resumes.is_none() {
                if let Err(why) = self.commit_run(held, index, identity.start, now) {
                    if let Admit::Queue(queue) = admit {
                        let stage = &mut held.stages[index];
                        stage.state = StageState::WaitingForRoom;
                        stage.room = Some(RoomWait {
                            order: queue.next_order(),
                            words: words.clone(),
                            carry: after.clone(),
                            ..RoomWait::default()
                        });
                        entered(
                            stage,
                            identity.start,
                            now,
                            (&head, made_from, boom.as_ref()),
                        );
                        held.current = Some(index);
                    }
                    return Step::Write(Err(Start::Unrecorded(format!(
                        "{why}; the stage waits to start again at the next settle"
                    ))));
                }
            }
            let account = match &chosen {
                Choice::Chose { held, .. } => Some(held.clone()),
                _ => None,
            };
            let carried = conversation
                .as_ref()
                .map(|conversation| conversation.carried);
            if let Some(moved) =
                self.stage_moved(held, index, account.as_ref(), carried, queue, now)
            {
                held.moves.push(moved);
            }
            let mut from = resolution.resolved.from.clone();
            if let Choice::Chose { account, .. } = &chosen {
                for (name, value) in &account.env {
                    from.insert(
                        format!("env.{name}"),
                        Given {
                            layer: Layer::Account,
                            value: value.clone(),
                            file: None,
                        },
                    );
                }
            }
            let secret = self.host.secret();
            let hold = self.host.hold(&secret);
            let program = resolution
                .resolved
                .settings
                .program
                .clone()
                .unwrap_or_default();
            let withheld = self
                .agent(&program)
                .map(|agent| agent.withheld())
                .unwrap_or_default();
            let start_record = StartRecord {
                mode: resolution.mode.clone(),
                session: resume.clone(),
                ..start_record(
                    &program,
                    account.as_ref(),
                    &env,
                    &withheld,
                    &identity,
                    &held.place.location,
                    &secret,
                )
            };
            // A resume takes over its start's number, its head and lines,
            // its group, its answers and the ask of the newest it took, and
            // appends itself to its resumes; every other start begins with
            // no ask (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
            let (n, start_head, made_from, answered, group, resumed) = match &resumes {
                Some(from) => {
                    let mut resumed = from.resumes.clone();
                    // A bare resume's words are flume's own, and none are
                    // kept of it, so no fresh start after it repeats them.
                    resumed.push(ResumeHeld {
                        at: now,
                        by: resumed_by,
                        identity: identity.clone(),
                        words: words.clone().filter(|_| resumed_by != ResumedBy::Caller),
                        conversation: conversation.clone().unwrap_or(Conversation {
                            from: from.n,
                            cause: CarryCause::Hibernated,
                            carried: true,
                            why: None,
                        }),
                    });
                    (
                        from.n,
                        from.start_head.clone(),
                        from.made_from,
                        from.answered,
                        from.group.clone(),
                        resumed,
                    )
                }
                None => (
                    identity.start,
                    head.clone(),
                    made_from,
                    0,
                    group.clone().flatten(),
                    vec![],
                ),
            };
            let stage = &mut held.stages[index];
            // A resume goes on with its start, so its deliverable counts
            // from where that start's counted
            // (a-deliverable-counts-only-when-made-since-its-stage-started).
            let counts = match &resumes {
                Some(from) => Some(from.counted()),
                None => carried_count(
                    stage,
                    group.as_ref(),
                    Counted {
                        start: identity.start,
                        at: now,
                        head: head.clone(),
                        made_from,
                        boom: boom.clone(),
                    },
                ),
            };
            stage.state = StageState::Starting;
            stage.starts = stage.starts.max(n);
            stage.refused_part = None;
            stage.refused_setting = None;
            stage.room = None;
            stage.end = None;
            stage.start = Some(StartHeld {
                command: false,
                n,
                started_at: now,
                start_head,
                made_from,
                words: started_with,
                identity: identity.clone(),
                secret: secret.clone(),
                program,
                settings: resolution.resolved.settings.clone(),
                // Names only: the values reach the agent's command and
                // nothing keeps them.
                from: flume_seams::unvalued_from(&from),
                account: account.clone(),
                start_record: start_record.clone(),
                record: None,
                prompt: Prompt {
                    text: text.clone(),
                    ..Prompt::default()
                },
                begun_at: None,
                first_quiet: None,
                last_head: head,
                last_head_move: now,
                past_limit: false,
                printed: None,
                group,
                may_name: listed.iter().map(|role| role.address.clone()).collect(),
                opening: Some(self.host.command()),
                dialog: None,
                conversation: conversation.clone(),
                session: opens_in.clone(),
                label: label.clone(),
                terminal: Some(named.clone()),
                stream: Some(held.place.stream.name.clone()),
                own: resolution.resolved.own.as_ref().map(|own| OwnHeld {
                    files: own.files.clone(),
                    passed: None,
                }),
                answered,
                hibernated: None,
                resumes: resumed,
                handing: None,
                counts,
                boom: match &resumes {
                    Some(from) => from.boom.clone(),
                    None => boom.clone(),
                },
                asked: resumes.as_ref().and_then(|from| from.asked.clone()),
                span: None,
                asking_since: None,
                waiting_read: None,
                unread_since: None,
                own_work_since: None,
                named: false,
                unanswered: None,
                observed: None,
                outlives_since: None,
                ended_quiet_at: None,
            });
            if !held
                .terminals
                .iter()
                .any(|opened| opened.profile == named.profile)
            {
                held.terminals.push(named.clone());
            }
            held.start_holds.push(hold_held(&identity, &secret, &hold));
            held.current = Some(index);
            Step::Write(Ok(Claim::Agent(Box::new(AgentClaim {
                identity,
                secret,
                hold: hold.words,
                text,
                place: held.place.place_ref(),
                settings: resolution.command_settings(),
                env: env.clone(),
                record: start_record,
                agent: resolution.agent.clone(),
                session: held.role.clone(),
                terminal: terminal.clone(),
                opens_in: opens_in.clone(),
                account,
                mode: resolution.mode.clone(),
                resume: resume.clone(),
                own: resolution.own_keys(),
            }))))
        });
        let claimed = match claimed {
            Ok(claimed) => claimed.unwrap_or(Err(Start::NoPlace)),
            // The store refused the events of the claim's write, a wait for
            // room's among them, so nothing of it is written.
            Err(why) => {
                self.leave_due(id, index);
                Err(Start::Unrecorded(format!(
                    "{why}; the stage starts again at the next settle"
                )))
            }
        };
        if let Err(Start::Unrecorded(why)) = &claimed {
            self.log(&format!(
                "the start of {id}'s stage {stage_name} was not made: {why}"
            ));
        }
        if let Some(batched) = &batched {
            if !matches!(&claimed, Ok(Claim::Agent(claim)) if claim.identity == batched.identity) {
                self.release_start(&batched.identity);
            }
        }
        claimed
    }

    /// Makes the write `decide`, which leaves the stage at `index` waiting
    /// for room with what its start is to carry. Where flume's store
    /// refuses the begin of that wait, the stage is written not reached
    /// instead, with the same `room`: no wait of it begins in the store,
    /// and its start, this act's or a later settle's, still carries what
    /// the wait held and still waits beside an agent left in its pane
    /// (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it,
    /// flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn wait_or_due(
        &self,
        id: &PlaceId,
        index: usize,
        mut decide: impl FnMut(&mut HeldState) -> Step<()>,
    ) {
        if self.update_or_why(id, &mut decide).is_ok() {
            return;
        }
        self.update(id, |held| {
            let step = decide(held);
            let stage = &mut held.stages[index];
            if stage.state == StageState::WaitingForRoom {
                stage.state = StageState::NotReached;
            }
            step
        });
    }

    /// Leaves the stage at `index`, whose start and whose wait for room
    /// flume's store both refused, not reached and current, with no wait
    /// written, so the next settle starts it, whichever act started it
    /// (an-act-is-done-only-after-its-event-is-committed,
    /// a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
    /// What the stage's `room` holds, it keeps ([`Engine::wait_or_due`]).
    /// A stage that waits already is left waiting, and a launch's first
    /// stage as the launch left it, which a settle starts too
    /// (a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start).
    fn leave_due(&self, id: &PlaceId, index: usize) {
        self.update(id, |held| {
            let state = held.stages[index].state;
            let first = held.current.is_none() && state == StageState::NotReached;
            if held.phase != Phase::Live
                || state == StageState::WaitingForRoom
                || first
                || holding(held, index).is_some()
            {
                return Step::Keep(());
            }
            held.stages[index].state = StageState::NotReached;
            held.current = Some(index);
            Step::Write(())
        });
    }

    /// Starts the stage at `index` and answers whether its state changed: a
    /// start that flume's store refused whole, or one whose place is past
    /// its lease's expiry, leaves the stage as it stood for the next settle.
    pub(crate) fn start_due(&self, id: &PlaceId, index: usize, words: Option<String>) -> bool {
        let state = || {
            let read = self.store.read(id)?;
            read.state.stages.get(index).map(|stage| stage.state)
        };
        let before = state();
        self.start_stage(id, index, words);
        state() != before
    }

    /// Claims a command stage's run
    /// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
    /// It resolves no settings, chooses no account and asks no room, since
    /// a run is no agent and counts against no bound. It fills no prompt.
    /// It reads the place's id in flume's store from its trace, which the
    /// run's `StageStarted` names as its place. It takes the next identity
    /// and a fresh secret, and a start's record that names the command's
    /// program, no account, and the digests of `FLUME_AGENT`,
    /// `FLUME_PLACE`, `FLUME_PLACE_ID` and `FLUME_STAGE`, and of
    /// `FLUME_CONFLICT_REVISION` where the place's newest submission stands
    /// in conflict as the claim is written, a retry's claim as any other
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    /// It commits its `StageStarted` before the start is written, and marks
    /// the start a command's. A stream whose multiplexer names a terminal
    /// profile the resolver does not carry refuses it, as it refuses an
    /// agent's start.
    fn claim_run(
        &self,
        id: &PlaceId,
        index: usize,
        queue: &crate::room::Queue,
    ) -> Result<Claim, Start> {
        let Some(read) = self.store.read(id) else {
            return Err(Start::NoPlace);
        };
        let place = &read.state.place;
        let stage_name = read.state.declared(index).name.clone();
        let terminal = self
            .stream_terminal(&place.stream.name)
            .and_then(|terminal| {
                let opens_in = queue.session_of(
                    &place.stream.name,
                    &place.kind.name,
                    &stage_name,
                    &Settings::default(),
                )?;
                Ok((terminal, opens_in))
            });
        let now = self.host.now();
        let made_from = self.store.made(id).len();
        let claimed = self.update(id, |held| {
            if held.phase != Phase::Live {
                return Step::Keep(Err(Start::NoPlace));
            }
            if let Some((_, words)) = holding(held, index) {
                return Step::Keep(Err(Start::Holds(words)));
            }
            let Some(words) = held.stages[index]
                .session
                .as_ref()
                .map(|session| session.command.clone())
                .filter(|words| !words.is_empty())
            else {
                return Step::Keep(Err(Start::NoPlace));
            };
            let ((terminal, named), opens_in) = match &terminal {
                Ok(terminal) => terminal.clone(),
                Err(reason) => {
                    let stage = &mut held.stages[index];
                    stage.state = StageState::Refused;
                    stage.refused_part = None;
                    stage.refused_setting = Some(reason.clone());
                    stage.room = None;
                    held.current = Some(index);
                    return Step::Write(Err(Start::Unresolved(reason.clone())));
                }
            };
            let head = self
                .history
                .head(&held.place.repository, &held.place.branch)
                .unwrap_or_else(|| held.place.base_revision.clone());
            let Some(place_id) = crate::drive::store_id(held.trace.as_ref()) else {
                return Step::Keep(Err(Start::Unrecorded(format!(
                    "the place {} names no trace; the run starts again at the next settle",
                    held.place.id
                ))));
            };
            let identity = self.next_identity(held, index);
            if let Err(why) = self.commit_run(held, index, identity.start, now) {
                return Step::Keep(Err(Start::Unrecorded(format!(
                    "{why}; the run starts again at the next settle"
                ))));
            }
            let secret = self.host.secret();
            let hold = self.host.hold(&secret);
            let program = words[0].clone();
            let conflict = held.submission.conflict_revision().cloned();
            let start_record = start_record(
                &program,
                None,
                &run_variables(&place_id, conflict.as_ref()),
                &[],
                &identity,
                &held.place.location,
                &secret,
            );
            let stage = &mut held.stages[index];
            let counts = carried_count(
                stage,
                None,
                Counted {
                    start: identity.start,
                    at: now,
                    head: head.clone(),
                    made_from,
                    boom: None,
                },
            );
            stage.state = StageState::Starting;
            stage.starts = stage.starts.max(identity.start);
            stage.refused_part = None;
            stage.refused_setting = None;
            stage.room = None;
            stage.end = None;
            stage.start = Some(StartHeld {
                command: true,
                n: identity.start,
                started_at: now,
                start_head: head.clone(),
                made_from,
                words: None,
                identity: identity.clone(),
                secret: secret.clone(),
                program,
                settings: Settings::default(),
                from: BTreeMap::new(),
                account: None,
                start_record,
                record: None,
                prompt: Prompt::default(),
                begun_at: None,
                first_quiet: None,
                last_head: head,
                last_head_move: now,
                past_limit: false,
                printed: None,
                group: None,
                may_name: vec![],
                opening: Some(self.host.command()),
                dialog: None,
                conversation: None,
                session: opens_in.clone(),
                label: None,
                terminal: Some(named.clone()),
                stream: Some(held.place.stream.name.clone()),
                own: None,
                answered: 0,
                hibernated: None,
                resumes: vec![],
                handing: None,
                counts,
                boom: None,
                asked: None,
                span: None,
                asking_since: None,
                waiting_read: None,
                unread_since: None,
                own_work_since: None,
                named: false,
                unanswered: None,
                observed: None,
                outlives_since: None,
                ended_quiet_at: None,
            });
            if !held
                .terminals
                .iter()
                .any(|opened| opened.profile == named.profile)
            {
                held.terminals.push(named.clone());
            }
            held.start_holds.push(hold_held(&identity, &secret, &hold));
            held.current = Some(index);
            Step::Write(Ok(Claim::Run(Box::new(RunClaim {
                identity,
                secret,
                hold: hold.words,
                place: held.place.place_ref(),
                place_id,
                conflict,
                words,
                terminal: terminal.clone(),
                opens_in: opens_in.clone(),
            }))))
        });
        let claimed = claimed.unwrap_or(Err(Start::NoPlace));
        if let Err(Start::Unrecorded(why)) = &claimed {
            self.log(&format!(
                "the run of {id}'s command stage {stage_name} was not made: {why}"
            ));
        }
        claimed
    }

    /// Commits `StageStarted` of the stage's run `run` under a new run id,
    /// taken at `at`, under the lease that the store's launch of the place
    /// names; or the store's words, naming the place. A run the
    /// store holds is a repeat, which it takes nothing of
    /// (every-act-of-flume-is-safe-to-repeat).
    fn commit_run(
        &self,
        held: &HeldState,
        index: usize,
        run: u32,
        at: Seconds,
    ) -> Result<(), String> {
        let stage = &held.stages[index].name;
        let started = crate::drive::started_of(held, stage, run, &self.new_run_id(), at)
            .ok_or_else(|| format!("the place {} names no trace", held.place.id))?;
        let drive = self.drive_of(&held.place);
        let events = self.leased(held, vec![started]);
        crate::machine::writer::write(&*drive, &events)
            .map(|_| ())
            .map_err(|why| {
                format!(
                    "flume's store {} refused run {run} of the place {}'s stage {stage}: {why}",
                    drive.id(),
                    held.place.id
                )
            })
    }

    /// Opens the agent of a claimed start, out of the room lock. A standing
    /// role's checkouts are first moved to their bases' tips. An open that
    /// the terminal refuses ends the start, which frees its room. Once the
    /// open answers, the start is no longer opening. An agent that came up
    /// is sent its prompt at once when it said it started and waits, and
    /// the settles that follow read its receipt
    /// (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    /// So the command that opened it, a launch, a retry or a settle, moves
    /// it on with no wait on the agent. A start held at its program's
    /// question stays starting, the question's words kept with it, and
    /// waits on a person.
    pub(crate) fn open(&self, id: &PlaceId, claim: Claim) -> Start {
        let claim = match claim {
            Claim::Run(run) => return self.open_run(id, *run),
            Claim::Agent(claim) => *claim,
        };
        let AgentClaim {
            identity,
            secret,
            hold,
            text,
            place,
            settings,
            env,
            record,
            agent,
            session,
            terminal,
            opens_in,
            account: _,
            mode,
            resume,
            own,
        } = claim;
        self.move_checkouts(id);
        let folder = self.store.folder(id);
        let mut command = agent.command(
            &folder,
            &settings,
            mode.as_deref(),
            &own,
            resume.as_deref(),
            &env,
            &place,
            &identity,
            &secret,
            &text,
        );
        // An agent whose profile builds started compares itself with its
        // start's record, which stands in a file before the agent opens, so
        // its word waits on no answer of flume host
        // (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
        // Any other has its program run through flume's launcher, which
        // checks the start, writes its word with the process it becomes, and
        // becomes the program
        // (flume-runs-every-program-its-terminal-can-start-under-a-profile).
        if agent.parts().builds(Part::Started) {
            let path = record_path(&folder, &identity);
            let text = serde_json::to_string(&record).expect("a start's record is JSON");
            command.env.insert(RECORD_VARIABLE.into(), path.clone());
            command.files.insert(path, text);
        } else {
            command.launcher = vec![
                self.host.launcher(),
                "ack".into(),
                "launched".into(),
                "--".into(),
            ];
        }
        command.hold = hold;
        self.give_telemetry(id, &identity, &mut command.env);
        if let Err(failure) = self.write_files(id, &folder, &command) {
            self.with_start(id, &identity, |start, _| start.opening = None);
            self.not_opened(
                id,
                &identity,
                format!("{identity} was not opened: {failure}"),
            );
            return Start::NotOpened(failure);
        }
        let passed = passed(&command);
        let at = match (&settings.beside, opens_in) {
            (Some(pane), _) => OpenIn::Beside { pane: pane.clone() },
            (
                None,
                Some(SessionHeld {
                    name: Some(name), ..
                }),
            ) => OpenIn::Session { name },
            (None, _) => OpenIn::Own,
        };
        let opened = terminal.open(
            &place,
            &folder,
            &command,
            &identity,
            &at,
            session.as_deref(),
        );
        if let Opened::Unanswered { why } = opened {
            let words = format!("the terminal did not answer the open of {identity}: {why}");
            self.unanswered(id, &identity, StageState::NeverBegun, &words, passed);
            return Start::Unanswered(words);
        }
        self.with_start(id, &identity, |start, _| {
            start.opening = None;
            // The terminal names the agent where it opened it or holds it
            // at its program's question; from now on its watch says
            // whether it lives (one-observation-says-whether-a-starts-agent-lives).
            start.named = matches!(opened, Opened::Opened { .. } | Opened::Held { .. });
            if let Some(own) = start.own.as_mut() {
                own.passed.clone_from(&passed);
            }
            if let Opened::Opened { carried, printed } = &opened {
                start.prompt.carried = *carried;
                start.printed.clone_from(printed);
            }
        });
        match opened {
            Opened::Opened { .. } => {
                self.send_prompt(id);
                Start::Opened(identity)
            }
            Opened::Held { screen } => {
                let since = self.host.now();
                self.with_start(id, &identity, |start, _| {
                    start.dialog = Some(Dialog {
                        words: screen.clone(),
                        since,
                    });
                });
                Start::Held(identity)
            }
            Opened::NotComeUp { screen } => {
                self.never_begun_with(id, &identity, screen);
                Start::NeverBegun(identity)
            }
            Opened::Refused { reason } => {
                let failure = format!("the terminal did not open {identity}: {reason}");
                self.not_opened(id, &identity, failure);
                Start::NotOpened(reason)
            }
            Opened::Unanswered { why } => Start::Unanswered(why),
        }
    }

    /// Runs a claimed command's run. It writes the run's script as the
    /// command's one file in the place's own folder, readable by the
    /// host's user alone. It asks the stream's terminal to run `/bin/sh`
    /// with the script's path, under `FLUME_AGENT`, `FLUME_SECRET`,
    /// `FLUME_PLACE`, `FLUME_PLACE_ID`, the place's id in flume's store,
    /// and `FLUME_STAGE`, and under `FLUME_CONFLICT_REVISION`, the base's
    /// revision that the merge queue tested against, only where the claim
    /// read one, with no prompt and no kind, and builds nothing through the
    /// agent seam. A terminal that refuses the run, or a run that never
    /// comes up, fails it with the terminal's words, since the command
    /// stopped with no exit recorded.
    fn open_run(&self, id: &PlaceId, run: RunClaim) -> Start {
        let RunClaim {
            identity,
            secret,
            hold,
            place,
            place_id,
            conflict,
            words,
            terminal,
            opens_in,
        } = run;
        let folder = self.store.folder(id);
        let ran = crate::command::run_folder(&folder, &identity);
        let script = format!("{ran}/{}", crate::command::SCRIPT);
        let text = crate::command::run_script(&self.host.launcher(), &ran, &words);
        let mut env = run_variables(&place_id, conflict.as_ref());
        env.extend([
            (
                crate::start_record::AGENT_VARIABLE.to_string(),
                identity.to_string(),
            ),
            ("FLUME_SECRET".to_string(), secret.0.clone()),
            (
                crate::start_record::PLACE_VARIABLE.to_string(),
                place.location.clone(),
            ),
            (
                crate::start_record::STAGE_VARIABLE.to_string(),
                identity.stage.clone(),
            ),
        ]);
        let command = AgentCommand {
            program: "/bin/sh".into(),
            args: vec![script.clone()],
            env,
            files: BTreeMap::from([(script, text)]),
            hold,
            ..AgentCommand::default()
        };
        if let Err(failure) = self.write_files(id, &folder, &command) {
            self.run_failed(
                id,
                &identity,
                &format!("{identity}'s script was not written: {failure}"),
            );
            return Start::NotOpened(failure);
        }
        let at = match opens_in {
            Some(SessionHeld {
                name: Some(name), ..
            }) => OpenIn::Session { name },
            _ => OpenIn::Own,
        };
        let opened = terminal.run(&place, &folder, &command, &identity, &at, None);
        if let Opened::Unanswered { why } = opened {
            let words = format!("the terminal did not answer the run of {identity}: {why}");
            self.unanswered(id, &identity, StageState::Failed, &words, None);
            return Start::Unanswered(words);
        }
        self.with_start(id, &identity, |start, _| {
            start.opening = None;
            start.named = matches!(opened, Opened::Opened { .. } | Opened::Held { .. });
            if let Opened::Opened { printed, .. } = &opened {
                start.printed.clone_from(printed);
            }
        });
        match opened {
            Opened::Opened { .. } | Opened::Held { .. } => Start::Opened(identity),
            Opened::NotComeUp { screen } => {
                self.run_failed(
                    id,
                    &identity,
                    &format!("the terminal read {identity}'s run never come up: {screen}"),
                );
                Start::NeverBegun(identity)
            }
            Opened::Refused { reason } => {
                self.run_failed(
                    id,
                    &identity,
                    &format!("the terminal did not run {identity}: {reason}"),
                );
                Start::NotOpened(reason)
            }
            Opened::Unanswered { why } => Start::Unanswered(why),
        }
    }

    /// The command's run under `identity` failed with `words`, as its start
    /// stopped with no exit recorded: its session reads failed, its end
    /// carrying the words and its output's path, and the words kept with
    /// the place.
    pub(crate) fn run_failed(&self, id: &PlaceId, identity: &Identity, words: &str) {
        let output = format!(
            "{}/{}",
            crate::command::run_folder(&self.store.folder(id), identity),
            crate::command::OUTPUT
        );
        self.update(id, |held| {
            if let Some(index) = held.index_of(identity) {
                let stage = &mut held.stages[index];
                stage.state = StageState::Failed;
                stage.end = Some(StageEnd {
                    words: Some(words.to_string()),
                    ran: Some(Ran {
                        exit: None,
                        output: output.clone(),
                    }),
                    ..StageEnd::default()
                });
                held.failures.push(words.to_string());
            }
            Step::Write(())
        });
    }

    /// The start under `identity`, whose open or run the terminal gave no
    /// answer in time, kept with the terminal's `words`, and its stage
    /// closed as `state` at once in the same write, so no settle takes up
    /// an agent that comes up late: an agent's stage never begun, a
    /// command's failed with its output's path. The words are the stage's
    /// end's and are kept with the place. The start is not over: its watch
    /// says whether anything of it runs, and it holds its room until then
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
    /// one-observation-says-whether-a-starts-agent-lives).
    fn unanswered(
        &self,
        id: &PlaceId,
        identity: &Identity,
        state: StageState,
        words: &str,
        passed: Option<String>,
    ) {
        let ran = (state == StageState::Failed).then(|| Ran {
            exit: None,
            output: format!(
                "{}/{}",
                crate::command::run_folder(&self.store.folder(id), identity),
                crate::command::OUTPUT
            ),
        });
        self.update(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return Step::Keep(());
            };
            let stage = &mut held.stages[index];
            let Some(start) = stage.start.as_mut() else {
                return Step::Keep(());
            };
            start.opening = None;
            start.unanswered = Some(words.to_string());
            if let Some(own) = start.own.as_mut() {
                own.passed.clone_from(&passed);
            }
            stage.state = state;
            stage.end = Some(StageEnd {
                words: Some(words.to_string()),
                ran: ran.clone(),
                ..StageEnd::default()
            });
            held.failures.push(words.to_string());
            Step::Write(())
        });
    }

    /// The start under `identity` ended never begun, its room freed, and
    /// `failure` kept with the place and written as the stage's end, so
    /// status and the end delivered give why it never opened.
    fn not_opened(&self, id: &PlaceId, identity: &Identity, failure: String) {
        self.update(id, |held| {
            if let Some(index) = held.index_of(identity) {
                let stage = &mut held.stages[index];
                stage.state = StageState::NeverBegun;
                stage.end = Some(StageEnd {
                    words: Some(failure.clone()),
                    ..StageEnd::default()
                });
                held.failures.push(failure.clone());
            }
            Step::Write(())
        });
    }

    /// Writes each file `command` lists into the place's own `folder`
    /// through the store, written beside and renamed over, readable by
    /// the host's user alone; or, writing nothing, why not: a file
    /// outside the folder, named, or the store's words.
    fn write_files(
        &self,
        id: &PlaceId,
        folder: &str,
        command: &AgentCommand,
    ) -> Result<(), String> {
        if let Some(outside) = command.files.keys().find(|path| !under(folder, path)) {
            return Err(format!(
                "its command lists the file {outside}, which lies outside the place's folder {folder}"
            ));
        }
        for (path, text) in &command.files {
            self.store.write_file(id, path, text)?;
        }
        Ok(())
    }

    /// Changes the start under `identity`, if it is still the stage's,
    /// and writes `end` as its stage's end in the same write, so the end
    /// is recorded whole with what was read of it.
    pub(crate) fn end_start(
        &self,
        id: &PlaceId,
        identity: &Identity,
        mut change: impl FnMut(&mut StartHeld, &mut StageState),
        end: Option<StageEnd>,
    ) {
        self.update(id, |held| {
            if let Some(index) = held.index_of(identity) {
                let stage = &mut held.stages[index];
                if let Some(start) = stage.start.as_mut() {
                    change(start, &mut stage.state);
                }
                if let Some(end) = &end {
                    stage.end = Some(end.clone());
                }
            }
            Step::Write(())
        });
        // What the start's watch heard of the close is written with it.
        self.record_of(id, Some(identity));
    }

    /// Changes the start under `identity`, if it is still the stage's. A
    /// start read begun has read what its stage's retry gave it.
    pub(crate) fn with_start(
        &self,
        id: &PlaceId,
        identity: &Identity,
        mut change: impl FnMut(&mut StartHeld, &mut StageState),
    ) {
        self.update(id, |held| {
            if let Some(index) = held.index_of(identity) {
                let stage = &mut held.stages[index];
                if let Some(start) = stage.start.as_mut() {
                    change(start, &mut stage.state);
                }
                if stage.state == StageState::Begun {
                    stage.begun();
                }
            }
            Step::Write(())
        });
    }
}

/// The variables of a command's run that its start's record takes as
/// resolved: `FLUME_PLACE_ID`, its place's id in flume's store, and
/// `FLUME_CONFLICT_REVISION` only where `conflict` gives one, absent and
/// never empty otherwise.
fn run_variables(place_id: &str, conflict: Option<&Revision>) -> BTreeMap<String, String> {
    let mut given = BTreeMap::from([(
        crate::start_record::PLACE_ID_VARIABLE.to_string(),
        place_id.to_string(),
    )]);
    if let Some(revision) = conflict {
        given.insert(
            crate::start_record::CONFLICT_REVISION_VARIABLE.to_string(),
            revision.to_string(),
        );
    }
    given
}

/// Whether `path` is a file under `folder`, by its components, none of
/// them `..`.
fn under(folder: &str, path: &str) -> bool {
    let path = std::path::Path::new(path);
    path.starts_with(folder)
        && path != std::path::Path::new(folder)
        && !path
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
}

/// The place's record of a start's hold, recorded in the write that
/// records the start, before its terminal opens it, and not ended, with
/// why the host made no scope where it says why
/// (every-process-of-a-stages-agent-ends-with-the-agent,
/// a-memory-kill-ends-only-the-work-it-kills-in).
fn hold_held(identity: &Identity, secret: &Secret, hold: &StartHold) -> HoldHeld {
    HoldHeld {
        identity: identity.clone(),
        secret: secret.clone(),
        scope: hold.scope.clone(),
        unscoped: hold.unscoped.clone(),
        ended_at: None,
    }
}

/// How `command` passed its program's own settings: each of its
/// arguments naming a file it lists, with the argument before it; none
/// when it names none.
fn passed(command: &AgentCommand) -> Option<String> {
    let words: Vec<String> = command
        .args
        .iter()
        .enumerate()
        .filter(|(_, arg)| command.files.contains_key(*arg))
        .map(
            |(at, file)| match at.checked_sub(1).map(|before| &command.args[before]) {
                Some(flag) => format!("{flag} {file}"),
                None => file.clone(),
            },
        )
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}

/// Finding a start in held state by its identity.
pub(crate) trait Starts {
    fn index_of(&self, identity: &Identity) -> Option<usize>;
    fn live_start(&self) -> Option<(usize, &StartHeld)>;
    /// Every start of the place whose record holds no exit of its agent,
    /// read from held state alone, by its stage's index, in order: one at
    /// most for a simple kind's place, one per session for a statechart
    /// kind's (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    /// A start whose exit its watch heard stays among them until a settle
    /// writes that exit (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now);
    /// [`Engine::live_starts`] keeps those whose observation is not exited.
    fn live_starts(&self) -> impl Iterator<Item = (usize, &StartHeld)>;
}

impl Starts for HeldState {
    fn index_of(&self, identity: &Identity) -> Option<usize> {
        self.stages.iter().position(|stage| {
            stage
                .start
                .as_ref()
                .is_some_and(|start| &start.identity == identity)
        })
    }

    fn live_start(&self) -> Option<(usize, &StartHeld)> {
        self.live_starts().next()
    }

    fn live_starts(&self) -> impl Iterator<Item = (usize, &StartHeld)> {
        self.stages.iter().enumerate().filter_map(|(index, stage)| {
            stage
                .start
                .as_ref()
                .filter(|start| !start.exited())
                .map(|start| (index, start))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_fakes::*;

    /// An engine over fakes whose resolver binds the fake merge queue
    /// `queue`, with that merge queue and an agent to give the way to
    /// stop short.
    fn engine() -> (Engine, Arc<FakeMergeQueue>, FakeAgent) {
        let git = FakeGit::new();
        let host = Arc::new(FakeHost::default());
        let resolver = Arc::new(FakeResolver::new(Arc::new(FakeKinds::default())));
        resolver.bind_no_tool_place(Arc::new(FakePlace::new(git.clone())));
        let queue = Arc::new(FakeMergeQueue::new(git.clone()));
        resolver.bind_merge_queue("queue", queue.clone());
        let terminal = Arc::new(FakeTerminal::new(host.clone()));
        let agent = FakeAgent::new(terminal.clone());
        let engine = Engine::new(
            resolver,
            terminal,
            Arc::new(FakeStore::default()),
            Arc::new(FakeDriveStores::default()),
            Arc::new(FakeHistory::new(git)),
            host,
            crate::Defaults::default(),
        );
        (engine, queue, agent)
    }

    #[test]
    fn a_prompts_checks_are_its_merge_queues() {
        // `{{checks}}` fills with the bound merge queue's checks for the
        // place, formed and never run, and nothing fills it where the
        // binding names no merge queue
        // (an-agent-checks-its-places-changes-with-the-merge-queues-own-command,
        // a-prompt-is-filled-whole-and-never-sent-with-a-blank).
        let (engine, queue, agent) = engine();
        let mut held = crate::telemetry::tests::held();
        held.place.kind.stages[0].prompt = "run {{checks}} once\n\n{{needs}}".into();
        let identity = Identity {
            repository: "0a1b2c3d4e5f".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        };
        let fill = |held: &HeldState| {
            engine.fill(
                held,
                0,
                &identity,
                None,
                Some(&agent),
                None,
                &[],
                &BTreeMap::new(),
                None,
            )
        };
        held.place.binding = Binding {
            merge_queue: Some("queue".into()),
            ..Binding::default()
        };
        assert_eq!(held.place.base, "main");
        let text = fill(&held).expect("the prompt filled");
        assert!(text.starts_with("run queue-checks main once\n\n"), "{text}");
        assert_eq!(queue.log.calls(), Vec::<String>::new(), "the fake's log");
        held.place.binding = Binding::default();
        assert_eq!(fill(&held), Err(PromptPart::Checks), "no merge queue bound");
        assert_eq!(queue.log.calls(), Vec::<String>::new(), "the fake's log");
    }
}
