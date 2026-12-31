//! Hibernating a stage
//! (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume):
//! an act of its own beside the stage's state machine, taken only for a
//! stage whose kind hibernates it. Its agent is ended once it is quiet,
//! or, at its caller's forced word, working, through the terminal its
//! start opened it in, and its session is kept: the start reads not live,
//! so its room and its account are free, and records since when it
//! hibernated, why and the account it ran under. A running stage then
//! reads hibernating, its end none, neither ended nor moved on; a stage
//! ended short whose agent was kept open for its answer stays ended
//! short, waiting on its answer, its close recorded hibernated. Nothing
//! counts a start, a retry or a going back.
//!
//! One step, used by a settle and by the caller's act: the hibernation is
//! claimed on the start in one compare-and-set write before the agent is
//! closed, so two settles at once close it once and record it once; the
//! agent is then closed, a close the terminal refuses a failed end and
//! the claim let go; and the start is then read not live in one more
//! write. A claim a settle finds standing on a live start, its close or
//! its last write not made, is carried on by that settle once the agent
//! is quiet, so every step is safe to repeat
//! (every-act-of-flume-is-safe-to-repeat).
//!
//! A resume (a-resume-goes-on-with-the-hibernating-stages-own-session):
//! its caller's `flume resume`, a message, the answer the hibernated
//! agent waits on, or anything unread at the address of the place's agent,
//! a role's or its own, reached by the address's wake or by a settle that
//! would tell it, puts the stage waiting for room to carry the
//! hibernated start's conversation, as a lost conversation's retry does,
//! with the resume's words, and starts it: one fresh agent under an
//! identity of its own, carrying the session where its profile can, on
//! the account the hibernated agent ran under while it is usable, and
//! afresh otherwise.

use crate::acts::{asked, waited_key, Answering, Taking};
use crate::chart::{first_at, is_at};
use crate::deliveries::{read_by, unconfirmed};
use crate::machine::asks::runs::{
    HibernatedAnswer, HibernationClaimed, HibernationEnded, HibernationLetGo, ResumeWaits,
    Resuming, RoundWaited, TurnEnded,
};
use crate::machine::closing::not_ended;
use crate::message::is_message_key;
use crate::open_sessions::{last_question, waits_on_answer};
use crate::start::{Start, StartReason};
use crate::talk_round::{elaborates, sleeps};
use crate::{Answer, Engine, ANSWER_BOUND};
use flume_seams::*;
use serde::{Deserialize, Serialize};

/// The file of a place's own folder that holds its [`ResumeKept`]
/// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
const RESUME: &str = "resume.json";

/// The last start of a place that was to go on with a session, kept so that a
/// retry goes on with it where that start was refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ResumeKept {
    /// The start whose session it goes on with.
    pub start: Identity,
    pub cause: CarryCause,
    /// The words that it was to be given; none for one of a message alone,
    /// which waits at its agent's address.
    pub words: Option<String>,
    /// Whether the caller was told that the session of this talk does not go
    /// on. The next retry tries it once more, since its account can be usable
    /// again, and starts the talk anew where it still does not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub told: bool,
}

/// What a hibernate of a place's current stage finds: the stage's index
/// and its live start, or why it is refused.
struct Due {
    index: usize,
    start: StartHeld,
}

impl Engine {
    /// The caller's hibernate of the place's current stage: taken for a
    /// stage whose kind hibernates it, or the talk of an open elaboration,
    /// with a live agent, running or kept
    /// open for its answer, its agent ended once quiet, one not quiet
    /// only when `force`; refused, naming the place, for a stage whose
    /// kind does not hibernate it and for a place with no live agent, and
    /// naming the agent where it is not quiet, or the message where one
    /// is being handed to it, and the caller did not force it. The place
    /// is then settled, so a stage waiting for the room it freed starts.
    pub fn hibernate(&self, place: &PlaceId, force: bool) -> Answer {
        self.settle_attended();
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        if held.phase != Phase::Live {
            return Answer::refused(format!("the work of the place {place} is over"));
        }
        let index = held.current.unwrap_or(0);
        let declared = (index < held.stages.len()).then(|| held.declared(index));
        if !declared.is_some_and(|_| sleeps(&held, index)) {
            let stage = declared.map_or("", |stage| stage.name.as_str());
            return Answer::refused(format!(
                "the place {place}'s kind {} does not hibernate its stage {stage} (212)",
                held.place.kind.name
            ));
        }
        let due = match due(&held, place) {
            Ok(due) => due,
            Err(reason) => return Answer::refused(reason),
        };
        match self.hibernate_start(place, &due, HibernatedBy::Caller, force) {
            Ok(_) => {
                self.settle_place(place);
                self.acted(Act::Hibernate, place)
            }
            Err(reason) => Answer::refused(reason),
        }
    }

