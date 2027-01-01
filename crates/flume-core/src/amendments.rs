//! The amendments of a place: a claim that rests under a unit gets a newer
//! version while the unit's work goes on, and the unit's words change with
//! it. flume keeps each amendment with the unit's place, whole and in the
//! order that they came, for the command and for the cloud alike
//! ([`Engine::amend`]). A running agent gets it as a message, each agent that
//! starts later in its prompt, and the place is submitted only once an agent
//! has it
//! (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session,
//! a-changed-claim-reaches-work-in-flight-as-an-amendment).
//!
//! Who lacks an amendment is worked out here from the receipts, and stored
//! nowhere.

use crate::base::{base_place, queue_has};
use crate::deliveries::unconfirmed;
use crate::hibernate::hibernation_claimed;
use crate::machine::asks::requests::Amend;
use crate::machine::decide::{Decides, Step};
use crate::machine::words::{holds_secret, sure_secret_in, Known};
use crate::message::{message_key, FLUME};
use crate::open_sessions::waits_on_answer;
use crate::prompt::amendment_text;
use crate::start::Starts;
use crate::Engine;
use flume_seams::*;
use serde::{Deserialize, Serialize};

/// What the message of an amendment says after it.
const ANSWERS_NOTHING: &str = "This answers no question that you asked. Confirm it once you have read it, and change the work as it says.";

/// The version of flume's store that holds an amendment's two events.
const AMENDED: u32 = 10;

/// What becomes of an amendment, as the published `amendment_answer` says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "answer", rename_all = "snake_case", deny_unknown_fields)]
pub enum AmendmentAnswer {
    /// It is kept with the place. `queued` says that the work was in the
    /// merge queue then, so that it can land without the amendment.
    Kept { queued: bool },
    /// The place's work is over.
    Refused { reason: WorkEnded },
    /// The fault is the amendment's own, and final for its id.
    NotKept { reason: NotKept },
}

/// How the work ended that takes no amendment any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkEnded {
    Landed,
    Ended,
}

impl WorkEnded {
    pub(crate) fn of(over: &Over) -> WorkEnded {
        match over {
            Over::Landed { .. } => WorkEnded::Landed,
            _ => WorkEnded::Ended,
        }
    }
}

/// Why an amendment is not kept, in the one word that is published.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotKept {
    SecretInWords,
    SecretInChange,
    /// The published form has this word, and flume never gives it: the words
    /// keep a path as it was written.
    PathInWords,
    /// As [`NotKept::PathInWords`], of what to change.
    PathInChange,
    NoAgent,
    Follows,
    Other,
}

/// What an amendment came to, with the longer explanation of one that is not
/// kept, which names the field and never the value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Amended {
    pub answer: AmendmentAnswer,
    pub why: Option<String>,
}

impl Amended {
    pub(crate) fn kept(queued: bool) -> Amended {
        Amended {
            answer: AmendmentAnswer::Kept { queued },
            why: None,
        }
    }

    pub(crate) fn not_kept(reason: NotKept, why: String) -> Amended {
        Amended {
            answer: AmendmentAnswer::NotKept { reason },
            why: Some(why),
        }
    }
}

/// What the amendment of a place of a drive's store came to, and the place
/// on this computer that keeps it, whose settle tells its agent; none where
/// none does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmendedPlace {
    pub place: Option<PlaceId>,
    pub amended: Amended,
}

/// Why an amendment has no answer: the fault is the computer's, and the same
/// amendment later can be kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unanswered {
    /// The host holds no such place.
    NoPlace(String),
    /// The place's store could not be read, or took no event of it.
    Fault(String),
}

impl Unanswered {
    pub fn words(&self) -> &str {
        match self {
            Unanswered::NoPlace(words) | Unanswered::Fault(words) => words,
        }
    }
}

