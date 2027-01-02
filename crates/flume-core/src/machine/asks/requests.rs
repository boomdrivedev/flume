//! What a caller, an agent or a member asks of a place, and what becomes of
//! the answers, moves and controls that they gave.

use crate::acts::{keyed, start_under};
use crate::amendments::{
    queued, runs_no_units_agent, Amended, AmendmentAnswer, AmendmentsConfirmed, NotKept, WorkEnded,
};
use crate::answer_takes::{mark_sent, same_take, take_words};
use crate::chart::{decision_at, unapplied};
use crate::elaborations::PlaceClosed;
use crate::hibernate::hibernating;
use crate::launch::and_list;
use crate::live_controls::place_named;
use crate::machine::asks::runs::StageEnded;
use crate::machine::decide::{family, Decides, Step};
use crate::machine::state::{priority_set, stream_set};
use crate::machine::words::of_host;
use crate::open_sessions::{asks_still, open_question, replaced_by_an_ask};
use crate::question_moves::{answer_move, claim, record_move, take_move, taking, MemberMove};
use crate::start::Starts;
use flume_seams::*;
use std::collections::BTreeMap;

family!(Requests:
    Amend,
    AmendmentsConfirmed,
    SetPriority,
    Reprioritised,
    MoveToStream,
    ControlRefused,
    MoveClaimed,
    MoveTaken,
    MoveRefused,
    MoveAnswered,
    MergeStatusSaid,
    SessionStopped,
    HibernatedStopped,
    RetryTaken,
    ReadinessRead,
    CallerAsked,
    DecisionAnswered,
    StoppedShort,
    AnswerClaimed,
    ClaimLetGo,
    StageFinished,
    PlaceClosed,
    HandingMarked,
    WordsSent,
    HandingEnded,
    TakeSettled,
    TakeLetGo,
    SessionAnswered,
    PromptTyped,
    AnswerFound,
    SessionLetGo,
    SessionEnded,
    LeftInPane,
    KeptForEnds,
    StillPending,
    DeliveriesOwed,
    WorktreeGone,
    TidyKept,
    SetupBegins,
    RolesUnwoken,
    WithdrawBegins,
);

/// The refusal of a place whose work is over.
fn over(held: &HeldState) -> String {
    format!("the work of the place {} is over", held.place.id)
}

/// A live control of the place, with what this host's answer of it holds
/// beside what the turn decides.
#[derive(Clone, Debug)]
pub(crate) struct ControlAsked {
    pub id: String,
    /// The host's own id for the store's drive.
    pub host: Option<String>,
    /// The home folder of the host's user, which no answer names.
    pub home: Option<String>,
    pub at: String,
}

impl ControlAsked {
    pub fn answer(&self, done: bool, words: &str) -> ControlAnswerFacts {
        ControlAnswerFacts {
            done,
            words: Some(of_host(words, self.home.clone())),
            host: self.host.clone(),
            at: self.at.clone(),
        }
    }

    /// Does the control by `act` and answers it, in one turn. A control that
    /// the place holds the answer of gets that answer, and nothing is written
    /// (flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
    fn decide(
        &self,
        held: &mut HeldState,
        act: impl FnOnce(&mut HeldState) -> Step<Result<String, String>>,
    ) -> Step<ControlAnswerFacts> {
        if let Some(answer) = held.answered_controls.get(&self.id) {
            return Step::Keep(answer.clone());
        }
        let did = match held.phase {
            Phase::Live => act(held).told(),
            _ => Err(format!(
                "the work of the place {} is over",
                place_named(held)
            )),
        };
        let answer = match &did {
            Ok(words) => self.answer(true, words),
            Err(why) => self.answer(false, why),
        };
        held.answered_controls
            .insert(self.id.clone(), answer.clone());
        held.asks.push(CallerAsk::ControlAnswered {
            id: self.id.clone(),
            answer: answer.clone(),
        });
        Step::Write(answer)
    }
}

/// Keeps `amendment` with the place, in the order that they came
/// (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
#[derive(Clone, Debug)]
pub(crate) struct Amend {
    pub amendment: Amendment,
    /// Why no event may hold it, as it was read: its reason and the longer
    /// explanation, which names no value.
    pub unfit: Option<(NotKept, String)>,
}

impl Decides for Amend {
    type Told = Amended;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Amended> {
        let id = &self.amendment.id;
        // The first record of an id stands, and so does its answer.
        if let Some(of) = held.amendments.iter().find(|of| of.amendment.id == *id) {
            return Step::Keep(Amended::kept(of.queued));
        }
        let place = &held.place.id;
        match &held.phase {
            Phase::Making { .. } | Phase::Live => {}
            Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => {
                let reason = WorkEnded::of(over);
                let how = match reason {
                    WorkEnded::Landed => "landed",
                    WorkEnded::Ended => "ended",
                };
                return Step::Keep(Amended {
                    answer: AmendmentAnswer::Refused { reason },
                    why: Some(format!("the work of the place {place} {how}")),
                });
            }
        }
        if let Some(why) = runs_no_units_agent(held) {
            let why = format!("the place {place} keeps no amendment: {why}");
            return Step::Keep(Amended::not_kept(NotKept::NoAgent, why));
        }
        if let Some((reason, why)) = &self.unfit {
            return Step::Keep(Amended::not_kept(*reason, why.clone()));
        }
        if let Some(follows) = &self.amendment.follows {
            if !held.amendments.iter().any(|of| of.amendment.id == *follows) {
                let why = format!(
                    "it follows the amendment {follows}, which the place {place} does not keep"
                );
                return Step::Keep(Amended::not_kept(NotKept::Follows, why));
            }
        }
        let queued = queued(held);
        held.amendments.push(AmendmentHeld {
            amendment: self.amendment.clone(),
            kept_at: now,
            queued,
            receipts: vec![],
        });
        Step::Write(Amended::kept(queued))
    }
}

/// Puts the place at `priority`, by its caller
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug)]
pub(crate) struct SetPriority {
    pub priority: i64,
}

