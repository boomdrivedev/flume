//! Delivering a stage's prompt. A start is starting until its agent says
//! it started (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
//! It is read begun without its settings when its agent's word shows so,
//! at its start or, for a mode its program names only with a prompt, at
//! its start's first prompt
//! (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
//! It is read never begun at once when its agent stops first, or at the
//! stage's limit while it stays starting or so begun. The prompt is sent
//! only once the agent said it started, waits, and is not asking. flume
//! reads within 60 seconds of each sending whether it was received,
//! sends it once more where the terminal can send, and reports it never
//! begun when no sending is received
//! (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
//! A start that carried its prompt counts its one sending from the
//! agent's word that it started. A sending is written to held state
//! before it is made, so two settles at once send it once
//! (flume-host-decides-each-places-events-in-turn). A plain sending's
//! time is then the time the terminal answered that it took it, as the
//! terminal may hand it off again while the agent is not ready, and its
//! receipt is read within 60 seconds of then; a watched sending keeps the
//! time it was made, as the terminal's watch reads its turn. A plain
//! sending whose terminal gave no answer within its bound has an unknown
//! outcome, as the terminal may have taken it: it is held at the time
//! flume stopped waiting on the terminal, and its receipt read within 60
//! seconds of then, as a taken one's, before it is sent again or its start
//! read never begun. Only a sending the terminal refused is failed, and
//! its start read never begun at once
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
//! While the command opening a start's agent lives, the terminal may still
//! be bringing its program up, so nothing else is sent to it or answered
//! in it. A start whose opener is gone is read as opened. A dialog that
//! the agent's program shows a person before it takes its prompt holds
//! the start, and its words are kept with it. The place waits on a
//! person, and the start is never read never begun while the dialog shows
//! (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place). A
//! stage read never begun whose agent is still live, and then says it
//! started or received its prompt, goes on as begun: its start is the
//! stage's after all. A start that carries its stage's conversation and
//! would be read never begun, at its agent's stop, at the stage's limit
//! or on a prompt not received, is read as a carried start that did not
//! begin. Its agent is sent nothing more, and its stage starts afresh
//! (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).

use crate::observe::room_words;
use crate::reading::shown;
use crate::start::Starts;
use crate::uncarried::{carries, uncarried, ENDED_FIRST, NOT_BY_THE_LIMIT, NOT_RECEIVED};
use crate::{Engine, Step, POLL, QUIET_LIMIT, RECEIVED_WITHIN};
use flume_seams::*;
use std::time::Duration;

/// The start's prompt read received at `now`, in the agent's `record`
/// where its profile names one, and the start begun then, any dialog it
/// showed gone.
pub(crate) fn received_now(start: &mut StartHeld, record: Option<&str>, now: Seconds) {
    start.prompt.received_at = Some(now);
    if let Some(record) = record {
        start.record = Some(record.to_string());
    }
    start.begun_at = Some(now);
    start.dialog = None;
}

impl Engine {
    /// Moves the prompt of the start of the stage at `at`, else of the
    /// current start, on as far as its agent allows, reading each sending
    /// back within 60 seconds, a session of a statechart kind's stage among
    /// them. True when the stage's state changed.
    pub(crate) fn deliver(&self, id: &PlaceId, at: Option<usize>) -> bool {
        self.deliver_reading(id, at, true)
    }

    /// Sends the current start's prompt where its agent allows it now,
    /// and leaves its receipt to the settles that follow, so its caller
    /// never waits on the agent
    /// (a-launch-answers-without-waiting-on-an-agent). True when the
    /// stage's state changed.
    pub(crate) fn send_prompt(&self, id: &PlaceId) -> bool {
        self.deliver_reading(id, None, false)
    }