/// The first field of `amendment` that no event may hold, with why: a sure
/// secret in its words or in what it says to change, or a secret, a value
/// shaped as one or a path of the computer among its claims and ids. Its words
/// and what it says to change were written for the unit's agent, so a path and
/// what only looks like a secret stay in them as they are.
fn unfit(amendment: &Amendment, known: &Known) -> Option<(NotKept, String)> {
    let folders = [&known.place, &known.repository, &known.home];
    let path = |text: &str| {
        weir_words::find(text).is_some()
            || folders
                .into_iter()
                .flatten()
                .any(|folder| !folder.is_empty() && text.contains(folder.as_str()))
    };
    let said = |field: &str, what: &str| {
        format!("its {field} hold {what}, so nothing of it was kept: write it again without that")
    };
    let secret = "a secret";
    for (field, text, reason) in [
        ("new words", &amendment.words, NotKept::SecretInWords),
        (
            "words of what to change",
            &amendment.change,
            NotKept::SecretInChange,
        ),
    ] {
        if sure_secret_in(text, known).is_some() {
            return Some((reason, said(field, secret)));
        }
    }
    let named = amendment
        .claims
        .iter()
        .flat_map(|of| [&of.claim, &of.replaces]);
    let mut others = named
        .chain([&amendment.id])
        .chain(&amendment.follows)
        .chain(&amendment.made_by);
    others
        .any(|text| holds_secret(text, known) || path(text))
        .then(|| {
            let what = "a secret, a value shaped as one or a path of this computer";
            (NotKept::Other, said("claims or ids", what))
        })
}

/// The amendment's `id` as a line can name it: none that is no id.
fn id_in_form(id: &str) -> &str {
    let hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    match id.len() == 32 && id.bytes().all(hex) {
        true => id,
        false => "whose id is not in its form",
    }
}

/// The published form's first refusal of `amendment`, which names the place
/// in it and no value.
fn past_its_form(amendment: &Amendment) -> Option<String> {
    let id = "0".repeat(32);
    let event = flume_events::v10::AmendmentKept {
        amendment: amendment.into(),
        at: "2026-01-01T00:00:00Z".to_string().into(),
        cause: id.clone().into(),
        launch_id: None::<String>.into(),
        lease_number: None.into(),
        place_id: id.into(),
    };
    Event::from(event)
        .check()
        .err()
        .map(|refused| refused.to_string())
}

/// Whether no stage of `kind` runs an agent: it is a base place's, or a
/// statechart kind of which each state that runs a template runs the
/// command's, one whose states are decisions alone among them. The states
/// are read from the kind's own text, since one that gives no parameters
/// stands in no list of its stages
/// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
pub(crate) fn runs_no_agent(kind: &Kind) -> bool {
    let commands = |chart: &KindStatechart| {
        // A text that does not parse is no kind's that a launch took.
        let Ok(text) = chart.text.parse::<toml::Table>() else {
            return false;
        };
        let kinds = text.get("kinds").and_then(toml::Value::as_table);
        kinds.is_some_and(|kinds| !kinds.values().any(runs_an_agent))
    };
    base_place(kind) || kind.statechart.as_ref().is_some_and(commands)
}

/// Whether a state of the regions of `of`, a kind's table or a state's, runs a
/// template other than the command's, through its states' own regions.
fn runs_an_agent(of: &toml::Value) -> bool {
    let regions = of.get("regions").and_then(toml::Value::as_table);
    regions.into_iter().flatten().any(|(_, region)| {
        let states = region.get("states").and_then(toml::Value::as_table);
        states.into_iter().flatten().any(|(_, state)| {
            let machine = state.get("machine").and_then(toml::Value::as_str);
            machine.is_some_and(|machine| machine != crate::atoms::COMMAND) || runs_an_agent(state)
        })
    })
}

/// Why the place `held` keeps no amendment: it runs no agent of a unit.
pub(crate) fn runs_no_units_agent(held: &HeldState) -> Option<&'static str> {
    let kind = &held.place.kind;
    if base_place(kind) {
        return Some("it is a base place, which runs no agent");
    }
    if held.role.is_some() || !held.place.checkouts.is_empty() {
        return Some("it is a role's place, whose agent works on no unit");
    }
    runs_no_agent(kind).then_some("each stage of its kind runs a command, and none an agent")
}

/// Whether the work of `held` is in the merge queue or on its way there, so
/// that it can land without an amendment that comes now.
pub(crate) fn queued(held: &HeldState) -> bool {
    queue_has(held)
}