impl SetPriority {
    /// Sets it, for the live control `control` where one asks.
    fn set(&self, held: &mut HeldState, control: Option<&str>) -> Step<Result<String, String>> {
        let priority = self.priority;
        let name = place_named(held);
        if held.priority == priority {
            return Step::Keep(Ok(format!(
                "the place {name}'s priority stood at {priority} already, so nothing changed"
            )));
        }
        held.priority = priority;
        held.priority_from = PriorityHeld {
            from: match control {
                Some(_) => PriorityFrom::Control,
                None => PriorityFrom::Caller,
            },
            control: control.map(str::to_string),
        };
        Step::Write(Ok(priority_set(&name, priority)))
    }
}

impl Decides for SetPriority {
    /// What was done, or why it was refused.
    type Told = Result<String, String>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        if held.phase != Phase::Live {
            return Step::Keep(Err(over(held)));
        }
        self.set(held, None)
    }
}

/// A live control puts the place at `priority`, and is answered.
#[derive(Clone, Debug)]
pub(crate) struct Reprioritised {
    pub control: ControlAsked,
    pub priority: i64,
}

impl Decides for Reprioritised {
    type Told = ControlAnswerFacts;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        let priority = self.priority;
        self.control.decide(held, |held| {
            SetPriority { priority }.set(held, Some(&self.control.id))
        })
    }
}

/// A live control moves the place to `stream`, and is answered. A place that
/// runs in `stream` already is done, and one whose stream the host takes not
/// is not. The place's later agents start in the new stream, and its running
/// agent stays where it opened
/// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
#[derive(Clone, Debug)]
pub(crate) struct MoveToStream {
    pub control: ControlAsked,
    pub stream: String,
    /// The stream as the host takes it for the place's drive, or why the
    /// host takes it not.
    pub taken: Result<StreamHeld, String>,
}

impl Decides for MoveToStream {
    type Told = ControlAnswerFacts;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        self.control.decide(held, |held| {
            let stream = &self.stream;
            let name = place_named(held);
            let from = held.place.stream.name.clone();
            if from == *stream {
                return Step::Keep(Ok(format!(
                    "the place {name} ran in the stream {stream} already, so nothing changed"
                )));
            }
            match &self.taken {
                Ok(taken) => held.place.stream = taken.clone(),
                Err(why) => return Step::Keep(Err(why.clone())),
            }
            Step::Write(Ok(stream_set(&name, stream, &from)))
        })
    }
}

/// A live control whose own turn the drive's store refused, for `why`, is
/// answered not done, and nothing else changes.
#[derive(Clone, Debug)]
pub(crate) struct ControlRefused {
    pub control: ControlAsked,
    pub why: String,
}

impl Decides for ControlRefused {
    type Told = ControlAnswerFacts;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        self.control
            .decide(held, |_| Step::Keep(Err(self.why.clone())))
    }
}

/// Claims the member's move `made` before its act changes anything else,
/// only while its question takes it
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
#[derive(Clone, Debug)]
pub(crate) struct MoveClaimed {
    pub made: MemberMove,
}

impl Decides for MoveClaimed {
    /// Why it was refused; none where it is claimed.
    type Told = Option<String>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        match claim(held, Some(&self.made), false) {
            Ok(()) => Step::Write(None),
            Err(why) => Step::Keep(Some(why)),
        }
    }
}

/// A command stage's session is retried, by the member's move `made` where
/// one asked it, which the act takes.
#[derive(Clone, Debug)]
pub(crate) struct MoveTaken {
    pub made: Option<MemberMove>,
}

impl Decides for MoveTaken {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        take_move(held, self.made.as_ref());
        Step::Write(())
    }
}

/// The member's move `id`, which its act took, was refused by the act after
/// that with `words`. The answer that follows holds them.
#[derive(Clone, Debug)]
pub(crate) struct MoveRefused {
    pub id: String,
    pub words: String,
}

impl Decides for MoveRefused {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        for done in held.done_moves.iter_mut().filter(|done| done.id == self.id) {
            done.words = Some(self.words.clone());
        }
        Step::Write(())
    }
}

/// The member's move `id` is answered, in a turn of its own.
#[derive(Clone, Debug)]
pub(crate) struct MoveAnswered {
    pub id: String,
    pub answer: MoveAnswerFacts,
}

impl Decides for MoveAnswered {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        answer_move(held, &self.id, self.answer.clone());
        Step::Write(())
    }
}

/// The request `request_number` of `launch` to merge the place's branch has
/// the status `status`, said in a turn of its own. The place holds nothing of
/// it, since the store's events are the only record of a request
/// (flume-host-decides-each-places-events-in-turn).
#[derive(Clone, Debug)]
pub(crate) struct MergeStatusSaid {
    pub launch: String,
    pub request_number: i64,
    pub status: MergeStatusFacts,
}

impl Decides for MergeStatusSaid {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.asks.push(CallerAsk::MergeStatus {
            launch: self.launch.clone(),
            request_number: self.request_number,
            status: self.status.clone(),
        });
        Step::Write(())
    }
}

/// The caller's stop ended the agent `identity`. One that was kept open for
/// its answer is let go by that stop, so its exit reads as the stop's and
/// never as its own end
/// (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
#[derive(Clone, Debug)]
pub(crate) struct SessionStopped {
    pub identity: Identity,
}

impl Decides for SessionStopped {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        let Some(at) = held.index_of(&self.identity) else {
            return Step::Keep(());
        };
        let stage = &mut held.stages[at];
        match stage.end.as_mut() {
            Some(end) if stage.state == StageState::EndedShort && end.closed.is_none() => {
                end.closed = Some(SessionClosed {
                    at: now,
                    by: ClosedBy::Stopped,
                    ended_at: Some(now),
                    left_in_pane: false,
                });
                Step::Write(())
            }
            _ => Step::Keep(()),
        }
    }
}