    /// The caller's resume of the place's hibernating stage, with flume's
    /// words that its session resumes and what ran in it then has stopped
    /// as its prompt's words; one whose agent hibernated waiting on its
    /// answer is woken with its question, which stays open under the same
    /// key, and with nobody's answer
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them);
    /// refused, naming the place, where nothing of it hibernates.
    pub fn resume(&self, place: &PlaceId) -> Answer {
        self.settle_attended();
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        let nothing = || {
            Answer::refused(format!(
                "nothing of the place {place} hibernates, so there is nothing to resume (213)"
            ))
        };
        let index = hibernating(&held).or(held.current).unwrap_or(0);
        match self.resume_asleep(&held, index, Resuming::Any) {
            Some(Ok(())) => self.acted(Act::Resume, place),
            Some(Err(reason)) => Answer::refused(reason),
            None => nothing(),
        }
    }

    /// Resumes the stage at `index` of `held` at its caller's word, where it
    /// sleeps, or where its agent sleeps on its question, which stays open: it
    /// goes on only with its answer. `with` is recorded in the same write. None
    /// where nothing of the stage sleeps.
    pub(crate) fn resume_asleep(
        &self,
        held: &HeldState,
        index: usize,
        with: Resuming,
    ) -> Option<Result<(), String>> {
        let stage = held.stages.get(index)?;
        let words = if held.phase == Phase::Live && stage.state == StageState::Hibernating {
            StartReason::Woken.words()
        } else if hibernated_waiting(held) == Some(index) {
            let question = stage.end.as_ref().and_then(|end| end.words.as_deref());
            woken_asking(question.unwrap_or_default())
        } else {
            return None;
        };
        let place = &held.place.id;
        Some(self.resume_stage(place, index, ResumedBy::Caller, Some(words), with))
    }

    /// The answer `words` to the stop-short the place's stage at `index`
    /// waits on, whose agent hibernated and was ended: claimed on its
    /// stop-short, its key checked as `answering` names it, then, in the
    /// one write that puts the stage waiting to resume its session with
    /// the question then the answer as its words, recorded on the
    /// stop-short with `act`, who gave it, its key and when, the start's
    /// count of answers raised and its last ask moved to the answer's.
    pub(crate) fn answer_hibernated(
        &self,
        place: &PlaceId,
        index: usize,
        words: &str,
        act: Act,
        answering: &Answering,
    ) -> Answer {
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        let Some(key) = waited_key(&held) else {
            return Answer::refused(format!("the place {place} waits on no answer"));
        };
        let stage = &held.stages[index];
        let question = stage
            .end
            .as_ref()
            .and_then(|end| end.words.clone())
            .unwrap_or_default();
        let taking = Taking {
            words,
            act,
            handed: false,
            asks: true,
            amendments: vec![],
        };
        let claimed = match self.claim_answer(place, &key, answering, ANSWER_BOUND, &taking) {
            Ok(claimed) => claimed,
            Err(reason) => return Answer::refused(reason),
        };
        // The answer's ask, which the resumed start counts from
        // (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
        let ask = claimed
            .ask()
            .cloned()
            .unwrap_or_else(|| self.ask_now(&held, index));
        let answer = AnswerHeld {
            words: words.to_string(),
            answers: answering.answers.clone(),
            act,
            at: self.host.now(),
            session: None,
            by: answering.by.clone(),
            key: answering.key.clone(),
            typed: None,
        };
        let of = crate::talk_round::answer_words(&key);
        let recorded = HibernatedAnswer {
            key,
            answer,
            made: answering.made.clone(),
            ask,
            question: question.clone(),
        };
        let told = crate::acts::given_words(&held, &recorded.key, act, words);
        let resume = match act {
            Act::Message => Engine::resume_told,
            _ => Engine::resume_stage,
        };
        let resumed = self.telling(&held, &of, &asked(&question, &told), |words| {
            let with = Resuming::Answered(Box::new(recorded));
            let words = Some(words.to_string());
            resume(self, place, index, ResumedBy::Answer, words, with)
        });
        match resumed {
            Ok(()) if act == Act::Message => self.message_status(place),
            Ok(()) => self.acted(act, place),
            Err(reason) => Answer::refused(reason),
        }
    }

    /// Puts the hibernated stage at `index` waiting for room to carry its
    /// start's conversation, resumed by `by`, with `words` as the
    /// resume's prompt's words, none for a resume by a message or a
    /// delivery, whose prompt is what is unread at its agent's address as
    /// its start claims it, and starts
    /// it; why not where the terminal did not open it or its prompt or
    /// settings refused it. What `with` records, an answer on the
    /// stop-short it answers or the round that sent the stage back, is
    /// written in the same write, which is not made where it records
    /// nothing.
    pub(crate) fn resume_stage(
        &self,
        place: &PlaceId,
        index: usize,
        by: ResumedBy,
        words: Option<String>,
        with: Resuming,
    ) -> Result<(), String> {
        self.wait_to_resume(place, index, by, words.clone(), with)?;
        match self.start_stage(place, index, words) {
            Start::Opened(_) | Start::Held(_) | Start::NeverBegun(_) | Start::WaitingForRoom => {
                Ok(())
            }
            Start::Refused(part) => Err(format!(
                "the resumed stage's prompt asks for {}, which has nothing to fill it",
                part.name()
            )),
            Start::Holds(words) => Err(words),
            Start::NotOpened(reason) => {
                Err(format!("the terminal did not open the agent: {reason}"))
            }
            Start::Unanswered(words) => Err(words),
            Start::Unrecorded(reason)
            | Start::Lapsed(reason)
            | Start::Stopping(reason)
            | Start::Over(reason) => Err(reason),
            Start::Unresolved(reason) => Err(reason),
            Start::NoPlace => Err(self.no_place(place)),
        }
    }

    /// [`Engine::resume_stage`] for a message. While flume host keeps watch, it
    /// ends once the stage waits for room, and flume host starts it as it
    /// starts each that waits, since a start can stand on the claim store
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    pub(crate) fn resume_told(
        &self,
        place: &PlaceId,
        index: usize,
        by: ResumedBy,
        words: Option<String>,
        with: Resuming,
    ) -> Result<(), String> {
        match self.attended() {
            true => self.resume_stage(place, index, by, words, with),
            false => self.wait_to_resume(place, index, by, words, with),
        }
    }

    /// The first step of [`Engine::resume_stage`]: the stage waits for room.
    fn wait_to_resume(
        &self,
        place: &PlaceId,
        index: usize,
        by: ResumedBy,
        words: Option<String>,
        with: Resuming,
    ) -> Result<(), String> {
        // The hibernated agent's exit its watch heard is written first: a
        // stage resumes only once its agent's exit is recorded
        // (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
        self.record(place);
        self.keep_resume(
            place,
            index,
            CarryCause::Hibernated,
            words.as_deref(),
            false,
        )?;
        let room = self.host.room();
        let order = self.queue().next_order();
        let woken = self.ask_or_why(
            place,
            ResumeWaits {
                index,
                by,
                order,
                words: words.clone(),
                with,
            },
        );
        drop(room);
        if !woken?.unwrap_or(false) {
            return Err(format!(
                "the place {place} moved before its hibernating stage was resumed"
            ));
        }
        Ok(())
    }

    /// Keeps in the place's own folder that the stage at `index` goes on in the
    /// session of its last start, for `cause` and with `words`, before that is
    /// asked, so a start that is then refused loses neither; and whether its
    /// caller was `told` before that the session does not go on.
    pub(crate) fn keep_resume(
        &self,
        place: &PlaceId,
        index: usize,
        cause: CarryCause,
        words: Option<&str>,
        told: bool,
    ) -> Result<(), String> {
        let read = self.store.read(place);
        let start = read.and_then(|read| read.state.stages.get(index)?.start.clone());
        let Some(start) = start else {
            return Ok(());
        };
        let kept = ResumeKept {
            start: start.identity,
            cause,
            words: words.map(Into::into),
            told,
        };
        self.write_resume(place, &kept)
    }

    /// Writes `kept` in the own folder of `place`.
    pub(crate) fn write_resume(&self, place: &PlaceId, kept: &ResumeKept) -> Result<(), String> {
        let text = serde_json::to_string(kept).map_err(|why| why.to_string())?;
        let path = format!("{}/{RESUME}", self.store.folder(place));
        self.store.write_file(place, &path, &text)
    }

    /// What [`Engine::keep_resume`] kept of the place, none where it kept
    /// nothing.
    pub(crate) fn resume_kept(&self, place: &PlaceId) -> Option<ResumeKept> {
        let path = format!("{}/{RESUME}", self.store.folder(place));
        let text = self.store.read_file(place, &path)?;
        serde_json::from_str(&text).ok()
    }

    /// The resume of the stage at `index` of `held` that was refused, whose
    /// session its next retry goes on with; none for a stage that is not
    /// refused, or whose last start was no resume's. So is one that an earlier
    /// retry has wait for room, to go on with a session that slept or that did
    /// not go on before.
    pub(crate) fn refused_resume(&self, held: &HeldState, index: usize) -> Option<ResumeKept> {
        let stage = &held.stages[index];
        let start = stage.start.as_ref()?;
        let carry = stage.room.as_ref().and_then(|room| room.carry.as_ref());
        // A resume names who resumed it, and a retry of one names nobody.
        let retried = stage.state == StageState::WaitingForRoom
            && carry.is_some_and(|carry| carry.carry && carry.resumed_by.is_none());
        if !(retried || stage.state == StageState::Refused) || !start.exited() {
            return None;
        }
        let kept = self.resume_kept(&held.place.id)?;
        let goes_on = !retried || kept.told || kept.cause == CarryCause::Hibernated;
        (goes_on && kept.start == start.identity).then_some(kept)
    }

    /// The session that a retry of the stage at `index` of `held` goes on with,
    /// where flume ended it short since its agent gave no answer to the
    /// person's notes: the words are those notes again.
    pub(crate) fn unanswered_resume(&self, held: &HeldState, index: usize) -> Option<ResumeKept> {
        let stage = &held.stages[index];
        let start = stage.start.as_ref().filter(|start| start.exited())?;
        let ended = stage.end.as_ref().is_some_and(crate::round::gave_no_answer);
        if stage.state != StageState::EndedShort || !ended {
            return None;
        }
        Some(ResumeKept {
            start: start.identity.clone(),
            cause: CarryCause::Hibernated,
            words: self.notes_owed(held),
            told: false,
        })
    }

    /// Lets go of what [`Engine::keep_resume`] kept of the place: its stage
    /// starts afresh.
    pub(crate) fn forget_resume(&self, place: &PlaceId) -> Result<(), String> {
        let path = format!("{}/{RESUME}", self.store.folder(place));
        match self.store.read_file(place, &path) {
            Some(text) if !text.is_empty() => self.store.write_file(place, &path, ""),
            _ => Ok(()),
        }
    }

    /// The resume by a delivery of the place whose agent has `address`, a
    /// role's or its own, where its current stage hibernates and anything
    /// is unread at the address: the stage put waiting for room with no
    /// words of its own, carrying its conversation as any resume does, and
    /// started, its start claiming what is unread as its prompt; the place
    /// resumed, none where nothing was. A stage ended short whose agent
    /// hibernated while it was kept open waits on its answer alone, whose
    /// resume carries what is unread after it. The talk of an open elaboration
    /// is woken so too, its question still open
    /// (an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime).
    pub(crate) fn resume_by_delivery(&self, address: &str) -> Option<PlaceId> {
        // A message of an amendment resumes nothing: it goes with the resume
        // that comes for another reason
        // (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
        if !self.batch_pending(address) {
            return None;
        }
        let held = self.place_at(address)?;
        let id = held.place.id.clone();
        let resumed = match hibernating(&held) {
            Some(index) => {
                let by = ResumedBy::Delivery;
                self.resume_stage(&id, index, by, None, Resuming::Hibernating)
            }
            None => {
                let (index, words) = asleep_asking(&held)?;
                let by = ResumedBy::Delivery;
                self.resume_stage(&id, index, by, Some(words), Resuming::Any)
            }
        };
        match resumed {
            Ok(()) => Some(id),
            Err(why) => {
                self.log(&format!(
                    "the place of {address} was not resumed by its delivery: {why}"
                ));
                None
            }
        }
    }

    /// Hibernates the place's current stage, as a settle does, for `why`:
    /// its agent ended once quiet, or working where `force`; true where
    /// this call recorded the hibernation, false where another had or the
    /// place moved on; refused where the agent is not quiet and not
    /// forced, a message is being handed to it, the terminal did not end
    /// it, or the store refused a write of it, whose words flume's log holds
    /// too, since a settle waits on no answer
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub(crate) fn hibernate_stage(
        &self,
        id: &PlaceId,
        why: HibernatedBy,
        force: bool,
    ) -> Result<bool, String> {
        let Some(read) = self.store.read(id) else {
            return Ok(false);
        };
        match due(&read.state, id) {
            Ok(due) => self.hibernate_start(id, &due, why, force),
            Err(_) => Ok(false),
        }
    }

    /// Settles the place as its agent's own quiet starts a settle: a
    /// running conversation whose kind hibernates it has its quiet
    /// started again first, since a turn ended then that no settle need
    /// have read; and where a notice stands at its agent's address, the
    /// turn's end is kept, so a repeat may reach the agent in its next turn
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    pub fn settle_on_quiet(&self, place: &PlaceId) -> Answer {
        if let Some((address, _)) = self.address_here(Some(place)) {
            self.turn_ended(&address);
        }
        self.ask(place, TurnEnded);
        self.settle(Some(place))
    }

    /// The key of what holds off a hibernation of the place `held` at its
    /// agent's address: anything it has not read, and any message it has
    /// not confirmed; none where neither waits
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    pub(crate) fn waits_at(&self, held: &HeldState) -> Option<String> {
        let address = Self::address_of(held)?;
        let owing = self.owing();
        unconfirmed(&owing, &address)
            .into_iter()
            .find(|delivery| is_message_key(&delivery.key) || read_by(delivery, &address).is_none())
            .map(|delivery| delivery.key.clone())
    }

    /// The step itself for the start `due` holds: claimed, closed, then
    /// its agent's exit recorded.
    fn hibernate_start(
        &self,
        id: &PlaceId,
        due: &Due,
        why: HibernatedBy,
        force: bool,
    ) -> Result<bool, String> {
        let identity = due.start.identity.clone();
        let now = self.host.now();
        if let Some(until) = due.start.handing.filter(|until| now < *until && !force) {
            return Err(format!(
                "an answer is being handed to the agent {identity}, until {until} at the latest; ask again once it ends, or forced to hibernate it"
            ));
        }
        // An agent has yet to act on what waits at its address. One kept
        // open for its answer is excepted: it is told of nothing and takes
        // its answer alone, so it cannot confirm a message before it ends,
        // and the stage's next session is given what waits
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        if let Some(key) = self
            .store
            .read(id)
            .filter(|read| !force && waits_on_answer(&read.state).is_none())
            .and_then(|read| self.waits_at(&read.state))
        {
            return Err(format!(
                "the agent {identity} has not confirmed {key}, which waits at its address; ask again once it has, or forced to hibernate it"
            ));
        }
        let reading = self.read_agent(id, &due.start);
        let stopped = reading.state == AgentState::Stopped;
        if !stopped && !reading.quiet() && !force {
            return Err(format!(
                "the agent {identity} is not quiet; ask again forced to hibernate it"
            ));
        }
        if !stopped && !self.agent_on(&due.start).still_ends() {
            return Err(format!("the agent {identity} is not quiet now"));
        }
        let claimed = self
            .ask_or_why(
                id,
                HibernationClaimed {
                    index: due.index,
                    identity,
                    why,
                },
            )
            .inspect_err(|why| self.log(why))?
            .unwrap_or(false);
        if !claimed {
            return Ok(false);
        }
        self.end_hibernated(id, due, !stopped)
    }

    /// Where the stage at `index`, which proposes, would end, its start
    /// `start`'s agent hibernates in place of its end, whatever its kind
    /// says of hibernating, and the stage waits on the person's round on
    /// its place's origin, its session kept. For a start whose agent lives
    /// it is the same claim on the start as any hibernation, recording the
    /// stage's round in the same write; then the agent closed where `close`
    /// says it still runs, and its exit recorded, the stage hibernating
    /// with no end. A start whose agent exited, a conversation lost or
    /// hibernated idle that its caller finishes, or a stage that stands still
    /// while its round ended, is recorded hibernating by
    /// its round, with its exit, in that one write. The round's `began` is when the
    /// start that proposed began, the last resume's start for a resumed
    /// session, `since` now, and the round it last took is kept
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
    /// a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
    /// True when it changed something; or why the agent did not end or the
    /// store refused a write of it, the store's words in flume's log too.
    pub(crate) fn wait_on_round(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        close: bool,
    ) -> Result<bool, String> {
        self.wait_on_round_from(id, index, start, close, crate::round::began(start))
    }

    /// [`Engine::wait_on_round`], the round's `began` as given:
    /// [`crate::round::CUT_OFF`] where the stage's agent was lost before it
    /// came to the stage's end.
    pub(crate) fn wait_on_round_from(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        close: bool,
        began: Seconds,
    ) -> Result<bool, String> {
        let identity = start.identity.clone();
        let observation = self.observe(id, start, crate::Look::Life);
        let live = !observation.exited();
        if live && close && !self.agent_on(start).still_ends() {
            return Err(format!("the agent {identity} is not quiet now"));
        }
        let claimed = self
            .ask_or_why(
                id,
                RoundWaited {
                    index,
                    identity: identity.clone(),
                    observation,
                    began,
                },
            )
            .inspect_err(|why| self.log(why))?
            .unwrap_or(false);
        if !claimed {
            return Ok(false);
        }
        // The exit written with the round drops the start's watch, as every
        // write of an exit does.
        if !live {
            self.forget_watch(&identity);
            return Ok(true);
        }
        let due = Due {
            index,
            start: start.clone(),
        };
        self.end_hibernated(id, &due, close)
    }

    /// Ends the agent of the start `due` holds, whose hibernation is
    /// claimed, where `close` says it still runs, and records its exit once
    /// its watch heard it, the stage then hibernating; until it hears it,
    /// the claim stands and a settle carries it on. A close the terminal
    /// refuses is a failed end, and lets go of the claim.
    fn end_hibernated(&self, id: &PlaceId, due: &Due, close: bool) -> Result<bool, String> {
        let identity = &due.start.identity;
        if close {
            if let Closed::Refused { reason } = self.agent_on(&due.start).close() {
                self.ask(
                    id,
                    HibernationLetGo {
                        index: due.index,
                        identity: identity.clone(),
                        failure: not_ended(identity, &reason),
                    },
                );
                return Err(format!("the agent {identity} did not end: {reason}"));
            }
        }
        let observation = self.observe(id, &due.start, crate::Look::Life);
        if !observation.exited() {
            return Ok(false);
        }
        let recorded = self
            .ask_or_why(
                id,
                HibernationEnded {
                    index: due.index,
                    identity: identity.clone(),
                    observation,
                },
            )
            .map_err(|why| format!("the agent {identity} ended, which was not recorded: {why}"))
            .inspect_err(|why| self.log(why))?
            .unwrap_or(false);
        if recorded {
            self.forget_watch(identity);
        }
        Ok(recorded)
    }

    /// A settle's step for the start of the stage at `index` whose
    /// hibernation was claimed and whose agent's exit is not yet recorded:
    /// carried on once the agent is quiet or exited, never forced; true when
    /// it changed something.
    pub(crate) fn carry_hibernation_on(&self, id: &PlaceId, index: usize) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        if !hibernation_claimed(&read.state, index) {
            return false;
        }
        let Some(start) = read.state.stages[index].start.clone() else {
            return false;
        };
        let reading = self.read_agent(id, &start);
        let stopped = reading.state == AgentState::Stopped;
        if !stopped && (!reading.quiet() || !self.agent_on(&start).still_ends()) {
            return false;
        }
        self.end_hibernated(id, &Due { index, start }, !stopped)
            .unwrap_or(false)
    }
}