/// The amendments of `held` that the session of the start `n` of the stage
/// named `stage` lacks, in the order kept: those that no agent of that start,
/// or of a start in `carries` whose conversation it goes on with, has.
pub(crate) fn lacked<'a>(
    held: &'a HeldState,
    stage: &str,
    n: u32,
    carries: &[u32],
) -> Vec<&'a AmendmentHeld> {
    let own =
        |of: &AmendmentReceipt| of.stage == stage && (of.start == n || carries.contains(&of.start));
    held.amendments
        .iter()
        .filter(|of| !of.receipts.iter().any(own))
        .collect()
}

/// The amendments of `held` that the agent of `start` lacks.
pub(crate) fn lacked_by<'a>(held: &'a HeldState, start: &StartHeld) -> Vec<&'a AmendmentHeld> {
    lacked(held, &start.identity.stage, start.n, &start.carries)
}

/// The starts whose conversation a start after `last` goes on with, where
/// `conversation` says that it carries one.
pub(crate) fn carried(last: Option<&StartHeld>, conversation: Option<&Conversation>) -> Vec<u32> {
    let Some(from) = conversation.filter(|of| of.carried).map(|of| of.from) else {
        return vec![];
    };
    let earlier = last.filter(|last| last.n == from);
    let earlier = earlier.map(|last| last.carries.clone()).unwrap_or_default();
    std::iter::once(from).chain(earlier).collect()
}

/// The starts whose conversation a resume of `start` goes on with: none
/// where `conversation` says that the resume carries none.
pub(crate) fn resumed(start: &StartHeld, conversation: Option<&Conversation>) -> Vec<u32> {
    match conversation {
        Some(of) if !of.carried => vec![],
        _ => start.carries.clone(),
    }
}

/// Records that the agent of the start `n` of `stage` has each amendment of
/// `ids`, by `by`, at `now`: once for a run.
pub(crate) fn received(
    held: &mut HeldState,
    (stage, n): (&str, u32),
    ids: &[String],
    by: AmendmentBy,
    now: Seconds,
) {
    for of in &mut held.amendments {
        let has = |receipt: &AmendmentReceipt| receipt.stage == stage && receipt.start == n;
        if ids.contains(&of.amendment.id) && !of.receipts.iter().any(has) {
            of.receipts.push(AmendmentReceipt {
                stage: stage.to_string(),
                start: n,
                by,
                at: now,
            });
        }
    }
}

/// The first amendment of `held` that no agent has.
pub(crate) fn unreceived(held: &HeldState) -> Option<&AmendmentHeld> {
    held.amendments.iter().find(|of| of.receipts.is_empty())
}

/// The index of the session that a retry took up again after the run's end,
/// while the run stands over.
fn taken_up(held: &HeldState) -> Option<usize> {
    let chart = held.chart.as_ref().filter(|chart| chart.over)?;
    let name = chart.again.as_ref()?;
    held.stages.iter().position(|stage| stage.name == *name)
}

fn delivered(stage: &StageHeld) -> bool {
    matches!(stage.state, StageState::Delivered | StageState::Finished)
}

/// Whether the session at `index` is the one taken up again after the run's
/// end, so that it works though its entry is over.
pub(crate) fn works_again(held: &HeldState, index: usize) -> bool {
    taken_up(held) == Some(index)
}

/// Whether the place's work may not end or go to the merge queue by itself
/// now: an amendment of it reached no agent, or the session taken up again
/// for one has not delivered.
pub(crate) fn holds_the_end(held: &HeldState) -> bool {
    unreceived(held).is_some() || taken_up(held).is_some_and(|at| !delivered(&held.stages[at]))
}

/// The newest stage of `held` that ran an agent, by its last start.
pub(crate) fn newest_agents(held: &HeldState) -> Option<usize> {
    let ran = held.stages.iter().enumerate().filter_map(|(index, stage)| {
        let start = stage.start.as_ref().filter(|start| !start.command)?;
        Some((start.started_at, index))
    });
    ran.max().map(|(_, index)| index)
}

/// Whether the kind's stages are done, so that nothing of it starts an agent
/// by itself: the last stage delivered, or the statechart's run is over with
/// no decision standing and no session taken up again at work.
fn stages_done(held: &HeldState) -> bool {
    if let Some(chart) = &held.chart {
        return chart.over
            && chart.decisions.is_empty()
            && taken_up(held).is_none_or(|at| delivered(&held.stages[at]));
    }
    held.current.is_some_and(|current| {
        crate::elaborations::next_stage(held, current).is_none() && delivered(&held.stages[current])
    })
}