/// Stops the place's hibernating stage, which has no agent to end: its
/// hibernation is over and the stage stopped, or, where it waits on its
/// answer and its agent's close reads hibernated, its close reads stopped.
#[derive(Clone, Debug)]
pub(crate) struct HibernatedStopped;

impl Decides for HibernatedStopped {
    /// Whether a stage hibernated.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if let Some(index) = hibernating(held) {
            let stage = &mut held.stages[index];
            stage.state = StageState::Stopped;
            stage.stop_asked();
            if let Some(start) = stage.start.as_mut() {
                start.hibernated = None;
            }
            held.asks.push(stop_of(index));
            return Step::Write(true);
        }
        let Some(index) = held.current.filter(|_| held.phase == Phase::Live) else {
            return Step::Keep(false);
        };
        let stage = &mut held.stages[index];
        if stage.state != StageState::EndedShort {
            return Step::Keep(false);
        }
        match stage.end.as_mut().and_then(|end| end.closed.as_mut()) {
            Some(closed) if closed.by == ClosedBy::Hibernated => {
                closed.by = ClosedBy::Stopped;
                stage.stop_asked();
                if let Some(start) = stage.start.as_mut() {
                    start.hibernated = None;
                }
                held.asks.push(stop_of(index));
                Step::Write(true)
            }
            _ => Step::Keep(false),
        }
    }
}

/// The caller's stop of the hibernating stage at `index`.
fn stop_of(index: usize) -> CallerAsk {
    CallerAsk::Stop {
        stage: Some(index),
        by: None,
        forced: false,
    }
}

/// What a caller asked of a live place, before anything is done for it
/// (an-act-is-done-only-after-its-event-is-committed).
#[derive(Clone, Debug)]
pub(crate) struct CallerAsked {
    pub ask: CallerAsk,
}

impl Decides for CallerAsked {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if held.phase != Phase::Live {
            return Step::Keep(());
        }
        if let CallerAsk::Stop {
            stage: Some(index), ..
        } = &self.ask
        {
            held.stages[*index].stop_asked();
        }
        held.asks.push(self.ask.clone());
        Step::Write(())
    }
}

/// A retry is taken, its agents ended: what the stage's fresh agent is
/// given is kept with the stage, and the answer it carries is recorded on
/// the stop-short that it answers. The stage is due to run again, and what
/// followed its last run is over: a settle starts it where this retry's own
/// start is refused (an-act-is-done-only-after-its-event-is-committed).
#[derive(Clone, Debug)]
pub(crate) struct RetryTaken {
    pub made: Option<MemberMove>,
    /// The key of the wait's question that the caller named, which takes the
    /// retry in the same write; none where it named none.
    pub question: Option<String>,
    /// The index of the stage retried; none for the submission.
    pub stage: Option<usize>,
    pub words: Option<String>,
    /// Who asked for it, where the caller named one.
    pub by: Option<String>,
    pub forced: bool,
    /// The answer, with the key of the stop-short that it answers.
    pub answer: Option<(EndKey, AnswerHeld)>,
    /// The wait for room of a conversation's start that carries its lost
    /// conversation, or that waits beside the agent left in its last
    /// start's pane; none for any other start.
    pub wait: Option<RoomWait>,
}

impl RetryTaken {
    /// Whether the place is set up again before the stage at `index` runs:
    /// its readiness failed, and its kind starts no stage in an unready
    /// place, or the stage is the first of one that does.
    pub fn sets_up(held: &HeldState, index: usize) -> bool {
        held.unready() || held.first_stage(index) && held.readiness.failed().is_some()
    }
}

impl Decides for RetryTaken {
    /// Whether the setup of the place begins in the same turn, for the
    /// asker to run; or why the question that the retry named takes none now.
    type Told = Result<bool, String>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        if let Some(question) = &self.question {
            // Another retry can have taken it since this one read it.
            if let Err(why) = taking(held, question, "retry") {
                return Step::Keep(Err(format!("{why}: it was answered")));
            }
        }
        let sets_up = self.stage.is_some_and(|index| Self::sets_up(held, index));
        take_move(held, self.made.as_ref());
        held.asks.push(CallerAsk::Retry {
            stage: self.stage,
            words: self.words.clone(),
            by: self.by.clone(),
            forced: self.forced,
        });
        if let Some(index) = self.stage {
            crate::acts::retry_due(held, index, self.words.clone());
            // A stage that waits on the setup waits for no room meanwhile.
            if let Some(wait) = self.wait.as_ref().filter(|_| !held.unready()) {
                let stage = &mut held.stages[index];
                stage.state = StageState::WaitingForRoom;
                // Each retry's wait is one of its own.
                stage.since = Some(now);
                stage.room = Some(wait.clone());
            }
        }
        if let Some((key, answer)) = &self.answer {
            if let Some(end) = held
                .ends
                .iter_mut()
                .find(|end| end.answer.is_none() && end.of.end_key() == *key)
            {
                answered(end, answer);
            }
        }
        if sets_up {
            held.asks.push(CallerAsk::Begins(PlaceAct::Setup));
        }
        Step::Write(Ok(sets_up))
    }
}

/// Records `answer` on `end`, given when it was claimed where a claim of it
/// stands.
pub(crate) fn answered(end: &mut EndHeld, answer: &AnswerHeld) {
    let at = end.claim.take().map_or(answer.at, |claim| claim.at);
    let mut answer = AnswerHeld {
        at,
        ..answer.clone()
    };
    // The event of an asking back holds one time, and names its question.
    if answer.asks_back() {
        answer.key = Some(end.of.end_key());
        if let Some(handed) = &mut answer.session {
            handed.sent_at = handed.received_at;
        }
    }
    end.answer = Some(answer);
}

/// The place was set up again, and its stage waits on readiness where that
/// failed and the kind starts no stage in an unready place
/// (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
#[derive(Clone, Debug)]
pub(crate) struct ReadinessRead {
    /// The stage's index.
    pub stage: usize,
    pub readiness: Readiness,
}