/// How the words that wake an agent on its open question begin.
const WOKEN_ASKING: &str = "Your session hibernated and was woken here ";

/// Whether `words` are flume's that wake an agent on its open question. No
/// start after that resume is given them again, since the question can have its
/// answer by then.
pub(crate) fn wakes_asking(words: &str) -> bool {
    words.starts_with(WOKEN_ASKING)
}

/// How the words of [`woken_told`] end.
const TOLD_LAST: &str = "Then end your turn, and wait: the answer reaches you here.";

/// How the words of [`woken_asking`] end.
const ASKING_LAST: &str =
    "If this session does not hold the work that led to the question, ask it again.";

/// What `words` hold for an agent that does not go on with the session whose
/// question is open: a retry's own words, where they follow flume's that wake
/// that session. An answer to that question never reaches the new agent, so it
/// is not told to wait for one.
pub(crate) fn without_waking(words: &str) -> Option<&str> {
    if !wakes_asking(words) {
        return Some(words);
    }
    let ends = [TOLD_LAST, ASKING_LAST]
        .into_iter()
        .filter_map(|last| Some(words.find(last)? + last.len()));
    let rest = words[ends.min()?..].trim_start_matches('\n');
    (!rest.is_empty()).then_some(rest)
}

/// Whether the stage at `index` is on its way back to its own session with the
/// question `key` still open, from its wait for room until its agent has begun.
/// The question takes no move meanwhile, and takes each again after.
pub(crate) fn wakes_on(held: &HeldState, index: usize, key: &str) -> bool {
    let stage = &held.stages[index];
    let opens = matches!(stage.state, StageState::Starting | StageState::Started);
    let resumed = |start: &StartHeld| !start.exited() && !start.resumes.is_empty();
    let under_way = resume_waits(held, index) || opens && stage.start.as_ref().is_some_and(resumed);
    let open = || held.phase == Phase::Live && is_at(held, index);
    under_way && open() && still_asked(held, index).is_some_and(|of| of.to_string() == key)
}