/// What the place waits on its caller for where its work is done but for an
/// amendment that no agent has, and no agent is left to take it: the retry
/// of the newest stage that ran one. None while the merge queue has the
/// work, while an agent runs, and where the kind goes on by itself.
pub(crate) fn owed(held: &HeldState) -> Option<WaitingOn> {
    let of = unreceived(held)?;
    // A stage is delivered by the write that reads its agent ended, whose
    // exit an event says after the wait.
    let runs = |(at, _): (usize, &StartHeld)| !delivered(&held.stages[at]);
    if held.phase != Phase::Live
        || held.live_starts().any(runs)
        || queued(held)
        || !stages_done(held)
    {
        return None;
    }
    let id = &of.amendment.id;
    let index = newest_agents(held);
    let stage = index.map(|index| held.stages[index].name.clone());
    let ended = index.and_then(|index| held.stages[index].since);
    let words = match &stage {
        Some(stage) => format!(
            "no agent has the amendment {id}: flume retry {} --stage {stage} gives it to one",
            held.place.id
        ),
        None => format!("no agent has the amendment {id}, and no stage of the place ran one"),
    };
    Some(WaitingOn {
        act: if stage.is_some() {
            Act::Retry
        } else {
            Act::Drop
        },
        stage,
        why: Waits::Amendment,
        since: Some(ended.map_or(of.kept_at, |ended| ended.max(of.kept_at))),
        words: Some(words),
        open_until: None,
        closed: None,
        cut_off_by: None,
    })
}

/// Why the submission of `held` is not made for its caller: an amendment of
/// it reached no agent, or the session taken up again for one has not
/// delivered. None where neither holds it.
pub(crate) fn refuses_submission(held: &HeldState) -> Option<String> {
    let place = &held.place.id;
    let Some(of) = unreceived(held) else {
        let stage = &held.stages[taken_up(held)?];
        return (!delivered(stage)).then(|| {
            format!(
                "the place {place} is not submitted before {}, started again for an amendment, delivers",
                stage.name
            )
        });
    };
    let id = &of.amendment.id;
    let then = match newest_agents(held) {
        Some(index) => format!(
            ": flume retry {place} --stage {} gives it to one, and the place is submitted once that delivers",
            held.stages[index].name
        ),
        None => String::new(),
    };
    Some(format!(
        "the place {place} is not submitted while no agent has the amendment {id}{then}"
    ))
}

/// Who has one amendment of a place, as status gives it beside the amendment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmendmentStatus {
    pub amendment_id: String,
    pub kept_at: Seconds,
    /// Whether the work was in the merge queue as it was kept.
    pub queued: bool,
    /// Each agent that has it, in the order that they got it.
    pub agents: Vec<AmendedAgent>,
    /// What it waits for where no agent has it and the work is not over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits_for: Option<AwaitedBy>,
}

/// An agent that has an amendment: its stage and its run there, how it got
/// the amendment and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmendedAgent {
    pub stage: String,
    pub run: u32,
    pub by: AmendmentBy,
    pub at: Seconds,
}

/// What an amendment that no agent has waits for
/// (each-wait-names-whom-or-what-it-waits-on).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AwaitedBy {
    /// The confirm of an agent that runs.
    Confirm,
    /// The agent that starts next, whose prompt holds it.
    NextAgent,
    /// The resume of the stage that hibernates.
    Resume,
    /// The answer that the stage waits on, which ends with it.
    Answer,
    /// The merge queue, which has the work and can land it without this.
    MergeQueue,
    /// The caller's retry of a stage.
    Retry,
}

impl AwaitedBy {
    /// The wait in words, as a line of status ends with it.
    pub fn words(&self) -> &'static str {
        match self {
            AwaitedBy::Confirm => "it waits for the running agent's confirm",
            AwaitedBy::NextAgent => "the next agent gets it in its prompt",
            AwaitedBy::Resume => "it waits for the resume of the stage that hibernates",
            AwaitedBy::Answer => "it goes with the answer that the stage waits on",
            AwaitedBy::MergeQueue => "the work is in the merge queue and can land without it",
            AwaitedBy::Retry => "it waits for the caller's retry of a stage",
        }
    }
}