impl Decides for ReadinessRead {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.readiness = self.readiness.clone();
        held.asks.push(CallerAsk::Ended(PlaceAct::Setup));
        if held.phase != Phase::Live {
            // The work ended while the setup ran: how it ended is recorded,
            // and no stage goes on.
        } else if held.unready() {
            crate::start::end_wait(&mut held.stages[self.stage]);
            held.stages[self.stage].state = StageState::WaitingOnReadiness;
        } else {
            // Every session of a statechart that waited on it goes on.
            for stage in &mut held.stages {
                if stage.state == StageState::WaitingOnReadiness {
                    stage.state = StageState::NotReached;
                }
            }
        }
        Step::Write(())
    }
}

/// Answers the decision that stands at `region`, once
/// (every-act-of-flume-is-safe-to-repeat), by the member's move `made`
/// where one gave it
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
#[derive(Clone, Debug)]
pub(crate) struct DecisionAnswered {
    pub region: String,
    pub answer: String,
    pub by: String,
    /// When the answer was given, once the place's agents were ended for
    /// it.
    pub at: Seconds,
    pub made: Option<MemberMove>,
}

impl Decides for DecisionAnswered {
    /// Why it was refused; none where the answer is taken.
    type Told = Option<String>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        if held.phase != Phase::Live {
            return Step::Keep(Some(over(held)));
        }
        let made = self.made.as_ref();
        if let Err(why) = record_move(held, made) {
            return Step::Keep(Some(why));
        }
        take_move(held, made);
        let place = &held.place.id;
        let region = &self.region;
        if held.chart.is_none() {
            return Step::Keep(Some(format!(
                "the place {place}'s kind is no statechart kind, so it has no decision"
            )));
        }
        if decision_at(held, region).is_none() {
            let standing: Vec<String> = held
                .chart
                .iter()
                .flat_map(|chart| &chart.decisions)
                .map(|decision| decision.region.clone())
                .collect();
            return Step::Keep(Some(format!(
                "the region {region} of the place {place} carries no decision standing; {}",
                if standing.is_empty() {
                    "none stands".to_string()
                } else {
                    format!("one stands at {}", and_list(standing))
                }
            )));
        }
        let Some(chart) = held.chart.as_mut() else {
            return Step::Keep(None);
        };
        if let Some(taken) = unapplied(chart, region) {
            return Step::Keep(Some(format!(
                "the decision at {region} of the place {place} was answered {} by {} at {}, and the next settle applies it; an answer is taken once",
                taken.answer, taken.by, taken.at
            )));
        }
        let n = 1 + chart
            .answers
            .iter()
            .filter(|given| given.region == *region)
            .count();
        chart.answers.push(AnswerGiven {
            id: format!("{region}#{n}"),
            region: region.clone(),
            answer: self.answer.clone(),
            by: self.by.clone(),
            at: self.at,
        });
        // The act ends with this turn, so its move is answered in it.
        if let Some(made) = made {
            let answer = MoveAnswerFacts {
                done: true,
                words: None,
                host: made.host.clone(),
                at: rfc3339_of(now),
            };
            answer_move(held, &made.id, answer);
        }
        Step::Write(None)
    }
}

/// The agent `identity` stops short, saying why
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret).
#[derive(Clone, Debug)]
pub(crate) struct StoppedShort {
    pub identity: Identity,
    /// The agent's record that read its prompt received, where no settle
    /// had read it before.
    pub receipt: Option<String>,
    /// Whether its session has an inbox.
    pub inbox: bool,
    pub words: String,
    /// The question's parts, where it is asked as a set.
    pub set: Option<QuestionSet>,
    pub kind: StopKind,
    pub addressee: Option<String>,
    /// The question that its agent had open as it began to ask; none where it
    /// had none.
    pub asked_on: Option<EndKey>,
    pub made: Vec<Made>,
    pub group: Option<GroupHeld>,
    /// How long after this stop the agent is kept open for its answer; none
    /// where it is not kept open.
    pub keep_open: Option<Seconds>,
}

/// What became of an agent's stop-short.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stopped {
    /// The stage ended short on it.
    Short,
    /// It is the question that the agent has open already, which stands.
    Stands,
    /// It was refused, for this reason.
    Refused(String),
}

impl StoppedShort {
    /// Whether this is the question that `end` asked: the same reason and
    /// role, and the same words or parts as a person sees them. A set and its
    /// one text are two questions, since each is answered in its own way.
    fn same_as(&self, end: &EndHeld) -> bool {
        let EndOf::Stage { end, .. } = &end.of else {
            return false;
        };
        let same = match (&end.set, &self.set) {
            (Some(open), Some(asked)) => open.asks_the_same(asked),
            (None, None) => end.words.as_deref().map(as_seen) == Some(as_seen(&self.words)),
            _ => false,
        };
        !end.is_flumes_own()
            && same
            && end.needs == Some(self.kind)
            && end.addressee == self.addressee
    }

    /// Why this asks nothing, where it is the question that its agent had open
    /// as it began to ask, and an answer to that one is being taken at `now`,
    /// or was recorded since: the agent asked before it knew of the answer.
    fn answered_meanwhile(&self, held: &HeldState, now: Seconds) -> Option<String> {
        let key = self.asked_on.as_ref()?;
        let end = held.ends.iter().find(|end| end.of.end_key() == *key)?;
        if !self.same_as(end) {
            return None;
        }
        let why = match &end.answer {
            Some(answer) => format!(
                "your question {key} {} {} while you asked it again",
                crate::acts::ended_by(answer),
                answer.giver()
            ),
            None => being_taken(end, &held.place.id, now)?,
        };
        Some(format!(
            "{why}, so nothing was asked: what was said to it is in this session or comes to it, so go on by that and do not ask again"
        ))
    }

    /// The agent's start has read its prompt, where no settle read so before.
    fn read_prompt(&self, stage: &mut StageHeld, now: Seconds) {
        if let (Some(record), Some(start)) = (&self.receipt, stage.start.as_mut()) {
            if start.prompt.received_at.is_none() {
                super::runs::received(start, Some(record), self.inbox, now);
            }
        }
    }