/// The key of the question that the start of the stage at `index` asked and
/// that takes its answer once its agent runs; none where it has none.
pub(crate) fn still_asked(held: &HeldState, index: usize) -> Option<EndKey> {
    let end = last_question(held, index)?;
    let key = end.of.end_key();
    let start = held.stages[index].start.as_ref()?;
    let same = matches!(&key, EndKey::Stage { start: n, answered, .. }
        if *n == start.n && *answered == start.answered);
    same.then_some(key)
}

/// The talk of an open elaboration that `held` is at, where its agent sleeps on
/// its question, with the words that wake it while the question stays open.
pub(crate) fn asleep_asking(held: &HeldState) -> Option<(usize, String)> {
    let index = hibernated_waiting(held).filter(|index| elaborates(held, *index))?;
    let end = held.stages[index].end.as_ref()?;
    Some((index, woken_told(end.words.as_deref().unwrap_or_default())))
}

/// The words that wake an agent for a message, whose `question` nobody answered
/// yet.
fn woken_told(question: &str) -> String {
    format!(
        "{WOKEN_ASKING}for the messages below. Your question is still open, and nobody has answered it: {question}\n\nA message is no answer to it. Read the messages, and do what they ask where that needs no answer to your question. Where they change what you ask, ask it again, which takes the place of the open question. {TOLD_LAST}"
    )
}