/// Who has each amendment of `held`, in the order kept.
pub(crate) fn statuses(held: &HeldState) -> Vec<AmendmentStatus> {
    let of = |of: &AmendmentHeld| AmendmentStatus {
        amendment_id: of.amendment.id.clone(),
        kept_at: of.kept_at,
        queued: of.queued,
        agents: of
            .receipts
            .iter()
            .map(|receipt| AmendedAgent {
                stage: receipt.stage.clone(),
                run: receipt.start,
                by: receipt.by,
                at: receipt.at,
            })
            .collect(),
        waits_for: of.receipts.is_empty().then(|| awaited(held)).flatten(),
    };
    held.amendments.iter().map(of).collect()
}

/// What an amendment that no agent of `held` has waits for; none once the
/// work is over.
fn awaited(held: &HeldState) -> Option<AwaitedBy> {
    if !matches!(held.phase, Phase::Making { .. } | Phase::Live) {
        return None;
    }
    if queued(held) {
        return Some(AwaitedBy::MergeQueue);
    }
    if waits_on_answer(held).is_some() {
        return Some(AwaitedBy::Answer);
    }
    let took_its_prompt =
        |(_, start): (usize, &StartHeld)| !start.command && start.prompt.received_at.is_some();
    if held.live_starts().any(took_its_prompt) {
        return Some(AwaitedBy::Confirm);
    }
    let sleeps = |stage: &StageHeld| stage.state == StageState::Hibernating;
    if held.stages.iter().any(sleeps) {
        return Some(AwaitedBy::Resume);
    }
    let retried = crate::status::waiting_on(held, None).filter(|of| of.act == Act::Retry);
    Some(match retried {
        Some(_) => AwaitedBy::Retry,
        None => AwaitedBy::NextAgent,
    })
}

/// The run that an amendment's message is for, as the message's key names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ForRun {
    /// The amendment, by its id.
    pub amendment: String,
    /// The index of the run's stage in the place.
    pub index: usize,
    /// The start's number.
    pub start: u32,
}

impl ForRun {
    /// The key of the message at `address`, the same however often it is
    /// recorded.
    fn key(&self, address: &str) -> String {
        let ForRun {
            amendment,
            index,
            start,
        } = self;
        message_key(address, &format!("amendment-{amendment}-{index}-{start}"))
    }

    /// The start of `held` that the message is for, while it is its stage's.
    pub(crate) fn start<'a>(&self, held: &'a HeldState) -> Option<&'a StartHeld> {
        let start = held.stages.get(self.index)?.start.as_ref()?;
        (start.n == self.start).then_some(start)
    }
}

/// The run that the message under `key` gives an amendment to; none for any
/// other delivery.
pub(crate) fn of_message(key: &str) -> Option<ForRun> {
    let (_, token) = key.strip_prefix("message/")?.rsplit_once('/')?;
    let mut parts = token.strip_prefix("amendment-")?.split('-');
    let (amendment, index, start) = (parts.next()?, parts.next()?, parts.next()?);
    Some(ForRun {
        amendment: amendment.to_string(),
        index: index.parse().ok()?,
        start: start.parse().ok()?,
    })
}

/// Whether the running agent of `start`, of the stage of `held` at `index`,
/// takes a message of an amendment now: it received its prompt and works or
/// has just delivered, and nothing hands it an answer or puts it to sleep.
fn takes_a_message(held: &HeldState, index: usize, start: &StartHeld, now: Seconds) -> bool {
    let at_work = matches!(
        held.stages[index].state,
        StageState::Begun | StageState::Stuck | StageState::Delivered | StageState::Repeating
    );
    at_work
        && !start.command
        && start.prompt.received_at.is_some()
        && start.handing.is_none_or(|until| now >= until)
        && crate::chart::works(held, index)
        && !hibernation_claimed(held, index)
}

/// Each run that has an amendment by its agent's confirm, with when it
/// confirmed. A confirm made after the run's agent ended is another agent's.
#[derive(Clone, Debug)]
pub(crate) struct Confirmed {
    pub run: ForRun,
    pub at: Seconds,
}