    /// The agent of the stage at `index` asks its open question once more,
    /// which stays as it is, under its id. Only an agent that was let go, or
    /// that was woken and runs, is kept open for the answer anew.
    fn stands(&self, held: &mut HeldState, index: usize, now: Seconds) -> Step<Stopped> {
        let stage = &mut held.stages[index];
        let sleeps = stage
            .start
            .as_ref()
            .is_some_and(|start| start.hibernated.is_some());
        let let_go = stage.end.as_ref().is_some_and(|end| end.closed.is_some());
        let anew = let_go && !sleeps && self.keep_open.is_some();
        if !anew && !stage.state.running() {
            return Step::Keep(Stopped::Stands);
        }
        self.read_prompt(stage, now);
        stage.untaken = None;
        asks_still(held, index, now);
        Step::Write(Stopped::Stands)
    }
}

impl Decides for StoppedShort {
    type Told = Stopped;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Stopped> {
        let not_running = || {
            Step::Keep(Stopped::Refused(format!(
                "the stage of {} is not running",
                self.identity
            )))
        };
        let Some(index) = held.index_of(&self.identity) else {
            return not_running();
        };
        if let Some(why) = self.answered_meanwhile(held, now) {
            return Step::Keep(Stopped::Refused(why));
        }
        // The same question stands once, until it is answered or its agent
        // asks another (each-wait-of-a-place-on-its-caller-is-one-question).
        if open_question(held, index).is_some_and(|end| self.same_as(end)) {
            return self.stands(held, index, now);
        }
        // Another ask of the stage takes the place of its open one, under a
        // key of its own
        // (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
        let again = replaced_by_an_ask(held, index).is_some();
        if again {
            if let Err(why) = asks_another(held, index, now) {
                return Step::Keep(Stopped::Refused(why));
            }
        }
        let stage = &mut held.stages[index];
        if !again && !stage.state.running() {
            return not_running();
        }
        self.read_prompt(stage, now);
        // The agent stops short on words that it read.
        stage.untaken = None;
        stage.state = StageState::EndedShort;
        stage.end = Some(StageEnd {
            words: Some(self.words.clone()),
            set: self.set.clone(),
            needs: Some(self.kind),
            addressee: self.addressee.clone(),
            made: self.made.clone(),
            group: self.group.clone().map(Box::new),
            open_until: self.keep_open.map(|of| now.saturating_add(of)),
            ..StageEnd::default()
        });
        Step::Write(Stopped::Short)
    }
}

/// Makes the stop-short that [`replaced_by_an_ask`] gives for the stage at
/// `index` one that its agent's other question replaces: that question's key
/// counts one more, and no answer is counted. Why not, nothing changed, while
/// an answer's take on it holds or its agent is being put to sleep.
fn asks_another(held: &mut HeldState, index: usize, now: Seconds) -> Result<(), String> {
    let place = &held.place.id;
    let taking = replaced_by_an_ask(held, index).and_then(|end| being_taken(end, place, now));
    if let Some(taking) = taking {
        return Err(format!(
            "{taking}, so nothing was asked: read the answer once it comes, and ask then what it leaves open"
        ));
    }
    let start = held.stages[index].start.as_mut();
    let Some(start) = start.filter(|start| start.hibernated.is_none()) else {
        return Err(format!(
            "the agent of the stage {} is being put to sleep on its open question, so nothing was asked",
            held.stages[index].name
        ));
    };
    start.answered += 1;
    // The stage stands ended short on the new question from now on, though
    // its state is the same, and so the place waits on its caller for it.
    held.stages[index].since = Some(now);
    held.waiting = None;
    Ok(())
}

/// Claims the answer to the stop-short `key` for a command, only while the
/// place waits on it, it is unanswered and no other answer's take holds
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
#[derive(Clone, Debug)]
pub(crate) struct AnswerClaimed {
    pub key: EndKey,
    pub claim: AnswerClaim,
    /// For a base place, the count of the live places on its branch.
    pub on_branch: Option<usize>,
}

impl Decides for AnswerClaimed {
    /// Why it was refused, where it was.
    type Told = Result<(), String>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let key = &self.key;
        let place = &held.place.id;
        if let Err(reason) = keyed(held, self.on_branch, place, key, None, true) {
            return Step::Keep(Err(reason));
        }
        let Some(end) = held.ends.iter_mut().find(|end| end.of.end_key() == *key) else {
            return Step::Keep(Err(format!("the place {place} holds no stop-short {key}")));
        };
        if let Some(taking) = being_taken(end, place, now) {
            return Step::Keep(Err(format!(
                "{taking}: an answer is taken once, and nothing was typed"
            )));
        }
        end.claim = Some(self.claim.clone());
        Step::Write(Ok(()))
    }
}

/// That an answer to the stop-short `end` of `place` is being taken at
/// `now`, and by whom; none where no take of it holds.
pub(crate) fn being_taken(end: &EndHeld, place: &PlaceId, now: Seconds) -> Option<String> {
    let take = end.claim.as_ref().filter(|take| now < take.until)?;
    Some(format!(
        "an answer to the stop-short {} of the place {place} is being taken, {}",
        end.of.end_key(),
        take_words(take)
    ))
}

/// A caller finishes the stage that waits on the answer to the stop-short
/// `key`: the finish and the stage's end are one write, taken only while the
/// place waits on that stop-short, it is unanswered and no answer's take
/// holds. So of a finish and an answer at once, one alone is taken
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open,
/// a-conversation-ends-only-on-its-callers-finish).
#[derive(Clone, Debug)]
pub(crate) struct StageFinished {
    pub key: EndKey,
    pub finish: CallerAsk,
    pub ended: StageEnded,
}

