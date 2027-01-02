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
use crate::context::{asks_a_command, ContextUnread, ContextWanted, StartContext};
use crate::joined::LeftOpen;
use crate::machine::asks::runs::{
    open_refused, script_unwritten, AgentOpened, AgentOpening, Claimed, DialogHeld, NotOpened,
    OpenUnanswered, OpeningEnded, PromptOf, PromptRead, RunClaimed, RunFailed, RunOf, RunOpened,
    RunOpening, StageClaimed, StartEnded, StartEnds,
};
use crate::open_sessions::told;
use crate::parted::{given_words, Parted, KIND};
use crate::prompt::{
    after_roles, amendments_text, asks, before_last_needs, group_text, may_name, notes_path,
    render, session_part, unasked_words, way_to_stop_short,
};
use crate::proposed::{ProposedBy, StartClaims};
use crate::room::Admit;
use crate::settings::{cannot_run, kind_started, program_name, with_drive, Resolution, RunsOn};
use crate::start_record::{record_path, start_record, RECIPIENT_VARIABLE, RECORD_VARIABLE};
use crate::{repository_id, Engine};
use flume_seams::limits::List;
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// How many times a claim reads again what its start is given, where the
/// place moved on since. After that the claim gives up.
const CLAIMS: usize = 32;

/// What a start answers once flume host was asked to end.
const STOPPING: &str =
    "flume host was asked to end and opens nothing more: the stage starts once flume host runs again";

/// A start written as live, its agent or its command still to open.
pub(crate) enum Claim {
    Agent(Box<AgentClaim>),
    /// A command stage's run, which is no agent.
    Run(Box<RunClaim>),
}

/// Why a claim wrote no start as live.
pub(crate) enum Unclaimed {
    Not(Start),
    /// Nothing is written: the start wants its stage's context read
    /// first, by a caller that has left the lock of the host's room.
    Context(Box<ContextWanted>),
    /// Nothing is written: the start wants what the claim store gives it read
    /// first, by a caller that has left that lock too.
    Claims,
}

/// What a claim is given that its caller read before it, under no lock of the
/// host's room.
#[derive(Clone, Copy, Default)]
pub(crate) struct ReadFirst<'a> {
    pub context: Option<&'a Result<StartContext, ContextUnread>>,
    pub claims: Option<&'a StartClaims>,
}

impl From<Start> for Unclaimed {
    fn from(start: Start) -> Unclaimed {
        Unclaimed::Not(start)
    }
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
    /// What the run is to run under, which its launcher and its script's
    /// end read from its file.
    record: StartRecord,
    /// The words of its hold, which its terminal runs its program after.
    hold: Vec<String>,
    place: PlaceRef,
    /// The place's id in flume's store, the `store_id` status gives it
    /// (a-place-is-named-in-flumes-store-by-its-trace).
    place_id: String,
    /// The place's own address, which its run acts as.
    address: Option<String>,
    /// The base's revision that the merge queue tested against, where the
    /// place's newest submission stood in conflict at the claim
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    conflict: Option<Revision>,
    words: Vec<String>,
    terminal: Arc<dyn Terminal>,
    opens_in: Option<SessionHeld>,
}

/// The first prompt of a session of `agent`'s: `text`, headed by the
/// standing prompt where the agent's program has no way to take one.
pub(crate) fn headed(standing: Option<&Parted>, agent: &dyn Agent, text: Parted) -> Parted {
    match standing {
        Some(standing) if !agent.parts().builds(Part::Instructions) => {
            let mut headed = standing.clone();
            headed.text.push_str(crate::prompt::LAYERS_APART);
            headed.push(text);
            headed
        }
        _ => text,
    }
}

/// The source of what was said so far in a talk.
const SAID: &str = "said";

/// What a prompt says of the setup of its place, which holds the words of the
/// step that failed.
fn setup(readiness: &Readiness) -> Parted {
    Parted::of("setup", None, unready(readiness))
}

/// A start written as live, its agent still to open.
pub(crate) struct AgentClaim {
    identity: Identity,
    secret: Secret,
    /// The words of its hold, which its terminal runs its program after.
    hold: Vec<String>,
    text: String,
    /// The standing prompt, for a program that has a way to take it.
    standing: Option<String>,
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
    /// What its session holds, as its profile found it.
    holds: Held,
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
    /// for, or the stage goes on in the session of an agent that was cut
    /// off alone and that is not carried, which ended it short, with the
    /// words that say so: no start is written and nothing opened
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
    /// flume host was asked to end, so it opens nothing more, with the words
    /// that say so: nothing is written and nothing opened, and the stage
    /// starts at a settle of flume host's next run
    /// (a-lost-stage-waits-for-its-caller).
    Stopping(String),
    /// The stage's settings name a program no agent profile answers for,
    /// or a variable the host user's login environment lacks.
    Unresolved(String),
    NoPlace,
}

