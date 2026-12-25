//! What a caller, an agent or a member asks of a place, and what becomes of
//! the answers, moves and controls that they gave.

use crate::acts::{keyed, start_under};
use crate::answer_takes::{mark_sent, same_take, take_words};
use crate::chart::{decision_at, unapplied};
use crate::hibernate::hibernating;
use crate::launch::and_list;
use crate::live_controls::{place_named, recorded};
use crate::machine::decide::{family, Decides, Step};
use crate::machine::state::{priority_set, stream_set};
use crate::question_moves::{claim, record_move, take_move, MemberMove};
use crate::start::Starts;
use flume_seams::*;
use std::collections::BTreeMap;

family!(Requests:
    SetPriority,
    MoveToStream,
    ControlLetGo,
    MoveClaimed,
    MoveTaken,
    MoveRecordChanged,
    SessionStopped,
    HibernatedStopped,
    RetryTaken,
    ReadinessRead,
    StageRetried,
    DecisionAnswered,
    StoppedShort,
    AnswerClaimed,
    ClaimLetGo,
    HandingMarked,
    WordsSent,
    HandingEnded,
    TakeSettled,
    TakeLetGo,
    SessionAnswered,
    SessionLetGo,
    SessionEnded,
    LeftInPane,
    KeptForEnds,
    StillPending,
    DeliveriesOwed,
    WorktreeGone,
    TidyKept,
    RolesUnwoken,
);

/// The refusal of a place whose work is over.
fn over(held: &HeldState) -> String {
    format!("the work of the place {} is over", held.place.id)
}

/// Puts the place at `priority`, by its caller or by the live control
/// `control`, which is done once however often it comes
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[derive(Clone, Debug)]
pub(crate) struct SetPriority {
    pub priority: i64,
    pub control: Option<String>,
}

impl Decides for SetPriority {
    /// What the asker reads of it, or why it was refused.
    type Told = Result<String, String>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        if held.phase != Phase::Live {
            return Step::Keep(Err(over(held)));
        }
        let (priority, control) = (self.priority, self.control.as_deref());
        let name = place_named(held);
        if let Some(record) = control.and_then(|id| recorded(held, id)) {
            return Step::Keep(Ok(record.words.clone()));
        }
        if held.priority == priority {
            return Step::Keep(Ok(match control {
                Some(_) => format!(
                    "the place {name}'s priority stood at {priority} already, so nothing changed"
                ),
                None => String::new(),
            }));
        }
        held.priority = priority;
        held.priority_from = PriorityHeld {
            from: match control {
                Some(_) => PriorityFrom::Control,
                None => PriorityFrom::Caller,
            },
            control: control.map(str::to_string),
        };
        let words = priority_set(&name, priority);
        if let Some(id) = control {
            held.done_controls.push(ControlDone {
                id: id.to_string(),
                words: words.clone(),
            });
        }
        Step::Write(Ok(words))
    }
}

/// Moves the place to `stream` by the live control `control`, which is done
/// once however often it comes
/// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents,
/// flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
#[derive(Clone, Debug)]
pub(crate) struct MoveToStream {
    pub stream: String,
    pub control: String,
    /// The stream as the host takes it for the place's drive, or why the
    /// host takes it not.
    pub taken: Result<StreamHeld, String>,
}

impl Decides for MoveToStream {
    /// What the asker reads of it, or why it was refused.
    type Told = Result<String, String>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        if held.phase != Phase::Live {
            return Step::Keep(Err(over(held)));
        }
        if let Some(record) = recorded(held, &self.control) {
            return Step::Keep(Ok(record.words.clone()));
        }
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
        let words = stream_set(&name, stream, &from);
        held.done_controls.push(ControlDone {
            id: self.control.clone(),
            words: words.clone(),
        });
        Step::Write(Ok(words))
    }
}

/// Flume's store holds the answer of the live control `id`, so the place's
/// record of it goes.
#[derive(Clone, Debug)]
pub(crate) struct ControlLetGo {
    pub id: String,
}