impl Confirmed {
    fn holds(&self, start: &StartHeld) -> bool {
        let ended = start.observed.as_ref().filter(|_| start.exited());
        ended.is_none_or(|ended| self.at <= ended.at)
    }
}

/// The agents that `confirmed` names have the amendments, by a message.
#[derive(Clone, Debug)]
pub(crate) struct AmendmentsConfirmed {
    pub confirmed: Vec<Confirmed>,
}

impl Decides for AmendmentsConfirmed {
    /// Whether any was recorded.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let was = held.amendments.clone();
        for Confirmed { run, .. } in &self.confirmed {
            if run.start(held).is_none() {
                continue;
            }
            let stage = held.stages[run.index].name.clone();
            let ids = std::slice::from_ref(&run.amendment);
            received(held, (&stage, run.start), ids, AmendmentBy::Message, now);
        }
        match held.amendments == was {
            true => Step::Keep(false),
            false => Step::Write(true),
        }
    }
}

impl Engine {
    /// Records which agents of the place `id` have an amendment since they
    /// confirmed its message, and then the messages that its running agent
    /// lacks. Each step repeats to nothing, so a stop between any two of them
    /// loses none (every-act-of-flume-is-safe-to-repeat).
    pub(crate) fn settle_amendments(&self, id: &PlaceId) {
        let read = || self.store.read(id).map(|read| read.state);
        let Some(held) = read().filter(|held| !held.amendments.is_empty()) else {
            return;
        };
        let Some(address) = Self::address_of(&held) else {
            return;
        };
        self.receive_confirmed(&held, &address);
        if let Some(held) = read() {
            self.record_amendments(&held, &address);
        }
    }

    /// Records each receipt by a message that the agent of `held` at
    /// `address` confirmed. A confirm covers each delivery before it, so one
    /// confirm can give an agent several.
    fn receive_confirmed(&self, held: &HeldState, address: &str) {
        let owing = self.owing();
        let confirmed = owing.in_order().filter_map(|delivery| {
            let run = of_message(&delivery.key)?;
            let mut confirmed = delivery.confirmed.iter();
            let confirmed = confirmed.find(|confirmed| confirmed.recipient == address)?;
            let of = Confirmed {
                run,
                at: confirmed.at,
            };
            let start = of.run.start(held)?;
            let lacks = lacked_by(held, start);
            let lacked = lacks
                .iter()
                .any(|lacks| lacks.amendment.id == of.run.amendment);
            (lacked && of.holds(start)).then_some(of)
        });
        let confirmed: Vec<Confirmed> = confirmed.collect();
        if !confirmed.is_empty() {
            self.ask(&held.place.id, AmendmentsConfirmed { confirmed });
        }
    }

    /// The receipts of what the agent at `address` confirmed just now.
    pub(crate) fn confirmed_at(&self, address: &str) {
        if place_of(address).is_none() {
            return;
        }
        if let Some(held) = self.place_at(address) {
            if !held.amendments.is_empty() {
                self.receive_confirmed(&held, address);
            }
        }
    }

    /// Records one message at `address` for each amendment that a running
    /// agent of `held` lacks, in their order. Several agents share the
    /// address and a confirm names none, so the messages of one run stand at
    /// a time, those of the next once it confirmed or ended. None is recorded
    /// while the place waits on an answer, whose words end with what the
    /// agent lacks
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice,
    /// a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
    fn record_amendments(&self, held: &HeldState, address: &str) {
        if held.phase != Phase::Live || waits_on_answer(held).is_some() {
            return;
        }
        let now = self.host.now();
        let takes: Vec<(usize, &StartHeld)> = held
            .live_starts()
            .filter(|(index, start)| takes_a_message(held, *index, start, now))
            .filter(|(_, start)| !lacked_by(held, start).is_empty())
            .collect();
        let stands = self.told_run(held, address);
        let run = takes
            .iter()
            .find(|(index, _)| Some(*index) == stands)
            .or(takes.first().filter(|_| stands.is_none()));
        let Some((index, start)) = run else {
            return;
        };
        let stage = &held.stages[*index].name;
        for of in lacked_by(held, start) {
            let run = ForRun {
                amendment: of.amendment.id.clone(),
                index: *index,
                start: start.n,
            };
            let words = format!(
                "the words of this unit changed: the amendment {} is for the session {stage}, start {}",
                run.amendment, run.start
            );
            if let Err(why) = self.record_under(run.key(address), address, Some(FLUME), &words) {
                self.log(&why);
                return;
            }
        }
    }

