//! An agent kept open for its answer
//! (an-agent-that-needs-an-answer-is-kept-open-for-a-time): a stage that
//! ended short needing an answer, its end giving the time its agent is
//! kept open until, keeps that agent live, holding its room and its
//! account. A settle reads the agent let go once its caller stopped it,
//! once it is read stopped, its watch having heard its exit, or an agent
//! the terminal brought back bare stands in its pane, once its
//! account is spent, or once its time has passed, and records when and
//! why in one write. It then ends the agent once it is quiet, never
//! forced, the stage waiting on its answer still
//! (flume-never-ends-an-agent-that-is-not-quiet-unless-forced): an agent
//! read stopped is read ended at once; one brought back bare is left in a
//! conversation's pane, sent nothing, and ended once quiet in any other
//! stage; one not quiet is left for a later settle. No process of flume's
//! waits for the time, and every step is safe to repeat
//! (every-act-of-flume-is-safe-to-repeat).
//!
//! The cause is read from the agent before the time: a caller's stop, an
//! agent ended or brought back bare, and a spent account each say more
//! than the time, and are what a later answer's retry acts on, so a
//! settle that finds the time passed and the agent ended as well records
//! the agent ended. Where the stage's kind hibernates it, its time
//! passing hibernates the agent in place of letting it go: its close
//! reads hibernated, and the write that records the agent ended records
//! the start's hibernation, why `kept_open`, its session kept for its
//! answer to resume
//! (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
//!
//! While the agent is kept open, an answer, a retry with words naming its
//! stage or a message to its place, is handed to its session as a message
//! is, the question then the answer, and recorded on the stop-short it
//! answers in the one write that carries the stage on there under the
//! same start, begun again, starting and ending no agent; one the agent
//! does not take is refused with nothing recorded, the stage waiting on
//! its answer still.

use crate::acts::{asked, Answering, Taking};
use crate::question_moves::take_move;
use crate::reading::AgentReading;
use crate::start::Starts;
use crate::{Answer, Engine, Step, MESSAGE_BOUND};
use flume_seams::*;

impl Engine {
    /// The agent of the place's current stage kept open for its answer,
    /// as `held` reads now: its stage ended short needing an answer, its
    /// time kept open not yet passed, its start's record holding no exit
    /// and no letting go recorded; none otherwise.
    pub(crate) fn kept_open(&self, held: &HeldState) -> Option<Kept> {
        self.kept_open_at(held, answer_index(held)?)
    }

    /// The agent of the stage at `index` kept open for its answer, as
    /// [`Engine::kept_open`] reads the current one: a statechart place's
    /// session among them.
    pub(crate) fn kept_open_at(&self, held: &HeldState, index: usize) -> Option<Kept> {
        let kept = Kept::at(held, Some(index))?;
        let open = kept.end.closed.is_none()
            && !kept.start.exited()
            && kept
                .end
                .open_until
                .is_some_and(|until| self.host.now() < until);
        open.then_some(kept)
    }