impl Decides for ControlLetGo {
    /// Whether the place holds no record of a control or a move any more,
    /// and its phase; none where it held no record of this one.
    type Told = Option<(bool, Phase)>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        if recorded(held, &self.id).is_none() {
            return Step::Keep(None);
        }
        held.done_controls.retain(|done| done.id != self.id);
        Step::Write(Some((
            held.done_controls.is_empty() && held.done_moves.is_empty(),
            held.phase.clone(),
        )))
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

/// Changes the record of the member's move `id`: its words set to `words`,
/// or, with none, the record let go of.
#[derive(Clone, Debug)]
pub(crate) struct MoveRecordChanged {
    pub id: String,
    pub words: Option<Option<String>>,
}

impl Decides for MoveRecordChanged {
    /// Whether the place holds no record of a move any more, and its phase;
    /// none where nothing changed.
    type Told = Option<(bool, Phase)>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        let before = held.done_moves.clone();
        match &self.words {
            Some(words) => {
                for done in held.done_moves.iter_mut().filter(|done| done.id == self.id) {
                    done.words.clone_from(words);
                }
            }
            None => held.done_moves.retain(|done| done.id != self.id),
        }
        if held.done_moves == before {
            return Step::Keep(None);
        }
        Step::Write(Some((held.done_moves.is_empty(), held.phase.clone())))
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
            if let Some(start) = stage.start.as_mut() {
                start.hibernated = None;
            }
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
                if let Some(start) = stage.start.as_mut() {
                    start.hibernated = None;
                }
                Step::Write(true)
            }
            _ => Step::Keep(false),
        }
    }
}

/// A retry is taken, its agents ended: what the stage's fresh agent is
/// given is kept with the stage, and the answer it carries is recorded on
/// the stop-short that it answers.
#[derive(Clone, Debug)]
pub(crate) struct RetryTaken {
    pub made: Option<MemberMove>,
    /// The index of the stage retried; none for the submission.
    pub stage: Option<usize>,
    pub untaken: Option<Untaken>,
    /// The answer, with the key of the stop-short that it answers.
    pub answer: Option<(EndKey, AnswerHeld)>,
}

impl Decides for RetryTaken {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        take_move(held, self.made.as_ref());
        if let Some(index) = self.stage {
            held.stages[index].untaken.clone_from(&self.untaken);
            // The stages after a simple kind's run again from nothing,
            // so what they were sent back with is over.
            if held.chart.is_none() {
                for stage in held.stages.iter_mut().skip(index + 1) {
                    stage.sent_back = None;
                    stage.untaken = None;
                }
            }
            // The retry replaces the run that holds the place: a wait for
            // room ends in this write, before the fresh run starts or
            // waits again, its words and its carry gone with it, so the
            // retry's words reach the fresh run alone. A simple kind's
            // place ends its one wait, whichever stage's; a statechart
            // place the session's own, its other sessions running as their
            // join says (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
            let chart = held.chart.is_some();
            for (at, stage) in held.stages.iter_mut().enumerate() {
                if !chart || at == index {
                    crate::start::end_wait(stage);
                }
            }
        }
        if let Some((key, answer)) = &self.answer {
            if let Some(end) = held
                .ends
                .iter_mut()
                .find(|end| end.answer.is_none() && end.of.end_key() == *key)
            {
                end.answer = Some(answer.clone());
                end.claim = None;
            }
        }
        Step::Write(())
    }
}

/// A retry made the place ready again, and its stage waits on readiness
/// where `waits`
/// (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
#[derive(Clone, Debug)]
pub(crate) struct ReadinessRead {
    /// The stage's index.
    pub stage: usize,
    pub readiness: Readiness,
    pub waits: bool,
}

impl Decides for ReadinessRead {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.readiness = self.readiness.clone();
        if self.waits {
            held.stages[self.stage].state = StageState::WaitingOnReadiness;
        }
        Step::Write(())
    }
}

/// The stage at `stage` is about to run again, and what followed its last
/// run is over.
#[derive(Clone, Debug)]
pub(crate) struct StageRetried {
    /// The stage's index.
    pub stage: usize,
    /// The wait for room of a conversation's start that carries its lost
    /// conversation, or that waits beside the agent left in its last
    /// start's pane; none for any other start.
    pub wait: Option<RoomWait>,
}