impl Decides for StageFinished {
    /// Why it was refused, where it was.
    type Told = Result<(), String>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let key = &self.key;
        let place = held.place.id.clone();
        if let Err(reason) = keyed(held, None, &place, key, None, true) {
            return Step::Keep(Err(reason));
        }
        let Some(at) = held.ends.iter().position(|end| end.of.end_key() == *key) else {
            return Step::Keep(Err(format!("the place {place} holds no stop-short {key}")));
        };
        if let Some(taking) = being_taken(&held.ends[at], &place, now) {
            return Step::Keep(Err(format!("{taking}, so nothing was finished")));
        }
        // Since when its agent is quiet is this computer's own reading, whose
        // store takes its events before the drive's takes the finish. It
        // stays, so a finish that the drive's store refuses changes nothing.
        let quiet = start_under(held, &self.ended.identity).and_then(|start| start.first_quiet);
        if !self.ended.decide(held, now).told() {
            return Step::Keep(Err(format!(
                "the place {place} moved on before its stage was finished"
            )));
        }
        if let Some(start) = start_under(held, &self.ended.identity) {
            start.first_quiet = quiet;
        }
        // A take that lapsed goes with the question.
        held.ends[at].claim = None;
        held.asks.push(self.finish.clone());
        Step::Write(Ok(()))
    }
}

/// The command that wrote `claim` lets go of it, its sendings marked on it
/// or not, where it still stands.
#[derive(Clone, Debug)]
pub(crate) struct ClaimLetGo {
    pub key: EndKey,
    pub claim: AnswerClaim,
}

impl Decides for ClaimLetGo {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        match held.ends.iter_mut().find(|end| {
            end.of.end_key() == self.key
                && end
                    .claim
                    .as_ref()
                    .is_some_and(|held| same_take(held, &self.claim))
        }) {
            Some(end) => {
                end.claim = None;
                Step::Write(())
            }
            None => Step::Keep(()),
        }
    }
}

/// A message is being handed to the agent `identity`, until `until`, so no
/// settle hibernates the agent.
#[derive(Clone, Debug)]
pub(crate) struct HandingMarked {
    pub identity: Identity,
    pub until: Seconds,
}

impl Decides for HandingMarked {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        match start_under(held, &self.identity) {
            Some(start) => {
                start.handing = Some(self.until);
                Step::Write(())
            }
            None => Step::Keep(()),
        }
    }
}

/// Words are about to be sent to the agent `identity` by the command
/// `command`: its waiting starts afresh, and the command's take of the
/// stop-short's answer, where it hands one, is marked sent.
#[derive(Clone, Debug)]
pub(crate) struct WordsSent {
    pub identity: Identity,
    pub command: String,
    /// When the sending began.
    pub sent_at: Seconds,
}

impl Decides for WordsSent {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if let Some(start) = start_under(held, &self.identity) {
            start.waiting_read = None;
        }
        mark_sent(held, &self.identity, &self.command, self.sent_at);
        Step::Write(())
    }
}

/// The hand of a message to the agent `identity` ended, whatever it came
/// to, so its mark goes where it still stands as written.
#[derive(Clone, Debug)]
pub(crate) struct HandingEnded {
    pub identity: Identity,
    pub until: Seconds,
}

impl Decides for HandingEnded {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        match start_under(held, &self.identity) {
            Some(start) if start.handing == Some(self.until) => {
                start.handing = None;
                Step::Write(())
            }
            _ => Step::Keep(()),
        }
    }
}

/// What a take's words came to where they reached the agent kept open.
#[derive(Clone, Debug)]
pub(crate) struct TakenAnswer {
    /// When the words were last sent.
    pub sent: Seconds,
    /// The agent kept open, as it was read.
    pub kept: crate::open_sessions::Kept,
    /// The ask that the answer makes.
    pub ask: flume_seams::Ask,
}

/// The command of `take`, on the answer to the stop-short `key`, ended
/// before it settled the take: the take goes, and its words are recorded as
/// the answer where they reached the agent
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
#[derive(Clone, Debug)]
pub(crate) struct TakeSettled {
    pub key: EndKey,
    pub take: AnswerClaim,
    /// The index of the stage, and the agent, that the words were handed
    /// to.
    pub handed: Option<(usize, Identity)>,
    pub answer: Option<TakenAnswer>,
    /// When the agent was read for the words.
    pub read_at: Seconds,
}

impl Decides for TakeSettled {
    /// Whether the take stood as read, and was settled.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(end) = standing(held, &self.key, &self.take) else {
            return Step::Keep(false);
        };
        end.claim = None;
        if let Some((index, identity)) = &self.handed {
            if let Some(own) = held.stages[*index]
                .start
                .as_mut()
                .filter(|own| own.identity == *identity)
            {
                own.handing = None;
            }
        }
        if let Some(TakenAnswer { sent, kept, ask }) = &self.answer {
            let answer = answer_of(&self.take, *sent, self.read_at);
            if kept.carry_on(held, answer, ask.clone()) {
                kept.took(held, &self.take.amendments, now);
            }
        }
        Step::Write(true)
    }
}

/// `take`, on the answer to the stop-short `key`, is past the time that it
/// holds until, so it goes.
#[derive(Clone, Debug)]
pub(crate) struct TakeLetGo {
    pub key: EndKey,
    pub take: AnswerClaim,
}

impl Decides for TakeLetGo {
    /// Whether the take stood as read, and went.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        match standing(held, &self.key, &self.take) {
            Some(end) => {
                end.claim = None;
                Step::Write(true)
            }
            None => Step::Keep(false),
        }
    }
}

/// The end `key` of `held`, where `take` still stands on it as read.
fn standing<'a>(
    held: &'a mut HeldState,
    key: &EndKey,
    take: &AnswerClaim,
) -> Option<&'a mut EndHeld> {
    held.ends
        .iter_mut()
        .find(|end| end.of.end_key() == *key && end.claim.as_ref().is_some_and(|held| held == take))
}