/// The words that wake an agent whose `question` nobody answered yet.
fn woken_asking(question: &str) -> String {
    format!(
        "{WOKEN_ASKING}so that a person can talk to you. Your question is still open, and nobody has answered it: {question}\n\nDo no work on your stage before it is answered. End your turn now, and wait: what a person types here comes with the ways to take it, and an answer that they give elsewhere reaches you here. {ASKING_LAST}"
    )
}

/// The index of the stage that the place is at which hibernates.
pub(crate) fn hibernating(held: &HeldState) -> Option<usize> {
    let hibernates =
        |held: &HeldState, index: usize| held.stages[index].state == StageState::Hibernating;
    first_at(held, hibernates).filter(|_| held.phase == Phase::Live)
}

/// The index of the place's current stage where it waits on its answer
/// and its agent kept open for it hibernated and was ended, so its answer
/// resumes its session.
pub(crate) fn hibernated_waiting(held: &HeldState) -> Option<usize> {
    waits_on_answer(held)?;
    let index = held.current?;
    let stage = &held.stages[index];
    let closed = stage.end.as_ref()?.closed?;
    let ended = stage.start.as_ref().is_some_and(StartHeld::exited);
    (closed.by == ClosedBy::Hibernated && closed.ended_at.is_some() && ended).then_some(index)
}