impl Decides for StageRetried {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let index = self.stage;
        match &self.wait {
            Some(wait) => {
                let stage = &mut held.stages[index];
                stage.state = StageState::WaitingForRoom;
                stage.room = Some(wait.clone());
                held.current = Some(index);
            }
            // Any other retry's start carries no conversation, though
            // the stage waits after an agent stopped at its account's
            // usage limit.
            None => {
                if let Some(room) = held.stages[index].room.as_mut() {
                    room.carry = None;
                }
            }
        }
        // A statechart place's sessions stand side by side, and its run
        // decides its submission
        // (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
        if held.chart.is_none() {
            for stage in held.stages.iter_mut().skip(index + 1) {
                stage.state = StageState::NotReached;
                stage.made_from = None;
            }
            held.submission.due = false;
            // A submit cut off is over with the head it was asked at:
            // the stages' next delivery is submitted anew.
            held.submission.cut_off = false;
            held.submission.waiting = None;
            // A held landing's wait ends with the retry: the submission
            // after the stages withdraws the held one.
            held.submission.landing_refused = false;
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
    /// When the answer was given, before the place's agents were ended for
    /// it.
    pub at: Seconds,
    pub made: Option<MemberMove>,
}

impl Decides for DecisionAnswered {
    /// Why it was refused; none where the answer is taken.
    type Told = Option<String>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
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
    pub words: String,
    pub kind: StopKind,
    pub addressee: Option<String>,
    pub made: Vec<Made>,
    pub group: Option<GroupHeld>,
    /// Until when the agent is kept open for its answer; none where it is
    /// not kept open.
    pub open_until: Option<Seconds>,
}

impl Decides for StoppedShort {
    /// Whether the stage ran and so ended short.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(false);
        };
        let stage = &mut held.stages[index];
        if !stage.state.running() {
            return Step::Keep(false);
        }
        if let (Some(record), Some(start)) = (&self.receipt, stage.start.as_mut()) {
            if start.prompt.received_at.is_none() {
                crate::deliver::received_now(start, Some(record), now);
            }
        }
        // The agent stops short on words that it read.
        stage.untaken = None;
        stage.state = StageState::EndedShort;
        stage.end = Some(StageEnd {
            words: Some(self.words.clone()),
            needs: Some(self.kind),
            addressee: self.addressee.clone(),
            made: self.made.clone(),
            group: self.group.clone().map(Box::new),
            open_until: self.open_until,
            ..StageEnd::default()
        });
        Step::Write(true)
    }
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
            return Step::Keep(Err(format!(
                "the place {place} holds no stop-short {key}"
            )));
        };
        if let Some(other) = end.claim.as_ref().filter(|other| now < other.until) {
            return Step::Keep(Err(format!(
                "an answer to the stop-short {key} of the place {place} is being taken, {}: an answer is taken once, and nothing was typed",
                take_words(other)
            )));
        }
        end.claim = Some(self.claim.clone());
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

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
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
            kept.carry_on(held, answer, ask.clone());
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
        act: take.act.unwrap_or(Act::Retry),
        at: take.at,
        session: Some(Handed {
            sent_at: sent,
            received_at: read_at,
        }),
        by: take.by.clone(),
        key: take.key.clone(),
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
}

impl Decides for SessionAnswered {
    /// Whether the answer is recorded, the stage not having moved on.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if !self
            .kept
            .carry_on(held, self.answer.clone(), self.ask.clone())
        {
            return Step::Keep(false);
        }
        take_move(held, self.made.as_ref());
        Step::Write(true)
    }
}

/// The agent `kept` is kept open no more, by `by`
/// (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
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
        if end.closed.is_some() {
            return Step::Keep(false);
        }
        end.closed = Some(SessionClosed {
            at: now,
            by: self.by,
            ended_at: None,
            left_in_pane: self.left_in_pane,
        });
        Step::Write(true)
    }
}

/// The agent `kept`, let go before, ended. Where its close reads
/// hibernated, its start hibernates from now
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
            start.first_quiet = None;
            start.past_limit = false;
            if hibernated && start.hibernated.is_none() {
                start.hibernated = Some(HibernationHeld {
                    since: now,
                    why: HibernatedBy::KeptOpen,
                    account: start.account.as_ref().map(|account| account.name.clone()),
                });
            }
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
        };
        Step::Write(())
    }
}

/// The tidy keeps the place, whose work is over, for `why`
/// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
#[derive(Clone, Debug)]
pub(crate) struct TidyKept {
    pub why: Kept,
}

impl Decides for TidyKept {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if let Phase::Over { kept, .. } = &mut held.phase {
            *kept = Some(self.why.clone());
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