    /// Hands `words`, the answer to the question the agent `kept` holds
    /// open stopped short with, to its session as a message is handed,
    /// within `bound`, the question then the answer; once received, in
    /// one write, records it on the stop-short's end with `act`, when it
    /// was sent and received, and who gave it and the key it named as
    /// `answering` names them, raises its start's count of answers,
    /// carries the stage on begun under the same start, its quiet and its
    /// limit read afresh, and ends each hold on the stage, then settles
    /// the place, which reads the agent's end where a settle read its
    /// session ended once it took the answer. Refused with the message's
    /// words, nothing recorded, where the agent does not take it, or
    /// where it was let go otherwise before the write
    /// (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    pub(crate) fn answer(
        &self,
        id: &PlaceId,
        kept: &Kept,
        words: &str,
        act: Act,
        bound: Option<Seconds>,
        answering: &Answering,
    ) -> Answer {
        let at = self.host.now();
        let question = kept.end.words.clone().unwrap_or_default();
        // The answer claimed on its stop-short before anything is typed,
        // so a second answer at once finds the claim and is refused with
        // nothing typed; let go when this returns where the answer was
        // not recorded, as where the agent did not take it.
        let key = EndKey::Stage {
            stage: kept.stage.clone(),
            start: kept.start.n,
            state: StageState::EndedShort,
            answered: kept.start.answered,
        };
        let taking = Taking {
            words,
            act,
            handed: true,
            asks: true,
        };
        let claimed =
            match self.claim_answer(id, &key, answering, bound.unwrap_or(MESSAGE_BOUND), &taking) {
                Ok(claimed) => claimed,
                Err(reason) => return Answer::refused(reason),
            };
        let ask = match claimed.ask() {
            Some(ask) => ask.clone(),
            None => match self.store.read(id) {
                Some(read) => self.ask_now(&read.state, kept.index),
                None => return Answer::refused(format!("no place {id} stands on this host")),
            },
        };
        let handed = match self.hand(
            id,
            &kept.start,
            &asked(&question, words),
            bound,
            answering.by.as_deref(),
        ) {
            Ok(handed) => handed,
            Err(reason) => return Answer::refused(reason),
        };
        let answer = AnswerHeld {
            words: words.to_string(),
            act,
            at,
            session: Some(handed),
            by: answering.by.clone(),
            key: answering.key.clone(),
        };
        let recorded = self
            .update(id, |held| {
                if !kept.carry_on(held, answer.clone(), ask.clone()) {
                    return Step::Keep(false);
                }
                take_move(held, answering.made.as_ref());
                Step::Write(true)
            })
            .unwrap_or(false);
        if !recorded {
            return Answer::refused(format!(
                "the stage {} of {id} moved on before its answer was recorded",
                kept.stage
            ));
        }
        self.settle_place(id);
        self.acted(act, id)
    }

    /// The settle's step for a stage ended short needing an answer whose
    /// agent was kept open for it: the agent read let go and recorded so,
    /// then ended once quiet; true when it changed something. It reads
    /// the stage at `at`, else the current stage: a session of a
    /// statechart kind's stage among them.
    pub(crate) fn close_session(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let Some(kept) = Kept::at(&read.state, at) else {
            return false;
        };
        if kept.end.closed.is_none() && !self.let_go(id, &read.state, &kept) {
            return false;
        }
        self.end_let_go(id, at)
    }

    /// Records the agent `kept` holds open let go, where it is, in one
    /// write that takes it only while no other settle has; true when this
    /// one wrote it.
    fn let_go(&self, id: &PlaceId, held: &HeldState, kept: &Kept) -> bool {
        let start = &kept.start;
        let reading = self.read_agent(id, start);
        let hibernates = held.declared(kept.index).hibernates;
        let Some(by) = self.let_go_by(id, kept, &reading, hibernates) else {
            return false;
        };
        let conversation = held.declared(kept.index).conversation;
        let left = conversation && self.bare(id, start, &reading).is_some();
        let now = self.host.now();
        self.update(id, |held| {
            let Some(end) = kept.end_in(held) else {
                return Step::Keep(false);
            };
            if end.closed.is_some() {
                return Step::Keep(false);
            }
            end.closed = Some(SessionClosed {
                at: now,
                by,
                ended_at: None,
                left_in_pane: left,
            });
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// Why the agent `kept` holds open is let go now, as `reading` reads
    /// it, a caller's stop recording its own close: its agent ended, read
    /// exited, or not the start's, one the terminal brought back bare; its
    /// account spent, by its own
    /// record or the host's documents, an account past its pool's
    /// threshold not among them; or its time passed, which hibernates it
    /// where its stage's kind `hibernates` it. None while it is still
    /// kept open.
    fn let_go_by(
        &self,
        id: &PlaceId,
        kept: &Kept,
        reading: &AgentReading,
        hibernates: bool,
    ) -> Option<ClosedBy> {
        if reading.state == AgentState::Stopped || self.bare(id, &kept.start, reading).is_some() {
            return Some(ClosedBy::AgentEnded);
        }
        if self.account_spent(id, &kept.start) {
            return Some(ClosedBy::AccountSpent);
        }
        let open_until = kept.end.open_until?;
        let by = match hibernates {
            true => ClosedBy::Hibernated,
            false => ClosedBy::Time,
        };
        (self.host.now() >= open_until).then_some(by)
    }

    /// Whether the start's account is spent: its agent's own record shows
    /// it stopped at the account's usage limit, which is then recorded in
    /// the host's documents as a settle records it, or those documents
    /// hold it spent now, another agent of the account having reached its
    /// limit
    /// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    /// A start under no account is spent never.
    fn account_spent(&self, id: &PlaceId, start: &StartHeld) -> bool {
        let Some(account) = &start.account else {
            return false;
        };
        if let Some(agent) = self.agent(&start.program) {
            let folder = self.store.folder(id);
            if let Spent::Yes { until, words } = agent.spent(&folder, &start.identity) {
                self.record_spent(account, until, &words, start.started_at);
                return true;
            }
        }
        self.spent_now(account)
    }

    /// Ends the agent of a stage ended short whose letting go is
    /// recorded, once it is quiet, and records when; true when it changed
    /// something
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    fn end_let_go(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let Some(kept) = Kept::at(&held, at) else {
            return false;
        };
        let Some(closed) = kept.end.closed else {
            return false;
        };
        let start = &kept.start;
        if closed.ended_at.is_some() {
            return false;
        }
        let reading = self.read_agent(id, start);
        if let Some(stands) = self.bare(id, start, &reading) {
            if held.declared(kept.index).conversation {
                // An agent the terminal brought back in a conversation's
                // pane is left there, sent nothing and never ended by a
                // settle: a person may be at it
                // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
                return !closed.left_in_pane && self.left_in_pane(id, &kept);
            }
            if !reading.quiet_as(stands) {
                return false;
            }
            if let Closed::Refused { reason } = self.agent_on(start).close() {
                self.failed_end(id, &start.identity, &reason);
                return false;
            }
            return self.ended_let_go(id, &kept);
        }
        if closed.left_in_pane {
            return false;
        }
        if reading.state == AgentState::Stopped {
            return self.ended_let_go(id, &kept);
        }
        if !reading.quiet() {
            return false;
        }
        if let Closed::Refused { reason } = self.agent_on(start).close() {
            self.failed_end(id, &start.identity, &reason);
            return false;
        }
        self.ended_let_go(id, &kept)
    }

    /// What its terminal reads standing under the identity of `start`
    /// where that is not the start's agent: one a terminal brought back
    /// bare once the start's agent exited, or one with no word that it
    /// started under the start's identity or with another record than its
    /// start's; none where nothing stands or it is the start's
    /// (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it,
    /// flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn bare(
        &self,
        id: &PlaceId,
        start: &StartHeld,
        reading: &AgentReading,
    ) -> Option<AgentState> {
        let stands = self.stands(id, start);
        let other = reading.state == AgentState::Stopped
            || reading.started == Reading::No
            || reading.own_record == Reading::No;
        (stands != AgentState::Stopped && other).then_some(stands)
    }

    /// The agent `kept` holds let go, ended now, its close recording when;
    /// one whose close reads hibernated records, in the same write, its
    /// start's hibernation since now, why `kept_open`, where none is
    /// recorded; true when this write took it.
    fn ended_let_go(&self, id: &PlaceId, kept: &Kept) -> bool {
        let now = self.host.now();
        self.update(id, |held| {
            let Some(index) = held.index_of(&kept.start.identity) else {
                return Step::Keep(false);
            };
            let Some(closed) = kept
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
        })
        .unwrap_or(false)
    }

    /// The close of the agent `kept` holds records an agent the terminal
    /// brought back bare left in its conversation's pane; true when this
    /// write took it.
    fn left_in_pane(&self, id: &PlaceId, kept: &Kept) -> bool {
        self.update(id, |held| {
            match kept.end_in(held).and_then(|end| end.closed.as_mut()) {
                Some(closed) if !closed.left_in_pane && closed.ended_at.is_none() => {
                    closed.left_in_pane = true;
                    Step::Write(true)
                }
                _ => Step::Keep(false),
            }
        })
        .unwrap_or(false)
    }
}

/// The name of the place's current stage where it ended short waiting on
/// an answer: needing one, or having found work that sends the place back
/// nowhere, from a stage before the kind's last or from a last stage that
/// is its kind's own fix round.
pub(crate) fn waits_on_answer(held: &HeldState) -> Option<&str> {
    answer_index(held).map(|index| held.stages[index].name.as_str())
}

/// The index of the stage whose stop-short the place waits on an answer
/// to: a simple kind's current stage where it ended short needing one, or
/// having found work that sends the place back nowhere; a statechart
/// place's first session, in the order recorded, of a stage that works,
/// that ended short needing one, its found work its stage's end.
pub(crate) fn answer_index(held: &HeldState) -> Option<usize> {
    if held.phase != Phase::Live {
        return None;
    }
    let needs = |index: usize| {
        let stage = &held.stages[index];
        (stage.state == StageState::EndedShort)
            .then(|| stage.end.as_ref().and_then(|end| end.needs))
            .flatten()
    };
    if held.chart.is_some() {
        return (0..held.stages.len()).find(|index| {
            crate::chart::works(held, *index) && needs(*index) == Some(StopKind::NeedsAnswer)
        });
    }
    let index = held.current?;
    if held.stages[index].state != StageState::EndedShort {
        return None;
    }
    let found = needs(index) == Some(StopKind::FoundWork);
    (!found || !crate::submit::found_goes_back(held, index)).then_some(index)
}

/// When the start `start` of the stage at `index` last took an answer in
/// its session, read received, as the ends `held` records give it; none
/// where it took none.
pub(crate) fn last_answer(held: &HeldState, index: usize, start: &StartHeld) -> Option<Seconds> {
    let name = &held.stages[index].name;
    held.ends
        .iter()
        .filter(|end| matches!(&end.of, EndOf::Stage { stage, start: n, .. } if stage == name && *n == start.n))
        .filter_map(|end| end.answer.as_ref()?.session)
        .map(|handed| handed.received_at)
        .max()
}

/// The words the start `start` of the place's stage was given, each
/// answer it took in its session, the question then the answer, in order,
/// and each resume's words after them, as a fresh start flume makes on
/// its own after it carries them after flume's own words; none where it
/// was given none, took none and was resumed with none.
pub(crate) fn told(held: &HeldState, start: &StartHeld) -> Option<String> {
    let Some(index) = held.index_of(&start.identity) else {
        return start.words.clone();
    };
    let name = &held.stages[index].name;
    let answers = held.ends.iter().filter_map(|end| match &end.of {
        EndOf::Stage {
            stage,
            start: n,
            end: ended,
            ..
        } if stage == name && *n == start.n => {
            let answer = end
                .answer
                .as_ref()
                .filter(|answer| answer.session.is_some())?;
            Some(asked(
                ended.words.as_deref().unwrap_or_default(),
                &answer.words,
            ))
        }
        _ => None,
    });
    let resumed = start
        .resumes
        .iter()
        .filter_map(|resume| resume.words.clone());
    let parts: Vec<String> = start
        .words
        .clone()
        .into_iter()
        .chain(answers)
        .chain(resumed)
        .collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

/// A place's current stage ended short needing an answer whose end gives
/// the time its agent is kept open until, as one read of its held state
/// gives it.
pub(crate) struct Kept {
    pub(crate) index: usize,
    stage: String,
    start: StartHeld,
    end: StageEnd,
}

impl Kept {
    /// The stage at `at`, else the current stage, where it ended short
    /// needing an answer and its agent is kept open.
    pub(crate) fn at(held: &HeldState, at: Option<usize>) -> Option<Kept> {
        let index = at.or(held.current)?;
        let stage = &held.stages[index];
        if held.phase != Phase::Live || stage.state != StageState::EndedShort {
            return None;
        }
        let end = stage.end.clone().filter(|end| end.open_until.is_some())?;
        Some(Kept {
            index,
            stage: stage.name.clone(),
            start: stage.start.clone()?,
            end,
        })
    }

    /// The same stage's end in `held`, as a write decides it: none where
    /// the place moved on, its stage no longer ended short under the same
    /// start, or its end no longer the one kept open.
    fn end_in<'a>(&self, held: &'a mut HeldState) -> Option<&'a mut StageEnd> {
        // A simple kind's place has moved on once another stage is its
        // current one; a statechart kind's sessions stand side by side.
        let moved_on = !held.place.kind.is_statechart() && held.current != Some(self.index);
        if held.phase != Phase::Live || moved_on {
            return None;
        }
        let stage = &mut held.stages[self.index];
        let same = stage.state == StageState::EndedShort
            && stage
                .start
                .as_ref()
                .is_some_and(|start| start.identity == self.start.identity);
        stage
            .end
            .as_mut()
            .filter(|end| same && end.open_until == self.end.open_until)
    }

    /// Records `answer`, which the agent took while it was kept open, on
    /// the stop-short it stopped with, and carries the stage on under the
    /// same start, begun again, its quiet and its limit read afresh, its
    /// last ask moved to `ask`, each hold on the stage ended: false,
    /// nothing changed, where the place moved on or the stop-short holds an
    /// answer (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    pub(crate) fn carry_on(&self, held: &mut HeldState, answer: AnswerHeld, ask: Ask) -> bool {
        let Some(end) = self.end_in(held) else {
            return false;
        };
        // A settle that read the agent let go since, its session ended, as
        // the settle its own quiet starts reads it once it delivers on the
        // answer and ends, ended it after it took the answer: the stage
        // carries on under its start, begun again with its agent's exit
        // recorded, and the settle that follows reads its end as any
        // running stage's. A kept-open agent that took its answer never
        // stopped living, so nothing reopens its start.
        let ended = end.closed.is_some_and(|closed| {
            matches!(closed.by, ClosedBy::AgentEnded) && !closed.left_in_pane
        });
        let stage = &mut held.stages[self.index];
        let name = stage.name.clone();
        let Some(start) = stage
            .start
            .as_ref()
            .filter(|start| !start.exited() || ended)
        else {
            return false;
        };
        let (n, answered) = (start.n, start.answered);
        let Some(end) = held.ends.iter_mut().rev().find(|end| {
            end.answer.is_none()
                && matches!(
                    &end.of,
                    EndOf::Stage { stage, start, state: StageState::EndedShort, answered: count, .. }
                        if *stage == name && *start == n && *count == answered
                )
        }) else {
            return false;
        };
        end.answer = Some(answer);
        end.claim = None;
        let stage = &mut held.stages[self.index];
        if let Some(start) = stage.start.as_mut() {
            start.answered += 1;
            start.asked = Some(ask);
            start.first_quiet = None;
            start.past_limit = false;
            start.unread_since = None;
            start.own_work_since = None;
        }
        stage.state = StageState::Begun;
        stage.end = None;
        let on = HoldOn::Stage { stage: name };
        held.holds.retain(|hold| hold.on != on);
        true
    }
}