/// Whether the resume of the stage at `index` stands and waits for room.
pub(crate) fn resume_waits(held: &HeldState, index: usize) -> bool {
    let stage = &held.stages[index];
    let carry = stage.room.as_ref().and_then(|room| room.carry.as_ref());
    stage.state == StageState::WaitingForRoom
        && carry.is_some_and(|carry| carry.carry && carry.cause == CarryCause::Hibernated)
}

/// Whether the place is at the stage at `index`, and its start's
/// hibernation is claimed and its end not yet recorded, which a settle
/// carries on: its stage not yet hibernating, or, kept open for its answer,
/// its close not yet ended.
pub(crate) fn hibernation_claimed(held: &HeldState, index: usize) -> bool {
    let claimed = |stage: &StageHeld| {
        let start = stage.start.as_ref();
        start.is_some_and(|start| start.hibernated.is_some()) && hibernation_ending(stage)
    };
    is_at(held, index) && claimed(&held.stages[index])
}

/// Whether the stage's hibernation, claimed, is still to be recorded
/// ended: the stage still runs, or, kept open for its answer, its close
/// records no end yet.
pub(crate) fn hibernation_ending(stage: &StageHeld) -> bool {
    stage.state.running()
        || (stage.state == StageState::EndedShort
            && stage
                .end
                .as_ref()
                .and_then(|end| end.closed)
                .is_some_and(|closed| closed.ended_at.is_none()))
}

/// The place's current stage and its live start where a hibernate takes
/// it: a stage whose agent runs, or one ended short whose agent is kept
/// open for its answer and not let go; otherwise why not, naming the
/// place.
fn due(held: &HeldState, place: &PlaceId) -> Result<Due, String> {
    let index = held.current.unwrap_or(0);
    let stage = &held.stages[index];
    let Some(start) = stage.start.clone().filter(|start| !start.exited()) else {
        return Err(format!("the place {place} has no live agent"));
    };
    let kept_open = stage.state == StageState::EndedShort
        && stage
            .end
            .as_ref()
            .is_some_and(|end| end.open_until.is_some() && end.closed.is_none());
    if !stage.state.running() && !kept_open {
        return Err(format!(
            "the place {place}'s stage {} is {}, and only a stage whose agent runs or is kept open for its answer hibernates (212)",
            stage.name,
            stage.state.word()
        ));
    }
    if start.hibernated.is_some() {
        return Err(format!(
            "the place {place}'s agent {} is hibernating already",
            start.identity
        ));
    }
    Ok(Due { index, start })
}