/// The answer `take` gave, recorded as its giver gave it at its time, its
/// words sent at `sent` and read received at `read_at`.
fn answer_of(take: &AnswerClaim, sent: Seconds, read_at: Seconds) -> AnswerHeld {
    AnswerHeld {
        words: take.words.clone().unwrap_or_default(),
        answers: take.answers.clone(),
        act: take.act.unwrap_or(Act::Retry),
        at: take.at,
        session: Some(Handed {
            sent_at: sent,
            received_at: read_at,
        }),
        by: take.by.clone(),
        key: take.key.clone(),
        typed: None,
    }
}

/// The agent `kept` took `answer` in its session: the answer is recorded on
/// its stop-short, and the stage goes on under the same start
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open,
/// a-deliverable-counts-only-when-made-since-its-stages-last-ask).
#[derive(Clone, Debug)]
pub(crate) struct SessionAnswered {
    pub kept: crate::open_sessions::Kept,
    pub answer: AnswerHeld,
    pub ask: flume_seams::Ask,
    pub made: Option<MemberMove>,
    /// The amendments that the answer's words ended with, by their ids.
    pub amendments: Vec<String>,
}

impl Decides for SessionAnswered {
    /// Whether the answer is recorded, the stage not having moved on.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let mut answer = self.answer.clone();
        if let Some(session) = &mut answer.session {
            session.received_at = now;
        }
        if !self.kept.carry_on(held, answer, self.ask.clone()) {
            return Step::Keep(false);
        }
        self.kept.took(held, &self.amendments, now);
        take_move(held, self.made.as_ref());
        Step::Write(true)
    }
}

/// A person typed a prompt to the agent `kept`, whose question is open: the
/// time that it is kept open starts anew, `keep_open` long, and a letting go
/// for the time that passed, its agent not yet ended, stands no more
/// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them,
/// an-agent-that-needs-an-answer-is-kept-open-for-a-time).
#[derive(Clone, Debug)]
pub(crate) struct PromptTyped {
    pub kept: crate::open_sessions::Kept,
    pub keep_open: Seconds,
}

impl Decides for PromptTyped {
    /// Whether the time started anew.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let until = now.saturating_add(self.keep_open);
        // One that is being put to sleep is ended whatever is typed.
        let start = held.stages[self.kept.index].start.as_ref();
        let sleeps = start.is_some_and(|start| start.hibernated.is_some());
        let Some(end) = self.kept.end_in(held).filter(|_| !sleeps) else {
            return Step::Keep(false);
        };
        let over = |closed: &SessionClosed| {
            let timed = matches!(closed.by, ClosedBy::Time | ClosedBy::Hibernated);
            !timed || closed.ended_at.is_some() || closed.left_in_pane
        };
        if end.closed.as_ref().is_some_and(over) || end.open_until >= Some(until) {
            return Step::Keep(false);
        }
        end.open_until = Some(until);
        end.closed = None;
        Step::Write(true)
    }
}

/// The session of the agent `kept` holds `answer` to its open question `key`:
/// one that the agent recorded from words that a person typed to it, or one
/// whose posted line turned up there after the answer was refused. One write
/// takes it, only while the question is unanswered and no other answer's take
/// holds, and the stage goes on under the same start, counted from `ask`, the
/// first prompt that the answer names, or what stood when it was posted
/// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them,
/// a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
#[derive(Clone, Debug)]
pub(crate) struct AnswerFound {
    pub kept: crate::open_sessions::Kept,
    pub key: EndKey,
    pub answer: AnswerHeld,
    pub ask: flume_seams::Ask,
    /// The amendments that a posted answer's words ended with, by their ids.
    pub amendments: Vec<String>,
}

impl Decides for AnswerFound {
    /// Why it was refused, where it was.
    type Told = Result<(), String>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let index = self.kept.index;
        if let Err(why) = crate::typed::still_open(held, index, &self.key, now) {
            return Step::Keep(Err(why));
        }
        let start = held.stages[index].start.as_ref();
        if start.is_some_and(|start| start.hibernated.is_some()) {
            return Step::Keep(Err(format!(
                "the agent of the stop-short {} is being put to sleep, so its answer was not recorded: have it woken, and record the answer then",
                self.key
            )));
        }
        let mut answer = AnswerHeld {
            at: now,
            ..self.answer.clone()
        };
        if let Some(session) = &mut answer.session {
            session.received_at = now;
        }
        if !self.kept.carry_on(held, answer, self.ask.clone()) {
            return Step::Keep(Err(format!(
                "the stage moved on before the answer to the stop-short {} was recorded",
                self.key
            )));
        }
        self.kept.took(held, &self.amendments, now);
        Step::Write(Ok(()))
    }
}

/// The agent `kept` is kept open no more, by `by`: for its stage to
/// hibernate, its start is claimed for that
/// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume,
/// an-agent-that-needs-an-answer-is-kept-open-for-a-time).
#[derive(Clone, Debug)]
pub(crate) struct SessionLetGo {
    pub kept: crate::open_sessions::Kept,
    pub by: ClosedBy,
    /// Whether an agent the terminal brought back bare is left in its
    /// conversation's pane.
    pub left_in_pane: bool,
}

impl Decides for SessionLetGo {
    /// Whether this ask let it go, and none before it.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(end) = self.kept.end_in(held) else {
            return Step::Keep(false);
        };
        // A prompt that a person typed since it was read started its time
        // anew.
        let timed = matches!(self.by, ClosedBy::Time | ClosedBy::Hibernated);
        let anew = timed && end.open_until.is_some_and(|until| now < until);
        if end.closed.is_some() || anew {
            return Step::Keep(false);
        }
        end.closed = Some(SessionClosed {
            at: now,
            by: self.by,
            ended_at: None,
            left_in_pane: self.left_in_pane,
        });
        let at = held.index_of(&self.kept.start.identity);
        let start = at.and_then(|at| held.stages[at].start.as_mut());
        if let Some(start) = start.filter(|_| self.by == ClosedBy::Hibernated) {
            start.hibernated.get_or_insert(HibernationHeld {
                since: now,
                why: HibernatedBy::KeptOpen,
                account: start.account.as_ref().map(|account| account.name.clone()),
            });
        }
        Step::Write(true)
    }
}