    /// The index of the stage whose running agent the amendments' messages at
    /// `address` stand for, of those that no agent confirmed; none where none
    /// stands for an agent that runs.
    pub(crate) fn told_run(&self, held: &HeldState, address: &str) -> Option<usize> {
        if held.amendments.is_empty() {
            return None;
        }
        let owing = self.owing();
        let standing = unconfirmed(&owing, address);
        let mut runs = standing.iter().filter_map(|of| of_message(&of.key));
        let live = |run: &ForRun| run.start(held).is_some_and(|start| !start.exited());
        runs.find(live).map(|run| run.index)
    }

    /// Whether the delivered and quiet agent of `start` is kept for now to
    /// confirm an amendment that it lacks: for `limit`, its stage's quiet
    /// limit, after the amendment's message at the longest. It is the best
    /// agent to change the work that it made, and one that is ended as it is
    /// told of an amendment gets none
    /// (a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows,
    /// which this departs from by that bounded wait alone).
    pub(crate) fn awaits_confirm(
        &self,
        held: &HeldState,
        index: usize,
        start: &StartHeld,
        limit: Seconds,
    ) -> bool {
        let now = self.host.now();
        let lacked = lacked_by(held, start);
        if lacked.is_empty() || !takes_a_message(held, index, start, now) {
            return false;
        }
        let address = Self::address_of(held).unwrap_or_default();
        let owing = self.owing();
        lacked.iter().any(|of| {
            let run = ForRun {
                amendment: of.amendment.id.clone(),
                index,
                start: start.n,
            };
            let message = owing.deliveries.get(&run.key(&address));
            let from = message.map_or(of.kept_at, |message| message.recorded_at);
            now < from.saturating_add(limit)
        })
    }

    /// The words of the message under `key` at `address` as its inbox gives
    /// them: an amendment whole, from the place's own state, since a delivery
    /// can hold less than an amendment does; any other message's `words`.
    pub(crate) fn whole_words(&self, address: &str, key: &str, words: String) -> String {
        let Some(run) = of_message(key) else {
            return words;
        };
        let held = self.place_where(|held| Self::address_of(held).as_deref() == Some(address));
        let kept = held.iter().flat_map(|held| &held.amendments);
        let mut kept = kept.map(|of| &of.amendment);
        match kept.find(|of| of.id == run.amendment) {
            Some(of) => format!("{words}\n\n{}\n\n{ANSWERS_NOTHING}", amendment_text(of)),
            None => words,
        }
    }

    /// Who has each amendment that the place keeps, in the order kept; none
    /// for a place that the host does not hold.
    pub fn amendments_of(&self, place: &PlaceId) -> Vec<AmendmentStatus> {
        let read = self.store.read(place);
        read.map(|read| statuses(&read.state)).unwrap_or_default()
    }

    /// Keeps `amendment` with the place whose id in the store of `drive` is
    /// `store_id`, as [`Engine::amend`] does. For a place that this computer
    /// holds no more it answers what the drive's store says: kept where the
    /// store keeps that id with the place, and landed or ended only where the
    /// store shows that end.
    pub fn amend_in_drive(
        &self,
        drive: &str,
        store_id: &str,
        amendment: &Amendment,
    ) -> Result<AmendedPlace, Unanswered> {
        let every = self.every_held();
        let held = every.iter().find(|held| {
            crate::drive::drive_of(&held.place) == drive
                && crate::drive::store_id(held.trace.as_ref()).as_deref() == Some(store_id)
        });
        if let Some(held) = held {
            let place = held.place.id.clone();
            match self.amend(&place, amendment) {
                // It went since it was read.
                Err(Unanswered::NoPlace(_)) => {}
                told => {
                    let amended = told?;
                    let kept = matches!(amended.answer, AmendmentAnswer::Kept { .. });
                    return Ok(AmendedPlace {
                        place: kept.then_some(place),
                        amended,
                    });
                }
            }
        }
        let amended = self.amended_in_store(drive, store_id, &amendment.id)?;
        Ok(AmendedPlace {
            place: None,
            amended,
        })
    }