/// Why flume starts a stage afresh on its own, with words of its own in
/// its prompt. Such a start counts toward no bound of the kind's and waits
/// on no caller.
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

    /// What `words` hold after flume's own for this start; none where they
    /// hold nothing more, or are not this start's.
    pub(crate) fn rest(self, words: &str) -> Option<&str> {
        words.strip_prefix(&self.words())?.strip_prefix("\n\n")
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
/// Any other stage is left as it stands.
pub(crate) fn end_wait(stage: &mut StageHeld) {
    if stage.state == StageState::WaitingForRoom {
        stage.state = StageState::NotReached;
        stage.room = None;
    }
}

/// `first`, then `words` when there are any, joined by a blank line.
pub(crate) fn then_words(first: String, words: Option<&str>) -> String {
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
    /// A report's path: under the place's own folder for `{{state}}`, where
    /// a launch has every report lie, and inside the place for a path that
    /// does not begin with it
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
    /// held state, from 1. A run that flume's store took while its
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
    /// `words` stand where the template asks for them, and otherwise once,
    /// at its end, under a line that says what they are and before the way
    /// to stop short where that comes last, so no start drops the words it
    /// was given.
    /// The start's `batch`, what waits at the address of the place's agent,
    /// comes just before the way to stop short, wherever its template puts
    /// that way. The place's amendments come last of all, each whole and in
    /// order
    /// (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fill(
        &self,
        held: &HeldState,
        index: usize,
        identity: &Identity,
        words: Option<&Parted>,
        agent: Option<&dyn Agent>,
        group: Option<Option<&GroupHeld>>,
        listed: &[AnsweringRole],
        kinds: &BTreeMap<String, String>,
        batch: Option<&Parted>,
        by: Option<&ProposedBy>,
    ) -> Result<Parted, PromptPart> {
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
        // A stage that proposes is told what names its claims and its wait on the
        // person's round just before the way to stop short, wherever its
        // template puts that way
        // (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
        let tells = stage.proposes() || stage.talk();
        let by = by.filter(|_| tells);
        let elaboration = place.elaboration.is_some();
        let proposing = by.map(|by| match stage.proposes() {
            true => crate::prompt::proposing_text(by, elaboration),
            false => crate::prompt::talk_text(by, elaboration),
        });
        // An agent that starts with the words of its intent is told how to read the
        // intent again
        // (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
        let again =
            crate::context::holds_the_intent(place, stage).then_some(crate::prompt::INTENT_AGAIN);
        let stop_short = agent.and_then(|agent| {
            let way = way_to_stop_short(agent, identity);
            let own = [proposing, again.map(str::to_string), Some(way)];
            let own = own.into_iter().flatten().map(Parted::flumes);
            Parted::joined(batch.cloned().into_iter().chain(own), "\n\n")
        });
        // A name or a path that the kind's text asks for stands in that text
        // as a part of it. What another gives is a part of its own.
        let version = place.kind.version.to_string();
        let kinds_own = |text: &str| Parted::of(KIND, Some(&version), text);
        let fill = |part: PromptPart| -> Option<Parted> {
            let text = match part {
                PromptPart::Brief => {
                    let brief = place.brief.as_deref()?;
                    return Some(Parted::of(part.name(), None, brief));
                }
                PromptPart::Words => return words.cloned(),
                PromptPart::Needs => return stop_short.clone(),
                PromptPart::Unready => return Some(setup(&held.readiness)),
                PromptPart::Group => {
                    let text = group.filter(|_| stage.repeats).map(group_text)?;
                    return Some(Parted::of(PromptPart::Change.name(), None, text));
                }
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
                PromptPart::Made => (!stage.makes.is_empty()).then(|| self.made_path(&place.id)),
                PromptPart::Notes => stage
                    .repeats
                    .then(|| notes_path(&self.store.folder(&place.id), &stage.name)),
                PromptPart::Session | PromptPart::File => {
                    session_part(part, held.stages[index].session.as_ref())
                }
                PromptPart::Checks => checks.clone(),
            };
            text.map(|text| kinds_own(&text))
        };
        // The words a template has no place for come last, but before the
        // way to stop short where that ends the prompt
        // (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
        let unasked = words.filter(|_| !asks(&stage.prompt, PromptPart::Words));
        let (body, way_after) = match before_last_needs(&stage.prompt) {
            Some(body) if unasked.is_some() => (body, true),
            _ => (
                stage.prompt.as_str(),
                !asks(&stage.prompt, PromptPart::Needs),
            ),
        };
        let mut text = render(body, kinds_own, fill)?;
        if let Some(words) = unasked {
            text.then(unasked_words(words.clone()));
        }
        if way_after {
            text.then(stop_short.clone().ok_or(PromptPart::Needs)?);
        }
        if held.first_stage(index)
            && held.readiness.failed().is_some()
            && !asks(&stage.prompt, PromptPart::Unready)
        {
            text.then(setup(&held.readiness));
        }
        if let Some(after) =
            agent.and_then(|agent| after_roles(listed, kinds, &place.stream.name, agent))
        {
            text.then(Parted::flumes(after));
        }
        if let Some(amended) = amendments_text(&held.amendments.iter().collect::<Vec<_>>()) {
            text.then(amended);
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
        let ChangeRead::Read { facts } = self.change_read(change.as_ref(), place, head) else {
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
    /// waits for room with its words. The sources that its context asks are
    /// asked once the lock is released too, and the room is then judged anew,
    /// so a slow command holds up no other start. The claim store is asked
    /// before the lock is taken.
    pub(crate) fn start_stage(&self, id: &PlaceId, index: usize, words: Option<String>) -> Start {
        let of = (id.clone(), index);
        // What an earlier start of the stage waited on is not this one's.
        self.unread_contexts.keep(&of, None);
        let mut context = None;
        let mut claims = None;
        // Held up to the claim that has the stage wait, so no settle beside
        // this one reads the context, or lets go of why it waits, before.
        let mut _reads = None;
        let claim = loop {
            let claimed = {
                let _room = self.host.room();
                let queue = self.queue();
                let admit = Admit::Queue(&queue);
                let read = ReadFirst {
                    context: context.as_ref(),
                    claims: claims.as_ref(),
                };
                self.claim(id, index, words.clone(), admit, read)
            };
            match claimed {
                Ok(claim) => break claim,
                Err(Unclaimed::Not(start)) => return start,
                Err(Unclaimed::Context(wanted)) => {
                    _reads = self.begins_context(&of, &wanted);
                    context = Some(self.context_of(&of, &wanted));
                }
                Err(Unclaimed::Claims) => {
                    let Some(read) = self.store.read(id) else {
                        return Start::NoPlace;
                    };
                    let _asks = self.begins_claims(&read.state, index);
                    claims = Some(self.start_claims(&read.state, index));
                }
            }
        };
        drop(_reads);
        self.open(id, claim)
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
    /// A start of a place whose agents can propose is claimed with what the
    /// claim store gives it, in `first`; claimed without, it writes nothing and
    /// wants that read.
    /// A start whose context asks a command is claimed with its context, as it
    /// was read or the source that could not be asked. Claimed with none, it
    /// writes nothing and gives what it wants read, once nothing else refuses
    /// it or has it wait. With a source not asked, its stage waits for room.
    /// A start that goes on with a conversation keeps the standing prompt
    /// that the conversation began with.
    pub(crate) fn claim(
        &self,
        id: &PlaceId,
        index: usize,
        words: Option<String>,
        admit: Admit<'_>,
        first: ReadFirst<'_>,
    ) -> Result<Claim, Unclaimed> {
        // A stop of the computer ends the terminals beside flume host, so an
        // open made now would fail in one that ends.
        if self.watches.are_over() {
            return Err(Start::Stopping(STOPPING.into()).into());
        }
        let ReadFirst { context, claims } = first;
        let Some(read) = self.store.read(id) else {
            return Err(Start::NoPlace.into());
        };
        if let Some(words) = self.lease_lapsed(&read.state) {
            return Err(Start::Lapsed(words).into());
        }
        if let Some(words) = self.closed_before(&read.state, index) {
            return Err(Start::Lapsed(words).into());
        }
        // A session of a statechart stage's entry that is over starts no
        // agent, whatever would start it: a retry, a wait for room, or the
        // start after a spent account or an unsettled agent. Before any
        // other session starts, the agent of each such session is ended as
        // a stop with no force would, so none works on beside it
        // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
        if let Some(words) = crate::chart::over(&read.state, index) {
            return Err(Start::Over(words).into());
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
            return Ok(self.claim_run(id, index, admit.queue())?);
        }
        if claims.is_none() && self.asks_for_claims(&read.state) {
            return Err(Unclaimed::Claims);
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
        // The host's settings may take the place's kind no more since its
        // launch, or since its agent hibernated: its words refuse the start
        // ahead of every other setting.
        let reading = match (
            self.untaken_here(place)
                .or(queue.stream(&place.stream.name).fault),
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
        if let Some(address) = Engine::address_of(&read.state) {
            env.insert(RECIPIENT_VARIABLE.to_string(), address);
        }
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
        // The claim store's variables of the place's id, none where the store
        // takes no such id, stand over the account's, since any agent of the place can propose
        // (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
        let claims_variables = claims.map_or(BTreeMap::new(), |claims| claims.variables.clone());
        let resolution = resolution.and_then(|(resolution, terminal, opens_in)| {
            with_drive(&mut env, &resolution.resolved, account, place, stage_name)?;
            env.extend(claims_variables);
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
        // The agent's profile is asked under the same environment what the
        // session holds of what its layers name, before anything opens: a
        // start that would lack a guard is refused until a retry
        // (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
        let sources = self.sources_of(&place.repository);
        let named = sources.as_ref().ok();
        let mut holds = Held::default();
        let resolution = resolution.and_then(|(resolution, terminal, opens_in)| {
            // One that goes on with a conversation keeps what it began with.
            let fresh = named.filter(|_| after.is_none());
            if let Some(why) = fresh.and_then(|named| {
                crate::context::refused(stage_name, stage.context.as_deref(), &stage.prompt, named)
            }) {
                return Err(why);
            }
            let earlier = after.as_ref().and_then(|after| {
                let at = read.state.index_of(&after.start)?;
                let start = read.state.stages[at].start.as_ref()?;
                (start.identity == after.start).then_some(start.holds.as_ref()?)
            });
            holds = self.held_of(
                place,
                &resolution,
                terminal.0.as_ref(),
                stage,
                named.ok_or(earlier),
                &env,
            )?;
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
        let asked = carry.is_some();
        let resume = match carry {
            Some(Carry::Yes { session }) => Some(session),
            _ => None,
        };
        // No fresh agent is asked for claims without the words that say what
        // names them (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
        // One that goes on with its session was told them, so its start waits
        // on no store.
        let resolution = resolution.and_then(|resolved| {
            if stage.proposes() && resume.is_none() {
                let by = match claims {
                    Some(claims) => claims.by.clone(),
                    // It binds no store, or keeps no origin, which says so.
                    None => self.proposed_by(&read.state),
                };
                by.map_err(|why| {
                    format!("what names the claims of the stage {stage_name} cannot be read: {why}")
                })?;
            }
            Ok(resolved)
        });
        // A stage whose agent was cut off goes on in that agent's session
        // alone, once the person accepted what it had proposed: a fresh agent
        // knows nothing of what is left. Where the session is not carried,
        // the stage ends short, naming what was proposed
        // (flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam).
        let alone = crate::round::goes_on_alone(&read.state.stages[index]);
        if let Some(proposed) = alone.filter(|_| asked && resume.is_none()) {
            let not = conversation.as_ref().and_then(|of| of.why.as_deref());
            let why = not.unwrap_or(CARRIES_NONE);
            self.end_cut_off(id, &read.state, index, proposed, why);
            let words = format!("the session of {stage_name} does not go on: {why}");
            return Err(Start::Over(words).into());
        }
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
        // Its caller is told, and flume starts it anew only at a further ask
        // (a-lost-stage-waits-for-its-caller).
        let gone = after.as_ref().filter(|after| {
            let settled = asked || !after.carry;
            settled
                && resume.is_none()
                && crate::uncarried::stops(&read.state, index, after)
                && !self.asked_anew(id, after)
        });
        if let Some(after) = gone.filter(|_| session.is_none()) {
            let not = conversation.as_ref().and_then(|of| of.why.as_deref());
            let why = not.unwrap_or(CARRIES_NONE);
            let words = words.as_deref();
            let ended = self.end_session_gone(id, &read.state, index, after, words, why);
            return Err(match ended {
                Ok(words) => Start::Over(words),
                Err(why) => Start::Unrecorded(why),
            }
            .into());
        }
        // A new agent is told nothing of the session that its stage slept in.
        let woke = words.as_deref().is_some_and(crate::hibernate::wakes_asking);
        let kept_words = words.as_deref().and_then(crate::hibernate::without_waking);
        let fresh = if lost {
            Some(then_words(StartReason::Lost.words(), kept_words))
        } else if hibernated {
            Some(then_words(StartReason::Hibernated.words(), kept_words))
        } else {
            kept_words.map(str::to_string)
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
        // Boom's last log entry, read before the claim's write, for a stage
        // that proposes; a resume takes over its start's
        // (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
        let boom = claims
            .filter(|_| resumes.is_none())
            .and_then(|claims| claims.entry.clone());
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
        let label_name = label.as_ref().map(|label| label.name.as_str());
        // A start that goes on with a conversation keeps the standing prompt
        // that the conversation began with, and what status says of it, and
        // asks no source. One kept before a start recorded its own is read as
        // a fresh start's is.
        let kept = resume
            .as_ref()
            .and(after.as_ref())
            .and_then(|after| {
                let at = read.state.index_of(&after.start)?;
                read.state.stages[at].start.as_ref()
            })
            .filter(|start| {
                after
                    .as_ref()
                    .is_some_and(|after| after.start == start.identity)
            })
            .and_then(|start| start.standing.as_ref().map(|standing| (start, standing)));
        let commanded = asks_a_command(place, stage, &sources);
        let wants_context = kept.is_none() && commanded;
        // With no command to ask, the context is read here; else it is the
        // one that the caller read. The sources read again for this claim
        // that cannot be read have the stage wait, as one not asked does.
        let context = match (&sources, &resolution) {
            _ if kept.is_some() => None,
            (Err(why), _) if commanded && context.is_some() => Some(Err(ContextUnread {
                source: crate::context::SOURCES.into(),
                why: why.clone(),
                set_in: None,
            })),
            (_, Ok((resolution, _, _))) if !commanded => {
                ContextWanted::of(place, stage, &resolution.resolved, sources.clone())
                    .ok()
                    .map(|wanted| self.read_context(&wanted))
            }
            _ => context.cloned(),
        };
        let given = context.as_ref().and_then(|context| context.as_ref().ok());
        // The prompt of the start that the stage would make from `held`,
        // and whether the queue has it wait.
        let read_prompt = |held: &HeldState, resolution: &Resolution| {
            let head = self
                .history
                .head(&held.place.repository, &held.place.branch)
                .unwrap_or_else(Revision::unread);
            let group = self.group_at(held, index, held.place.counts_from(&head));
            let identity = match &resumes {
                Some(from) => Identity {
                    resume: from.identity.resume + 1,
                    ..from.identity.clone()
                },
                None => self.next_identity(held, index),
            };
            let agent = resolution.agent.as_ref();
            // Each start is given the standing prompt, a resume's too. A
            // program with no way to take one gets it at the head of its
            // session's first prompt, and a start that goes on with that
            // session does not repeat it.
            let standing = match (&kept, given) {
                (Some((start, standing)), _) => standing.text.clone().map(|text| {
                    let parts = start.parts.iter();
                    let parts = parts.filter(|part| part.of == PromptKind::Standing);
                    let parts = parts.cloned().collect();
                    Parted { text, parts }
                }),
                (None, Some(context)) => context.standing(
                    &held.place.kind,
                    held.declared(index),
                    &resolution.resolved.settings,
                ),
                (None, None) => None,
            };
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
            // A conversation that goes on is given the amendments that it
            // lacks, and a fresh one each of them.
            let every = || held.amendments.iter().collect::<Vec<_>>();
            let gives = match held.stages[index].start.as_ref() {
                Some(last) if resume.is_some() => crate::amendments::lacked_by(held, last),
                _ => every(),
            };
            let way = |mut first: Parted| {
                first.then(Parted::flumes(way_to_stop_short(agent, &identity)));
                let after = after_roles(&listed, &kinds, stream, agent);
                let after = after.map(Parted::flumes);
                for next in [after, amendments_text(&gives)].into_iter().flatten() {
                    first.then(next);
                }
                first
            };
            let batch = batched
                .as_ref()
                .filter(|batched| batched.identity == identity)
                .map(|batched| &batched.words);
            let then_batch = |mut first: Parted| {
                if let Some(batch) = batch {
                    first.then(batch.clone());
                }
                first
            };
            let filled = match &resume {
                Some(_) if lost => {
                    let mut resumed = Parted::flumes(StartReason::Resumed.words());
                    if let Some(words) = &words {
                        resumed.then(given_words(held, words));
                    }
                    Ok((way(then_batch(resumed)), words.clone()))
                }
                // A resume of a hibernated start is sent the resume's words,
                // then what is unread at its agent's address, or flume's
                // for a bare resume where neither is, and the way to stop
                // short, and keeps the words its start was given.
                Some(_) if hibernated => {
                    // A question that flume's own end replaced takes no answer
                    // any more, so its session is told to put it again.
                    let again = crate::said::left_open(held, index, true, woke)
                        .map(|end| crate::said::put_again(end, words.is_some()));
                    let first = match (&words, &again, batch) {
                        (Some(words), ..) => Some(given_words(held, words)),
                        (None, None, Some(_)) => None,
                        (None, ..) => Some(Parted::flumes(StartReason::Woken.words())),
                    };
                    let parts = [first, again.map(Parted::flumes), batch.cloned()];
                    let parts = parts.into_iter().flatten();
                    let resumed = Parted::joined(parts, "\n\n").unwrap_or_default();
                    let given = resumes.as_ref().and_then(|from| from.words.clone());
                    Ok((way(resumed), given))
                }
                Some(_) => {
                    // The carried conversation holds what its stage was told
                    // before, which the record keeps for a fresh start after
                    // this one.
                    let carried = StartReason::Carried.words();
                    let told = words
                        .as_deref()
                        .and_then(|words| StartReason::Spent.rest(words));
                    let given = then_words(carried.clone(), told);
                    Ok((way(then_batch(Parted::flumes(carried))), Some(given)))
                }
                None => {
                    let own = fresh_words(&held.stages[index], fresh.as_deref());
                    // What was said so far goes in the prompt alone. The
                    // record keeps the start's own words, so a later fresh
                    // start says it once, as it stands then.
                    let batched = batch.map(|batch| batch.text.as_str());
                    let given = [own.as_deref(), batched].map(Option::unwrap_or_default);
                    let given = given.join("\n\n");
                    let retried = after
                        .as_ref()
                        .is_some_and(|after| after.resumed_by.is_none());
                    let again = crate::said::left_open(held, index, false, woke)
                        .filter(|end| !crate::said::gives_question(&given, end));
                    let said = self.said_so_far(held, index, &given, again);
                    let again = again
                        .map(|end| crate::said::put_again(end, retried && kept_words.is_some()));
                    let said = said.map(|said| Parted::of(SAID, None, said));
                    let own = own.map(|own| given_words(held, &own));
                    let parts = [said, own, again.map(Parted::flumes)];
                    let own = Parted::joined(parts.into_iter().flatten(), "\n\n");
                    self.fill(
                        held,
                        index,
                        &identity,
                        own.as_ref(),
                        Some(agent),
                        group.as_ref().map(Option::as_ref),
                        &listed,
                        &kinds,
                        batch,
                        claims.and_then(|claims| claims.by.as_ref().ok()),
                    )
                    .map(|text| (headed(standing.as_ref(), agent, text), fresh.clone()))
                }
            };
            let waits = match admit {
                Admit::Queue(queue) => queue.must_wait(
                    id,
                    crate::drive::drive_of(&held.place),
                    &held.place.stream.name,
                    label_name,
                    Some(&programs.able),
                    held.priority,
                ),
                Admit::Waiting(_) => false,
            };
            PromptRead {
                of: PromptOf::of(held, index),
                identity,
                head,
                group: group.flatten(),
                standing_parts: standing
                    .as_ref()
                    .filter(|_| agent.parts().builds(Part::Instructions))
                    .map(|standing| standing.parts_of(PromptKind::Standing))
                    .unwrap_or_default(),
                standing: standing.map(|standing| standing.text),
                filled,
                amendments: gives.iter().map(|of| of.amendment.id.clone()).collect(),
                waits,
            }
        };
        // What the agent of that start opens with: a secret and a hold of
        // its own, and its record.
        let read_opening = |held: &HeldState,
                            prompt: &PromptRead,
                            resolution: &Resolution,
                            named: &ProfileHeld,
                            opens_in: &Option<SessionHeld>| {
            let account = match &chosen {
                Choice::Chose { held, .. } => Some(held.clone()),
                _ => None,
            };
            let carried = conversation
                .as_ref()
                .map(|conversation| conversation.carried);
            let moved = self.stage_moved(held, index, account.as_ref(), carried, queue, now);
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
            match (&kept, given) {
                (Some((start, _)), _) => {
                    let held = |setting: &String| setting.starts_with(crate::context::SETTING);
                    let given = start.from.iter().filter(|(setting, _)| held(setting));
                    from.extend(given.map(|(setting, given)| (setting.clone(), given.clone())));
                }
                (None, Some(context)) => from.extend(context.given.clone()),
                (None, None) => {}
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
                    &prompt.identity,
                    &prompt.of.place.location,
                    &secret,
                )
            };
            AgentOpening {
                secret,
                hold,
                by: self.host.command(),
                program,
                settings: resolution.resolved.settings.clone(),
                // Names only: the values reach the agent's command and
                // nothing keeps them.
                // It only tells, so the first ones are kept.
                from: List::first(flume_seams::unvalued_from(&from))
                    .into_vec()
                    .into_iter()
                    .collect(),
                own: resolution.resolved.own.as_ref().map(|own| OwnHeld {
                    files: own.files.clone(),
                    passed: None,
                }),
                account,
                moved,
                start_record,
                holds: Some(holds.clone()),
                may_name: listed.iter().map(|role| role.address.clone()).collect(),
                conversation: conversation.clone(),
                session: opens_in.clone(),
                label: label.clone(),
                terminal: named.clone(),
            }
        };
        let mut ask = StageClaimed {
            index,
            order: match admit {
                Admit::Queue(queue) => Some(queue.next_order()),
                Admit::Waiting(_) => None,
            },
            session,
            words: words.clone(),
            after: after.clone(),
            refused: resolution.as_ref().err().cloned(),
            no_account: matches!(chosen, Choice::Wait),
            resumes: resumes.clone(),
            resumed_by,
            made_from,
            boom,
            wants_context,
            context: context
                .as_ref()
                .map(|context| context.as_ref().map(|_| ()).map_err(Clone::clone)),
            prompt: None,
            opening: None,
        };
        let mut claimed = Err(Start::NoPlace.into());
        for _ in 0..CLAIMS {
            let told = match self.ask_or_why(id, ask.clone()) {
                Ok(Some(Claimed::Not(start))) => {
                    claimed = Err(start.into());
                    break;
                }
                Ok(Some(told)) => told,
                Ok(None) => break,
                // The store refused the events of the claim's write, a wait
                // for room's among them, so nothing of it is written.
                Err(why) => {
                    let why = format!("{why}; the stage starts again at the next settle");
                    claimed = Err(Start::Unrecorded(why).into());
                    break;
                }
            };
            let Ok((resolution, (terminal, named), opens_in)) = &resolution else {
                break;
            };
            if told == Claimed::ReadContext {
                claimed = Err(
                    match ContextWanted::of(place, stage, &resolution.resolved, sources.clone()) {
                        Ok(wanted) => Unclaimed::Context(Box::new(wanted)),
                        Err(why) => Start::Unrecorded(why).into(),
                    },
                );
                break;
            }
            // What the start is given is read of the place as it stands
            // now, once the claim says that the start may be made.
            if told != Claimed::Live {
                let Some(now_held) = self.store.read(id) else {
                    break;
                };
                let held: &HeldState = &now_held.state;
                match &ask.prompt {
                    Some(prompt) if told == Claimed::ReadOpening => {
                        ask.opening = Some(read_opening(held, prompt, resolution, named, opens_in));
                    }
                    _ => {
                        ask.prompt = Some(read_prompt(held, resolution));
                        ask.opening = None;
                    }
                }
                continue;
            }
            let (Some(prompt), Some(opening)) = (ask.prompt.take(), ask.opening.take()) else {
                break;
            };
            let Ok((text, _)) = prompt.filled else {
                break;
            };
            claimed = Ok(Claim::Agent(Box::new(AgentClaim {
                identity: prompt.identity,
                secret: opening.secret,
                hold: opening.hold.words,
                text: text.text,
                standing: prompt
                    .standing
                    .filter(|_| resolution.agent.parts().builds(Part::Instructions)),
                place: prompt.of.place.place_ref(),
                settings: resolution.command_settings(),
                env: env.clone(),
                record: opening.start_record,
                agent: resolution.agent.clone(),
                session: read.state.role.clone(),
                terminal: terminal.clone(),
                opens_in: opens_in.clone(),
                mode: resolution.mode.clone(),
                resume: resume.clone(),
                own: resolution.own_keys(),
                holds: holds.clone(),
            })));
            break;
        }
        if let Err(Unclaimed::Not(Start::Unrecorded(why))) = &claimed {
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

    /// Starts the stage at `index` and answers whether its state changed: a
    /// start that flume's store refused whole, one whose place is past its
    /// lease's expiry, or one asked while flume host ends, leaves the stage as it stood for the next settle.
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
    /// agent's start, and so do a host's settings that do not take the
    /// place's kind.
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
            .untaken_here(place)
            .map_or_else(|| self.stream_terminal(&place.stream.name), Err)
            .and_then(|terminal| {
                let opens_in = queue.session_of(
                    &place.stream.name,
                    &place.kind.name,
                    &stage_name,
                    &Settings::default(),
                )?;
                Ok((terminal, opens_in))
            });
        let mut ask = RunClaimed {
            index,
            refused: terminal.as_ref().err().cloned(),
            made_from: self.store.made(id).len(),
            opening: None,
        };
        let mut claimed = Err(Start::NoPlace);
        for _ in 0..CLAIMS {
            let told = match self.ask_or_why(id, ask.clone()) {
                Ok(Some(Claimed::Not(start))) => {
                    claimed = Err(start);
                    break;
                }
                Ok(Some(told)) => told,
                Ok(None) => break,
                Err(why) => {
                    claimed = Err(Start::Unrecorded(format!(
                        "{why}; the stage starts again at the next settle"
                    )));
                    break;
                }
            };
            let Ok(((terminal, named), opens_in)) = &terminal else {
                break;
            };
            if told != Claimed::Live {
                // What the run opens with is read of the place as it stands
                // now, once the claim says that the run may be made.
                let Some(now_held) = self.store.read(id) else {
                    break;
                };
                ask.opening = RunOf::of(&now_held.state, index)
                    .map(|of| self.run_opening(&now_held.state, index, of, named, opens_in));
                continue;
            }
            let Some(opening) = ask.opening.take() else {
                break;
            };
            claimed = Ok(Claim::Run(Box::new(RunClaim {
                identity: opening.identity,
                secret: opening.secret,
                record: opening.start_record,
                hold: opening.hold.words,
                place: opening.of.place.place_ref(),
                place_id: opening.of.place_id,
                address: opening.of.address,
                conflict: opening.of.conflict,
                words: opening.of.words,
                terminal: terminal.clone(),
                opens_in: opens_in.clone(),
            })));
            break;
        }
        if let Err(Start::Unrecorded(why)) = &claimed {
            self.log(&format!(
                "the run of {id}'s command stage {stage_name} was not made: {why}"
            ));
        }
        claimed
    }

    /// What the run `of` of the command stage at `index` opens with: its
    /// identity, a secret and a hold of its own, and its start's record.
    fn run_opening(
        &self,
        held: &HeldState,
        index: usize,
        of: RunOf,
        terminal: &ProfileHeld,
        session: &Option<SessionHeld>,
    ) -> RunOpening {
        let head = self
            .history
            .head(&of.place.repository, &of.place.branch)
            .unwrap_or_else(Revision::unread);
        let identity = self.next_identity(held, index);
        let secret = self.host.secret();
        let hold = self.host.hold(&secret);
        let program = of.words[0].clone();
        let start_record = start_record(
            &program,
            None,
            &run_variables(&of.place_id, of.address.as_ref(), of.conflict.as_ref()),
            &[],
            &identity,
            &of.place.location,
            &secret,
        );
        RunOpening {
            of,
            identity,
            head,
            secret,
            hold,
            by: self.host.command(),
            program,
            start_record,
            session: session.clone(),
            terminal: terminal.clone(),
        }
    }

    /// Opens the agent of a claimed start, out of the room lock. A standing
    /// role's checkouts are first moved to their bases' tips. An open that
    /// the terminal refuses ends the start, which frees its room. Once the
    /// open answers, the start is no longer opening. An agent that came up
    /// is sent its prompt at once when it said it started and waits, and
    /// the settles that follow read its receipt
    /// (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    /// A start that no longer stands opens nothing.
    /// So the command that opened it, a launch, a retry or a settle, moves
    /// it on with no wait on the agent. A start held at its program's
    /// question stays starting, the question's words kept with it, and
    /// waits on a person.
    ///
    /// An opener that is done leaves no start opening: where the store did
    /// not take the open's end, or the opener broke, the place's settle
    /// writes it as an open with no answer ([`Engine::end_left_opens`]), and
    /// whoever asked for the start is told that it is not known, never that
    /// it was made. A flume host that stops leaves the open to its next
    /// start.
    pub(crate) fn open(&self, id: &PlaceId, claim: Claim) -> Start {
        let (identity, state) = match &claim {
            Claim::Run(run) => (run.identity.clone(), StageState::Failed),
            Claim::Agent(claim) => (claim.identity.clone(), StageState::NeverBegun),
        };
        let mut start = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.open_claimed(id, claim)
        }));
        if matches!(&start, Err(broke) if broke.is::<Halted>()) {
            std::panic::resume_unwind(start.expect_err("it halted"));
        }
        let open = LeftOpen {
            place: id.clone(),
            words: format!("what became of the open of {identity} was not recorded"),
            identity,
            state,
        };
        if self.still_opening(&open) {
            // The terminal's own refusal, or words that say more, stand.
            if let Ok(Start::Opened(_) | Start::Held(_) | Start::NeverBegun(_)) = &start {
                start = Ok(Start::Unanswered(open.words.clone()));
            }
            self.store.leave_open(open);
            self.end_left_opens(id);
        }
        start.unwrap_or_else(|broke| std::panic::resume_unwind(broke))
    }

    /// Whether the start of `open` still reads opening. One that cannot be
    /// read does.
    fn still_opening(&self, open: &LeftOpen) -> bool {
        let Ok(read) = self.store.read_or_why(&open.place) else {
            return true;
        };
        read.is_some_and(|read| {
            let index = read.state.index_of(&open.identity);
            let start = index.and_then(|index| read.state.stages[index].start.as_ref());
            start.is_some_and(|start| start.opening.is_some())
        })
    }

    /// Writes each open of the place whose opener is done and whose end the
    /// store did not take as one that got no answer, since it may have left
    /// an agent, which the start's watch says. One that the store refuses
    /// again waits for the place's next settle
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    pub(crate) fn end_left_opens(&self, id: &PlaceId) {
        for open in self.store.left_opens(id) {
            if self.still_opening(&open) {
                self.unanswered(id, &open.identity, open.state, &open.words, None);
            }
            if !self.still_opening(&open) {
                self.store.forget_open(&open);
            }
        }
    }

    /// [`Engine::open`], up to the end that its opener writes.
    fn open_claimed(&self, id: &PlaceId, claim: Claim) -> Start {
        let claim = match claim {
            Claim::Run(run) => return self.open_run(id, *run),
            Claim::Agent(claim) => *claim,
        };
        let AgentClaim {
            identity,
            secret,
            hold,
            text,
            standing,
            place,
            settings,
            env,
            record,
            agent,
            session,
            terminal,
            opens_in,
            mode,
            resume,
            own,
            holds,
        } = claim;
        self.move_checkouts(id);
        if let Err(over) = self.still_opens(id, &identity) {
            return over;
        }
        let folder = self.store.folder(id);
        let mut command = agent.command(
            &folder,
            &settings,
            standing.as_deref(),
            mode.as_deref(),
            &own,
            &holds,
            resume.as_deref(),
            &env,
            &place,
            &identity,
            &secret,
            &text,
        );
        // The start's record stands in a file before the agent opens, so
        // whatever speaks for the start finds the place's folder and compares
        // itself with no answer of flume host
        // (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
        // An agent whose profile builds started compares itself. Any other
        // has its program run through flume's launcher, which
        // checks the start, writes its word with the process it becomes, and
        // becomes the program
        // (flume-runs-every-program-its-terminal-can-start-under-a-profile).
        let path = record_path(&folder, &identity);
        let text = serde_json::to_string(&record).expect("a start's record is JSON");
        command.env.insert(RECORD_VARIABLE.into(), path.clone());
        command.files.insert(path, text);
        if !agent.parts().builds(Part::Started) {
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
            self.ask(
                id,
                OpeningEnded {
                    identity: identity.clone(),
                },
            );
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
        self.reads_anew();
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
        let recorded = self.ask_or_why(
            id,
            AgentOpened {
                identity: identity.clone(),
                opened: opened.clone(),
                passed,
            },
        );
        if let Some(left) = self.open_unrecorded(&identity, &opened, recorded.err()) {
            return left;
        }
        match opened {
            Opened::Opened { .. } => {
                self.send_prompt(id);
                Start::Opened(identity)
            }
            Opened::Held { screen } => {
                self.ask(
                    id,
                    DialogHeld {
                        identity: identity.clone(),
                        words: screen,
                    },
                );
                Start::Held(identity)
            }
            Opened::NotComeUp { screen } => {
                self.never_begun_with(id, &identity, screen);
                Start::NeverBegun(identity)
            }
            Opened::Refused { reason } => {
                let failure = open_refused(&identity, &reason);
                self.not_opened(id, &identity, failure);
                Start::NotOpened(reason)
            }
            Opened::Unanswered { why } => Start::Unanswered(why),
        }
    }

    /// What the opener of `identity` answers where the store refused, for
    /// `why`, the record of what the terminal answered: that it is not
    /// known, since an agent or a run may stand there with nothing recorded.
    /// None where the store took it, and where the terminal refused the open,
    /// whose words say so.
    fn open_unrecorded(
        &self,
        identity: &Identity,
        opened: &Opened,
        why: Option<String>,
    ) -> Option<Start> {
        let words = format!(
            "what became of the open of {identity} was not recorded: {}",
            why?
        );
        self.log(&words);
        (!matches!(opened, Opened::Refused { .. })).then_some(Start::Unanswered(words))
    }

    /// Whether the claimed start under `identity` still stands to be opened,
    /// or what its opener answers where it does not: it ended, or another
    /// start took its place
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    /// A store that cannot be read ends no start.
    fn still_opens(&self, id: &PlaceId, identity: &Identity) -> Result<(), Start> {
        let Ok(read) = self.store.read_or_why(id) else {
            return Ok(());
        };
        let stands = read.is_some_and(|read| {
            let index = read.state.index_of(identity);
            let start = index.and_then(|index| read.state.stages[index].start.as_ref());
            start.is_some_and(|start| start.opening.is_some() && !start.exited())
        });
        if stands {
            return Ok(());
        }
        self.ask(
            id,
            OpeningEnded {
                identity: identity.clone(),
            },
        );
        Err(Start::NotOpened(format!(
            "the start {identity} was over before its agent opened"
        )))
    }

    /// Runs a claimed command's run. It writes the run's script and the
    /// start's record as the command's files in the place's own folder,
    /// readable by the host's user alone. It asks the stream's terminal to run `/bin/sh`
    /// with the script's path, under `FLUME_RECORD`, the record's file,
    /// `FLUME_AGENT`, `FLUME_SECRET`,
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
            record,
            hold,
            place,
            place_id,
            address,
            conflict,
            words,
            terminal,
            opens_in,
        } = run;
        if let Err(over) = self.still_opens(id, &identity) {
            return over;
        }
        let folder = self.store.folder(id);
        let ran = crate::command::run_folder(&folder, &identity);
        let script = format!("{ran}/{}", crate::command::SCRIPT);
        let text = crate::command::run_script(&self.host.launcher(), &ran, &words);
        let recorded = record_path(&folder, &identity);
        let record = serde_json::to_string(&record).expect("a start's record is JSON");
        let mut env = run_variables(&place_id, address.as_ref(), conflict.as_ref());
        env.extend([
            (RECORD_VARIABLE.to_string(), recorded.clone()),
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
            files: BTreeMap::from([(script, text), (recorded, record)]),
            hold,
            ..AgentCommand::default()
        };
        if let Err(failure) = self.write_files(id, &folder, &command) {
            self.run_failed(id, &identity, &script_unwritten(&identity, &failure));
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
        let recorded = self.ask_or_why(
            id,
            RunOpened {
                identity: identity.clone(),
                opened: opened.clone(),
            },
        );
        if let Some(left) = self.open_unrecorded(&identity, &opened, recorded.err()) {
            return left;
        }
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
        self.ask(
            id,
            RunFailed {
                identity: identity.clone(),
                words: words.to_string(),
                output,
            },
        );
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
            went_to: None,
        });
        self.ask(
            id,
            OpenUnanswered {
                identity: identity.clone(),
                state,
                words: words.to_string(),
                passed,
                ran,
            },
        );
    }

    /// The start under `identity` ended never begun, its room freed, and
    /// `failure` kept with the place and written as the stage's end, so
    /// status and the end delivered give why it never opened.
    fn not_opened(&self, id: &PlaceId, identity: &Identity, failure: String) {
        self.ask(
            id,
            NotOpened {
                identity: identity.clone(),
                failure,
            },
        );
    }

    /// Writes each file and makes each link `command` lists in the place's own `folder`
    /// through the store, written beside and renamed over, readable by
    /// the host's user alone; or, writing nothing, why not: a file
    /// outside the folder, named, or the store's words.
    fn write_files(
        &self,
        id: &PlaceId,
        folder: &str,
        command: &AgentCommand,
    ) -> Result<(), String> {
        let session = &command.session;
        let mut listed = command
            .files
            .keys()
            .chain(session.files.keys())
            .chain(session.links.keys());
        if let Some(outside) = listed.find(|path| !under(folder, path)) {
            return Err(format!(
                "its command lists the file {outside}, which lies outside the place's folder {folder}"
            ));
        }
        for (path, text) in command.files.iter().chain(&session.files) {
            self.store.write_file(id, path, text)?;
        }
        for (path, target) in &session.links {
            self.store.write_link(id, path, target)?;
        }
        Ok(())
    }

    /// Closes the stage of the start under `identity`, if it is still the
    /// stage's, as `ended` says, and writes `end` as its stage's end in the
    /// same write, so the end is recorded whole with what was read of it.
    pub(crate) fn end_start(
        &self,
        id: &PlaceId,
        identity: &Identity,
        ended: StartEnds,
        end: Option<StageEnd>,
    ) {
        if let Err(why) = self.end_start_or_why(id, identity, ended, end) {
            self.log(&why);
        }
    }

    /// [`Engine::end_start`], or why the store refused the write.
    pub(crate) fn end_start_or_why(
        &self,
        id: &PlaceId,
        identity: &Identity,
        ended: StartEnds,
        end: Option<StageEnd>,
    ) -> Result<(), String> {
        let written = self.ask_or_why(
            id,
            StartEnded {
                identity: identity.clone(),
                ended,
                end,
            },
        );
        // What the start's watch heard of the close is written with it.
        self.record_of(id, Some(identity));
        written.map(drop)
    }
}

/// The variables of a command's run that its start's record takes as
/// resolved: `FLUME_PLACE_ID`, its place's id in flume's store,
/// `FLUME_RECIPIENT`, its place's `address` where it has one, and
/// `FLUME_CONFLICT_REVISION` only where `conflict` gives one, absent and
/// never empty otherwise.
fn run_variables(
    place_id: &str,
    address: Option<&String>,
    conflict: Option<&Revision>,
) -> BTreeMap<String, String> {
    let mut given = BTreeMap::from([(
        crate::start_record::PLACE_ID_VARIABLE.to_string(),
        place_id.to_string(),
    )]);
    if let Some(address) = address {
        given.insert(RECIPIENT_VARIABLE.to_string(), address.clone());
    }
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
                None,
            )
        };
        held.place.binding = Binding {
            merge_queue: Some("queue".into()),
            ..Binding::default()
        };
        assert_eq!(held.place.base, "main");
        let text = fill(&held).expect("the prompt filled").text;
        assert!(text.starts_with("run queue-checks main once\n\n"), "{text}");
        assert_eq!(queue.log.calls(), Vec::<String>::new(), "the fake's log");
        held.place.binding = Binding::default();
        assert_eq!(fill(&held), Err(PromptPart::Checks), "no merge queue bound");
        assert_eq!(queue.log.calls(), Vec::<String>::new(), "the fake's log");
    }
}