    /// Moves the prompt of the start of the stage at `at`, else of the
    /// current start, on, waiting on a sending's receipt only where
    /// `read_back`.
    fn deliver_reading(&self, id: &PlaceId, at: Option<usize>, read_back: bool) -> bool {
        let mut sent = false;
        let mut read_again = false;
        loop {
            let Some(read) = self.store.read(id) else {
                return sent;
            };
            let held = read.state;
            let Some(index) = at.or(held.current) else {
                return sent;
            };
            let stage = &held.stages[index];
            let Some(start) = stage.start.clone().filter(|start| !start.exited()) else {
                return sent;
            };
            if !matches!(stage.state, StageState::Starting | StageState::Started) {
                return sent;
            }
            if start.opening.as_ref().is_some_and(|by| self.host.alive(by)) {
                return sent;
            }
            let Some(agent) = self.agent(&start.program) else {
                return sent;
            };
            let identity = &start.identity;
            let prompt = &start.prompt;
            let folder = self.store.folder(id);
            // A carried start read as not begun is sent nothing more: it
            // is ended once quiet and its stage started afresh
            // (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
            if let Some(words) = uncarried(&held, &start) {
                return self.read_uncarried(id, index, &start, words) || sent;
            }
            // An agent begun without its settings is sent no prompt, or
            // none again where its word came at its start's first prompt,
            // which it then did not take: it is ended once quiet and its
            // stage started afresh
            // (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
            let unsettled = self.began_otherwise(agent.as_ref(), id, &start);
            if let Some(unsettled) = &unsettled {
                if self.read_unsettled(id, index, &start, unsettled.clone()) {
                    return true;
                }
            }
            if stage.state == StageState::Starting || unsettled.is_some() {
                if unsettled.is_none() && self.started(agent.as_ref(), id, &start) == Reading::Yes {
                    // Another settle may have ended the start since it was
                    // read: the word is taken only while it still starts.
                    self.with_start(id, identity, |start, state| {
                        if !start.exited() && *state == StageState::Starting {
                            start.dialog = None;
                            *state = StageState::Started;
                        }
                    });
                    sent = true;
                    continue;
                }
                // The program may ask whether it may work in the place
                // after the open returned: the terminal answers it where
                // it shows it now
                // (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
                // Its observation comes first: nothing is answered in the
                // pane of a start whose agent exited, which holds no agent
                // of the stage's
                // (every-step-of-a-start-reads-whether-its-agent-lives-first).
                let stopped =
                    self.state_of(Some(agent.as_ref()), id, &start) == AgentState::Stopped;
                let trust = if !stopped && stage.state == StageState::Starting {
                    self.agent_on(&start).answer_trust()
                } else {
                    TrustAnswer::NotAsked
                };
                // Any other question it shows a person holds the start,
                // which waits on them however long, whatever state the
                // terminal reads the agent in.
                let dialog = match trust {
                    _ if stopped => false,
                    TrustAnswer::Answered => start.dialog.is_some(),
                    TrustAnswer::Held { screen } => {
                        self.keep_dialog(id, &start, Some(shown(&screen)))
                    }
                    TrustAnswer::NotAsked => self.read_dialog(id, &start),
                };
                let limit = held.declared(index).quiet_limit.unwrap_or(QUIET_LIMIT);
                let waited = self.host.now().saturating_sub(start.started_at);
                if stopped || (!dialog && waited >= limit) {
                    // A start read begun without its settings is read so
                    // once more before it is read never begun, from the
                    // held state as it stands now: its agent, read not
                    // quiet there, may have stopped since, so it is ended
                    // as that reading says, and the held state read
                    // before it may not hold how it began, which its end
                    // names.
                    if unsettled.is_some() && !read_again {
                        read_again = true;
                        continue;
                    }
                    if carries(&start) {
                        let words = if stopped {
                            ENDED_FIRST
                        } else {
                            NOT_BY_THE_LIMIT
                        };
                        return self.read_uncarried(id, index, &start, words) || sent;
                    }
                    self.never_begun(id, &held, &start);
                    return true;
                }
                return sent;
            }
            if let Some(record) = self.prompt_received(agent.as_ref(), id, &start) {
                let now = self.host.now();
                // Another settle may have ended the start since it was
                // read, its agent read stopped or lost: the receipt is
                // recorded only while the start still runs, so it never
                // writes the stage begun over that end.
                self.with_start(id, identity, |start, state| {
                    if !start.exited()
                        && matches!(*state, StageState::Starting | StageState::Started)
                    {
                        received_now(start, record.as_deref(), now);
                        *state = StageState::Begun;
                    }
                });
                return true;
            }
            // A start whose agent exits before its prompt's receipt is
            // read had not begun, whatever it said: it closes as a
            // starting start's exit closes it, a carried one read as not
            // receiving its prompt, and only a begun start closes
            // delivered or lost
            // (a-start-holds-room-only-while-its-agent-lives, never-begun).
            let state = self.state_of(Some(agent.as_ref()), id, &start);
            if state == AgentState::Stopped {
                if carries(&start) {
                    return self.read_uncarried(id, index, &start, NOT_RECEIVED) || sent;
                }
                self.never_begun(id, &held, &start);
                return true;
            }
            // A dialog shown before the agent takes its prompt holds the
            // prompt: nothing is sent into it, and the prompt is never
            // read never begun while it shows
            // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
            let dialog = self.read_dialog(id, &start);
            let now = self.host.now();
            if let Some(last) = prompt.sendings.last() {
                let waited = now.saturating_sub(*last);
                if waited < RECEIVED_WITHIN {
                    if !read_back {
                        return sent;
                    }
                    self.host.sleep(POLL.min(RECEIVED_WITHIN - waited));
                    continue;
                }
                if prompt.carried || prompt.sendings.len() >= 2 {
                    if dialog {
                        return sent;
                    }
                    if carries(&start) {
                        return self.read_uncarried(id, index, &start, NOT_RECEIVED) || sent;
                    }
                    self.never_begun(id, &held, &start);
                    return true;
                }
            }
            if prompt.carried {
                self.claim_sending(id, identity, prompt.sendings.len(), now);
                continue;
            }
            if dialog
                || state != AgentState::Waiting
                || self.read_asking(agent.as_ref(), &folder, &start) != Reading::No
            {
                return sent;
            }
            if !self.claim_sending(id, identity, prompt.sendings.len(), now) {
                continue;
            }
            // A profile that does not build received has its prompt sent by
            // the send that watches the turn it began, and read received on
            // the terminal's word that it saw it
            // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
            let answer = if agent.parts().builds(Part::Received) {
                let answer = self.agent_on(&start).send(&prompt.text);
                // A sending whose terminal did not answer may have been
                // taken: its receipt is read over the same 60 seconds as
                // a taken one's, from when flume stopped waiting on it.
                if matches!(answer, Sent::Sent | Sent::Unknown { .. }) {
                    self.taken_at(id, identity, prompt.sendings.len(), self.host.now());
                }
                answer
            } else {
                match self
                    .agent_on(&start)
                    .send_watching(&prompt.text, Duration::from_secs(RECEIVED_WITHIN))
                {
                    SentWatching::Began => {
                        let now = self.host.now();
                        self.with_start(id, identity, |start, state| {
                            if !start.exited()
                                && matches!(*state, StageState::Starting | StageState::Started)
                            {
                                received_now(start, None, now);
                                *state = StageState::Begun;
                            }
                        });
                        return true;
                    }
                    SentWatching::NotSeen { .. } => Sent::Sent,
                    SentWatching::Refused { reason } => Sent::Refused { reason },
                }
            };
            match answer {
                Sent::Sent | Sent::Unknown { .. } => sent = true,
                Sent::Refused { reason } => {
                    let failure =
                        format!("the terminal did not send {identity} its prompt: {reason}");
                    self.never_begun(id, &held, &start);
                    self.update(id, |held| {
                        held.failures.push(failure.clone());
                        Step::Write(())
                    });
                    return true;
                }
            }
        }
    }