/// The agent `kept`, let go before, ended
/// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
#[derive(Clone, Debug)]
pub(crate) struct SessionEnded {
    pub kept: crate::open_sessions::Kept,
}

impl Decides for SessionEnded {
    /// Whether this ask recorded the end, and none before it.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(index) = held.index_of(&self.kept.start.identity) else {
            return Step::Keep(false);
        };
        let Some(closed) = self
            .kept
            .end_in(held)
            .and_then(|end| end.closed.as_mut())
            .filter(|closed| closed.ended_at.is_none())
        else {
            return Step::Keep(false);
        };
        closed.ended_at = Some(now);
        let hibernated = closed.by == ClosedBy::Hibernated;
        if let Some(start) = held.stages[index].start.as_mut() {
            // It hibernates from when its agent ended.
            if let Some(of) = start.hibernated.as_mut().filter(|_| hibernated) {
                of.since = now;
            }
            start.first_quiet = None;
            start.past_limit = false;
        }
        Step::Write(true)
    }
}

/// An agent that the terminal brought back bare is left in the pane of the
/// conversation of `kept`, let go before
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[derive(Clone, Debug)]
pub(crate) struct LeftInPane {
    pub kept: crate::open_sessions::Kept,
}

impl Decides for LeftInPane {
    /// Whether this ask recorded it, and none before it.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        match self.kept.end_in(held).and_then(|end| end.closed.as_mut()) {
            Some(closed) if !closed.left_in_pane && closed.ended_at.is_none() => {
                closed.left_in_pane = true;
                Step::Write(true)
            }
            _ => Step::Keep(false),
        }
    }
}

/// The place's worktree and branch are gone, and the place is kept under
/// `id` for the ends that stand pending for `pending`, or for a member's
/// move or a live control that it records.
#[derive(Clone, Debug)]
pub(crate) struct KeptForEnds {
    pub id: PlaceId,
    pub over: Over,
    /// When the place was tidied, which `id` names.
    pub at: Seconds,
    pub pending: Vec<String>,
}

impl Decides for KeptForEnds {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        held.place.id = self.id.clone();
        // The tidy ended every hold of the place before it kept this.
        held.start_holds.clear();
        held.phase = Phase::Tidied {
            over: self.over.clone(),
            at: self.at,
            pending_for: self.pending.clone(),
        };
        // The made lines go with the place's folder, so none of them is
        // kept for its ends
        // (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
        // Its tidy ended every agent of it, so no start kept is live
        // (one-observation-says-whether-a-starts-agent-lives).
        for stage in &mut held.stages {
            if let Some(start) = stage.start.as_mut().filter(|start| !start.exited()) {
                start.observed = Some(Observed {
                    observation: Observation::Exited { exit: Exit::Ended },
                    at: now,
                });
            }
            if let Some(end) = stage.end.as_mut() {
                end.made.clear();
            }
        }
        Step::Write(())
    }
}

/// The ends of a tidied place stand pending for `pending` still.
#[derive(Clone, Debug)]
pub(crate) struct StillPending {
    pub pending: Vec<String>,
}

impl Decides for StillPending {
    /// Whether the place named other recipients before.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        match &mut held.phase {
            Phase::Tidied { pending_for, .. } if *pending_for != self.pending => {
                pending_for.clone_from(&self.pending);
                Step::Write(true)
            }
            _ => Step::Keep(false),
        }
    }
}

/// An end of the place has a delivery to record, which the write of this
/// ask commits
/// (an-ends-delivery-is-committed-with-the-write-that-records-the-end).
#[derive(Clone, Debug)]
pub(crate) struct DeliveriesOwed;

impl Decides for DeliveriesOwed {
    type Told = ();

    fn decide(&self, _: &mut HeldState, _: Seconds) -> Step<()> {
        Step::Write(())
    }
}

/// The tidy removed the worktree of the place, whose work is over, and its
/// branch and held state are still to go.
#[derive(Clone, Debug)]
pub(crate) struct WorktreeGone {
    pub over: Over,
}

impl Decides for WorktreeGone {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        held.phase = Phase::Gone {
            over: self.over.clone(),
            at: Some(now),
            stopped: None,
        };
        Step::Write(())
    }
}

/// The tidy keeps the place, whose work is over, for `why`
/// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
#[derive(Clone, Debug)]
pub(crate) struct TidyKept {
    pub why: Kept,
    /// Whether the remove ran, and was refused for it.
    pub tried: bool,
}

/// The setup of the place begins, by its event
/// (an-act-is-done-only-after-its-event-is-committed).
#[derive(Clone, Debug)]
pub(crate) struct SetupBegins;

impl Decides for SetupBegins {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.asks.push(CallerAsk::Begins(PlaceAct::Setup));
        Step::Write(())
    }
}

/// The withdrawal of what the merge queue holds of the live place, which its
/// caller drops, begins by its event
/// (an-act-is-done-only-after-its-event-is-committed).
#[derive(Clone, Debug)]
pub(crate) struct WithdrawBegins;

impl Decides for WithdrawBegins {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if held.phase != Phase::Live {
            return Step::Keep(());
        }
        held.asks.push(CallerAsk::Begins(PlaceAct::Withdraw));
        Step::Write(())
    }
}

impl Decides for TidyKept {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if let Phase::Over { kept, .. } = &mut held.phase {
            *kept = Some(self.why.clone());
            if self.tried {
                held.asks.push(CallerAsk::Ended(PlaceAct::Remove));
            }
        }
        Step::Write(())
    }
}

/// The addresses of roles that a settle could not wake, each with why
/// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
#[derive(Clone, Debug)]
pub(crate) struct RolesUnwoken {
    pub unwoken: BTreeMap<String, String>,
}

impl Decides for RolesUnwoken {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.unwoken.clone_from(&self.unwoken);
        Step::Write(())
    }
}