    /// The answer to the amendment `id` of the place `store_id`, which this
    /// computer does not hold, from what the store of `drive` says of it. A
    /// place whose work goes on has none, since it runs elsewhere. A place
    /// that the store does not know has none either: this computer's copy of
    /// the store can be behind.
    fn amended_in_store(
        &self,
        drive: &str,
        store_id: &str,
        id: &str,
    ) -> Result<Amended, Unanswered> {
        let over = |reason: WorkEnded, why: String| Amended {
            answer: AmendmentAnswer::Refused { reason },
            why: Some(why),
        };
        let facts = self.drives.store(drive).place(store_id);
        let Some(facts) = facts.map_err(Unanswered::Fault)? else {
            return Err(Unanswered::NoPlace(format!(
                "this computer's copy of the store of the drive {drive} does not know the place {store_id}, and can be behind"
            )));
        };
        if facts.amendments.iter().any(|of| of.id == id) {
            let stored = self.store.stored(drive, store_id);
            let stored = stored.map_err(Unanswered::Fault)?;
            let kept = stored.iter().flat_map(|held| &held.amendments);
            let mut kept = kept.filter(|of| of.amendment.id == id);
            return match kept.next() {
                Some(of) => Ok(Amended::kept(of.queued)),
                None => Err(Unanswered::Fault(format!(
                    "the place {store_id} does not read from the store of the drive {drive}"
                ))),
            };
        }
        match facts.ended {
            Some(ended) if ended.outcome == "landed" => {
                let why = format!("the work of the place {store_id} landed");
                Ok(over(WorkEnded::Landed, why))
            }
            Some(_) => {
                let why = format!("the work of the place {store_id} ended");
                Ok(over(WorkEnded::Ended, why))
            }
            None => Err(Unanswered::NoPlace(format!(
                "the work of the place {store_id} goes on, and this computer does not hold it"
            ))),
        }
    }

    /// Keeps `amendment` with the place, for flume's command and for the
    /// cloud alike, and gives the published answer. An id that the place
    /// holds writes nothing and gets the answer that it got. A fault of the
    /// computer is no answer: it is given apart, and the same amendment
    /// later can be kept
    /// (every-act-of-flume-is-safe-to-repeat,
    /// no-tool-repeats-a-secret-or-a-private-name).
    pub fn amend(&self, place: &PlaceId, amendment: &Amendment) -> Result<Amended, Unanswered> {
        let read = match self.store.read_or_why(place) {
            Ok(Some(read)) => read,
            Ok(None) => return Err(Unanswered::NoPlace(self.no_place(place))),
            Err(why) => return Err(Unanswered::Fault(why)),
        };
        let known = self.known_words(&read.state);
        let unfit = unfit(amendment, &known).or_else(|| {
            let why = past_its_form(amendment)?;
            Some((NotKept::Other, format!("it is not in its form: {why}")))
        });
        let asked = self.ask_or_why(
            place,
            Amend {
                amendment: amendment.clone(),
                unfit,
            },
        );
        let drive = crate::drive::drive_of(&read.state.place);
        let answer = asked.map_err(|why| {
            Unanswered::Fault(format!(
                "the store of the drive {drive} did not take the amendment, an event of version {AMENDED} of flume's store, and nothing of it was kept: {why}"
            ))
        })?;
        let answer = answer.ok_or_else(|| Unanswered::NoPlace(self.no_place(place)))?;
        if let (AmendmentAnswer::NotKept { .. }, Some(why)) = (answer.answer, &answer.why) {
            self.log(&format!(
                "the place {place} does not keep the amendment {}: {why}",
                id_in_form(&amendment.id)
            ));
        }
        if matches!(answer.answer, AmendmentAnswer::Kept { .. }) {
            self.settle_amendments(place);
            if self.attended() {
                self.settle_place(place);
            }
        }
        Ok(answer)
    }
}

#[cfg(test)]
#[path = "tests/amendments.rs"]
mod tests;