    /// Reports the start's prompt never begun, an end delivered as a
    /// stage's end is
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    /// The end carries what the terminal shows of the agent, its last words
    /// and the commits since the start, and how its agent began without its
    /// settings where the place recorded so. Whether its agent lives is its
    /// observation's (one-observation-says-whether-a-starts-agent-lives).
    pub(crate) fn never_begun(&self, id: &PlaceId, held: &HeldState, start: &StartHeld) {
        let mut end = self.read_out(held, start, true);
        end.unsettled = held
            .unsettled
            .iter()
            .find(|read| read.stage == start.identity.stage && read.start == start.n)
            .map(|read| Box::new(read.unsettled.clone()));
        self.end_start(
            id,
            &start.identity,
            |start, state| {
                start.dialog = None;
                *state = StageState::NeverBegun;
            },
            Some(end),
        );
    }

    /// Reads whether the agent's program shows a person a dialog before
    /// it takes its prompt: where the terminal reads it asking, its words
    /// as the terminal shows them now are kept with the start, since when
    /// it was first read so; where the terminal reads it otherwise, the
    /// dialog is gone; where it cannot read it, the start keeps what it
    /// held. Answers whether a dialog holds the start.
    fn read_dialog(&self, id: &PlaceId, start: &StartHeld) -> bool {
        let on = self.agent_on(start);
        let held = || start.dialog.as_ref().map(|dialog| dialog.words.clone());
        let words = match on.state() {
            AgentState::Asking => Some(
                on.screen()
                    .map(|screen| shown(&screen))
                    .filter(|words| !words.is_empty())
                    .or_else(held)
                    .unwrap_or_default(),
            ),
            AgentState::Unknown => held(),
            _ => None,
        };
        self.keep_dialog(id, start, words)
    }

    /// Keeps `words` with the start as the dialog its agent's program shows
    /// a person, since when it was first read so, or none where it shows
    /// none. Answers whether a dialog holds the start.
    fn keep_dialog(&self, id: &PlaceId, start: &StartHeld, words: Option<String>) -> bool {
        let dialog = words.map(|words| Dialog {
            words,
            since: start
                .dialog
                .as_ref()
                .map_or_else(|| self.host.now(), |dialog| dialog.since),
        });
        if dialog != start.dialog {
            self.with_start(id, &start.identity, |start, _| {
                start.dialog.clone_from(&dialog);
            });
        }
        dialog.is_some()
    }

    /// A stage read never begun whose agent is still live and has since
    /// said it started, before any sending, or received its prompt, goes
    /// on as its start's: started, its prompt sent once its agent waits
    /// and is not asking, or begun. Its never-begun end is read no more,
    /// and what was delivered of it stays delivered. True when the stage
    /// changed. It reads the stage at `at`, else the current stage, a
    /// session of a statechart kind's stage among them. A start whose open
    /// went unanswered is passed over: its open never finished, so an agent
    /// that comes up late is never its stage's
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn begun_after(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let Some(index) = at.or(held.current) else {
            return false;
        };
        let stage = &held.stages[index];
        if stage.state != StageState::NeverBegun {
            return false;
        }
        let Some(start) = stage
            .start
            .clone()
            .filter(|start| !start.exited() && start.unanswered.is_none())
        else {
            return false;
        };
        if start.opening.as_ref().is_some_and(|by| self.host.alive(by)) {
            return false;
        }
        let Some(agent) = self.agent(&start.program) else {
            return false;
        };
        let identity = &start.identity;
        if self.began_otherwise(agent.as_ref(), id, &start).is_some() {
            return false;
        }
        let received = self.prompt_received(agent.as_ref(), id, &start);
        if received.is_none()
            && !(start.prompt.sendings.is_empty()
                && self.started(agent.as_ref(), id, &start) == Reading::Yes)
        {
            return false;
        }
        let now = self.host.now();
        self.update(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return Step::Keep(false);
            };
            let stage = &mut held.stages[index];
            if stage.state != StageState::NeverBegun {
                return Step::Keep(false);
            }
            let Some(start) = stage.start.as_mut().filter(|start| !start.exited()) else {
                return Step::Keep(false);
            };
            start.dialog = None;
            stage.end = None;
            stage.state = match &received {
                Some(record) => {
                    received_now(start, record.as_deref(), now);
                    StageState::Begun
                }
                None => StageState::Started,
            };
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// The agent of the start of a stage closed never begun, at `at` else
    /// the current stage, while its record holds no exit: it holds its
    /// room and its account until it exits. Once a settle reads it quiet
    /// it is ended as a stop with no force ends it, and the start records
    /// when, so no settle ends or reports it again before its exit; a
    /// close the terminal refuses is a failed end. One read not quiet, or
    /// that flume cannot read, is never ended: the first settle that reads
    /// it so records since when and says once, in flume host's log, the
    /// room it holds, and the first that finds it so for its stage's
    /// working limit records the place's one end of it
    /// ([`Engine::outlives`]). Nothing is done once its exit is observed,
    /// which the record then writes, freeing its room. True when it wrote
    /// anything
    /// (a-start-holds-room-only-while-its-agent-lives,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub(crate) fn end_never_begun(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let Some(index) = at.or(held.current) else {
            return false;
        };
        let stage = &held.stages[index];
        if stage.state != StageState::NeverBegun {
            return false;
        }
        let Some(start) = stage
            .start
            .clone()
            .filter(|start| !start.exited() && !start.command && start.ended_quiet_at.is_none())
        else {
            return false;
        };
        if self.observe(id, &start, crate::Look::Life).exited() {
            return false;
        }
        let identity = &start.identity;
        let now = self.host.now();
        let reading = self.read_agent(id, &start);
        if self.quiet_or_bare(&start, &reading) {
            if let Closed::Refused { reason } = self.agent_on(&start).close() {
                self.failed_end(id, identity, &reason);
                return true;
            }
            self.with_start(id, identity, |start, _| {
                start.ended_quiet_at.get_or_insert(now);
            });
            return true;
        }
        self.outlives(id, &start)
    }

    /// Whether the agent of `start`, read as `reading`, is quiet, or what
    /// its unanswered open left is a pane that its terminal reads running
    /// nothing but its shell: `reading` gives that as unknown, which is
    /// right for an agent that began, and there is no agent there to be
    /// unsure of
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub(crate) fn quiet_or_bare(
        &self,
        start: &StartHeld,
        reading: &crate::reading::AgentReading,
    ) -> bool {
        reading.quiet()
            || (start.unanswered.is_some() && self.agent_on(start).state() == AgentState::Stopped)
    }

    /// The agent of `start`, of a stage closed never begun, read by a
    /// settle not quiet, or not read: the first such settle records since
    /// when and says once, in flume host's log, the room it holds; one at
    /// least the stage's working limit later records the place's one end
    /// of it, `outlives/<stage>/<start>`, owed to each of its recipients.
    /// The agent is not ended. True when it wrote anything
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub(crate) fn outlives(&self, id: &PlaceId, start: &StartHeld) -> bool {
        let identity = &start.identity;
        let now = self.host.now();
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        if let Some(since) = start.outlives_since {
            let Some(index) = held.index_of(identity) else {
                return false;
            };
            let limit = held.declared(index).quiet_limit.unwrap_or(QUIET_LIMIT);
            let of = EndOf::Outlives {
                stage: held.stages[index].name.clone(),
                start: start.n,
                since,
            };
            if now.saturating_sub(since) < limit || held.ends.iter().any(|end| end.same(&of)) {
                return false;
            }
            return self
                .update(id, |held| {
                    let stands = held
                        .index_of(identity)
                        .and_then(|index| held.stages[index].start.as_ref())
                        .is_some_and(|start| !start.exited() && start.ended_quiet_at.is_none());
                    if !stands || held.ends.iter().any(|end| end.same(&of)) {
                        return Step::Keep(false);
                    }
                    held.ends.push(EndHeld {
                        of: of.clone(),
                        read_at: now,
                        delivery_recorded: false,
                        answer: None,
                        claim: None,
                    });
                    Step::Write(true)
                })
                .unwrap_or(false);
        }
        let wrote = self
            .update(id, |held| {
                let Some(start) = held
                    .index_of(identity)
                    .and_then(|index| held.stages[index].start.as_mut())
                    .filter(|start| !start.exited() && start.outlives_since.is_none())
                else {
                    return Step::Keep(false);
                };
                start.outlives_since = Some(now);
                Step::Write(true)
            })
            .unwrap_or(false);
        if wrote {
            self.log(&format!(
                "the agent {identity} of {id}, closed never begun, is not quiet: it holds room {}, until it exits",
                room_words(&held.place.stream.name, start)
            ));
        }
        wrote
    }

    /// The start under `identity` reported never begun at once, the
    /// terminal having read its program not come up, with what the
    /// terminal showed then. No prompt is sent.
    pub(crate) fn never_begun_with(&self, id: &PlaceId, identity: &Identity, screen: String) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let Some(start) = held
            .index_of(identity)
            .and_then(|index| held.stages[index].start.clone())
        else {
            return;
        };
        let mut end = self.read_out(&held, &start, false);
        end.screen = Some(screen);
        self.end_start(
            id,
            identity,
            |start, state| {
                start.dialog = None;
                *state = StageState::NeverBegun;
            },
            Some(end),
        );
    }

    /// Whether the start's prompt was received, with the record its agent
    /// keeps where its profile names one: from its profile where it builds
    /// received; otherwise where a reading of the terminal within 60
    /// seconds of the last sending reads the agent working or asking, since
    /// it was sent only while read waiting and not asking, naming no
    /// record. None where it was not.
    fn prompt_received(
        &self,
        agent: &dyn Agent,
        id: &PlaceId,
        start: &StartHeld,
    ) -> Option<Option<String>> {
        let folder = &self.store.folder(id);
        if agent.parts().builds(Part::Received) {
            return match agent.received(folder, &start.identity, &start.prompt.text) {
                Received::Received { record } => Some(Some(record)),
                _ => None,
            };
        }
        let last = start.prompt.sendings.last()?;
        if self.host.now().saturating_sub(*last) > RECEIVED_WITHIN {
            return None;
        }
        matches!(
            self.state_of(Some(agent), id, start),
            AgentState::Working | AgentState::Asking
        )
        .then_some(None)
    }

    /// Records a sending at `now`, if the start has made `made` so far;
    /// false when another act made it first.
    fn claim_sending(&self, id: &PlaceId, identity: &Identity, made: usize, now: Seconds) -> bool {
        self.update(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return Step::Keep(false);
            };
            let Some(start) = held.stages[index].start.as_mut() else {
                return Step::Keep(false);
            };
            if start.prompt.sendings.len() != made {
                return Step::Keep(false);
            }
            start.prompt.sendings.push(now);
            // A sending starts the agent's waiting afresh.
            start.waiting_read = None;
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// Records the sending made after the start's first `made` as taken by
    /// the terminal at `now`, where it is still the start's last: a plain
    /// send answers once the terminal took the text, which it may have
    /// handed off again while the agent was not ready to take it, or once
    /// its bound passed with no answer, the text perhaps taken, and its
    /// receipt is read within 60 seconds of then.
    fn taken_at(&self, id: &PlaceId, identity: &Identity, made: usize, now: Seconds) {
        self.update(id, |held| {
            let Some(start) = held
                .index_of(identity)
                .and_then(|index| held.stages[index].start.as_mut())
            else {
                return Step::Keep(());
            };
            let sendings = &mut start.prompt.sendings;
            if sendings.len() != made + 1 {
                return Step::Keep(());
            }
            if let Some(last) = sendings.last_mut() {
                *last = now;
            }
            Step::Write(())
        });
    }
}
