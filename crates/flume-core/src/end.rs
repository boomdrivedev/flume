//! Reading a begun stage's end. A stage that is not a conversation ends
//! only at its deliverable, read at one head, once its agent is quiet. A
//! quiet terminal, an ended turn or a closed one never ends it
//! (a-stage-ends-only-when-its-deliverable-exists-or-its-agent-stops-short).
//! When its agent is quiet past the stage's limit with nothing delivered,
//! the stage is read stuck and ended short at once in flume's words,
//! needing an answer. Its agent is kept open for the answer, as an
//! agent's own stop-short keeps it. A stage whose agent works past the
//! limit is reported so. One whose agent flume cannot read past it is
//! reported once to the place's recipients, naming what flume could not
//! read, and one whose agent waits on its own work past it, counted from
//! the wait, naming each task of that work. A stage whose agent stopped with nothing
//! delivered is reported lost. flume ends none of their agents
//! (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended).
//! A conversation is read only for lost. After a restart, an agent that
//! did not survive reads lost. An agent that the terminal resumed is
//! taken only when its own record is its start's
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
//! One that is not is ended once quiet, but in a conversation's pane it is
//! left there, sent nothing, for a person. An agent whose record cannot
//! be read is neither taken nor lost, and is not quiet
//! (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). An agent
//! whose own record shows it stopped at its account's usage limit is
//! ended once quiet, and its stage started afresh, unless it delivered
//! (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
//! A conversation whose kind hibernates it is read for its quiet as well:
//! quiet, asking nothing, with no own work and no message being handed to
//! it. Its quiet counts from flume's first reading of it so, and starts
//! again whenever it is read otherwise. Once it is quiet for its
//! hibernate time, the settle hibernates it
//! (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).

use crate::machine::asks::runs::{
    AgentRead, IdleBegun, IdleOver, LeftInPane, OwnWorkReported, ReadOut, StageEnded, StageIdled,
    StartEnds, UnreadReported,
};
use crate::open_sessions::last_answer;
use crate::reading::{repeats_on, AgentReading, Facts};
use crate::round::answers_messages;
use crate::start::Starts;
use crate::talk_round::{open_claims, sleeps, talks};
use crate::{Engine, HIBERNATE_AFTER, QUIET_LIMIT};
use flume_seams::*;

/// The file in a start's own folder that keeps what its agent said that each
/// task of its own work is, as the place's caller was told of them.
pub const OWN_TASKS: &str = "own-tasks.json";

impl Engine {
    /// Reads the begun stage at `at`, else the current one, a session of a
    /// statechart kind's stage among them. True when it ended or was lost,
    /// or, for a delivered stage that proposes, its agent hibernated to
    /// wait on the person's round in place of its end
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
    /// a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows).
    pub(crate) fn read_end(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let Some(index) = at.or(held.current) else {
            return false;
        };
        let declared = held.declared(index).clone();
        let Some(start) = held.stages[index].start.clone() else {
            return false;
        };
        let Ok(bound) = self.bound(&held.place) else {
            return false;
        };
        let identity = start.identity.clone();
        let mut reading = self.read_agent(id, &start);
        // The exit can be heard before what the agent left is taken in, a
        // limit it stopped at among it, so its record is read again after.
        if reading.state == AgentState::Stopped {
            self.take_left(id);
            reading = self.read_agent(id, &start);
        }
        if held.stages[index].state == StageState::Lost {
            if self.limit_after(id, index) {
                return true;
            }
            // An agent a conversation's lost stage left in its pane is a
            // person's, sent nothing and never ended by a settle; its
            // caller's stop, drop or done ends it
            // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
            if talks(&held, index) {
                return false;
            }
            return self.end_foreign(id, &start, &reading);
        }
        // A start through flume's launcher whose program the terminal reads
        // in another process than the launcher became is begun otherwise,
        // not lost: once quiet it is ended and its stage started afresh
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        if let Some(agent) = self.agent(&start.program) {
            if let Some(unsettled) = self
                .began_otherwise(agent.as_ref(), id, &start)
                .filter(|unsettled| unsettled.process)
            {
                return self.read_unsettled(id, index, &start, unsettled);
            }
        }
        let foreign = reading.started == Reading::No || reading.own_record == Reading::No;
        let gone = reading.state == AgentState::Stopped || foreign;
        if gone && !declared.talk() {
            let mut facts = self.facts(&held, &bound, Some(index));
            let lost = self.lost_in_turn(&held, index, &start, gone);
            facts.delivered = facts.delivered && !lost;
            let answers =
                || answers_messages(&held, index) || declared.proposes() && self.answer_owed(&held);
            let answered = !lost && !foreign && answers();
            // What it delivered ends its stage, and the limit it stopped at
            // is still its account's.
            if facts.delivered && !foreign {
                self.record_limit(id, &held, &start);
            }
            if (facts.delivered || answered) && declared.proposes() {
                return self
                    .wait_on_round(id, index, &start, false)
                    .unwrap_or(false);
            }
            if facts.delivered {
                let state = delivered_state(&held, index, &facts);
                return self.ended(id, &identity, state, facts.head, facts.report);
            }
        }
        if !foreign
            && self.read_spent(id, &held, index, &start, &reading, || {
                !declared.talk()
                    && self.facts(&held, &bound, Some(index)).delivered
                    && !self.lost_in_turn(&held, index, &start, gone)
            })
        {
            return true;
        }
        if gone {
            // What stands under the start's identity once its agent exited,
            // or is not the start's, is read from its terminal: an agent the
            // terminal brought back is never the start's, whose exit its
            // watch heard (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
            let stands = self.stands(id, &start) != AgentState::Stopped;
            // An agent the terminal brought back in a conversation's pane is
            // left there, sent nothing: a person may be at it.
            let left = stands && talks(&held, index);
            let cut_off = self.cut_off(id, &start);
            let end = StageEnd {
                left_in_pane: left,
                words: cut_off.map(|of| of.words(StageWork::Agent, true).to_string()),
                ..self.read_out(&held, &start, false)
            };
            self.end_start(id, &identity, StartEnds::Lost, Some(end));
            if stands && !left {
                self.end_foreign(id, &start, &reading);
            }
            return true;
        }
        if declared.talk() {
            return sleeps(&held, index) && self.idle(id, &start, &reading);
        }
        let mut facts = self.facts(&held, &bound, Some(index));
        let lost = self.lost_in_turn(&held, index, &start, false);
        facts.delivered = facts.delivered && !lost;
        // One that only answered a message stands idle
        // (an-elaboration-stays-open-until-it-is-closed).
        // One that was sent notes back is read the same way, and is asked there
        // for its answer.
        let answers = || answers_messages(&held, index) || self.answer_owed(&held);
        let answered = !lost && answers();
        // A delivered stage that proposes waits on the person's round in
        // place of its end, its agent hibernated and its session kept; the
        // round's end ends it (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
        // which departs from
        // a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows
        // by that wait alone).
        if (facts.delivered || answered) && reading.quiet() && declared.proposes() {
            // The agent has yet to act on what waits at its address
            // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
            if self.waited_at(id) {
                return false;
            }
            return self.wait_on_round(id, index, &start, true).unwrap_or(false);
        }
        // A stage of claims in an open elaboration is its talk, so it stands
        // idle however long nothing comes of it
        // (a-conversation-ends-only-on-its-callers-finish).
        if open_claims(&held, index) {
            return self.idle(id, &start, &reading);
        }
        if facts.delivered && reading.quiet() {
            let limit = declared.quiet_limit.unwrap_or(QUIET_LIMIT);
            if self.awaits_confirm(&held, index, &start, limit) {
                return false;
            }
            if self.close_agent(id, &start).is_err() {
                return false;
            }
            let state = delivered_state(&held, index, &facts);
            return self.ended(id, &identity, state, facts.head, facts.report);
        }
        let now = self.host.now();
        let limit = declared.quiet_limit.unwrap_or(QUIET_LIMIT);
        let answered = last_answer(&held, index, &start);
        let asking = reading.asking == Reading::Yes;
        // An agent flume cannot read is not quiet, so its stage is neither
        // read stuck nor its agent working past its limit; flume says so,
        // in its log once, in the place's line while it lasts and, past its
        // working limit, to the place's recipients once, rather than
        // reading it at work
        // (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
        let unread = reading.unread_only();
        // An agent waiting on its own work is not quiet, so its stage is
        // neither ended nor read stuck; past its working limit, counted
        // from the wait, flume reports it once to the place's recipients
        // (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
        let on_own_work = reading.on_own_work();
        if unread && start.unread_since.is_none() {
            self.log(&format!(
                "flume cannot read {} of the agent {identity} of {id}: it is not quiet, so its stage is not read stuck",
                reading.unread().join(", ")
            ));
        }
        self.ask(
            id,
            AgentRead {
                identity: identity.clone(),
                at: now,
                limit,
                asking,
                unread,
                on_own_work,
                quiet: reading.quiet(),
                working: reading.state == AgentState::Working,
                head: facts.head,
                delivered: facts.delivered,
                answered,
            },
        );
        if unread {
            self.report_unread(id, &identity, now, limit, &reading.unread());
        }
        if on_own_work {
            self.report_own_work(id, &identity, now, limit, &reading.own_tasks);
        }
        // A stage read stuck ends short in flume's words, so its place waits
        // on its caller and does not hang. Its agent is quiet, and is kept
        // open for an answer as an agent's own stop-short is
        // (a-stuck-stage-ends-short-in-flumes-words-with-one-notice).
        if self.end_idle(id, &start, now, limit) {
            return true;
        }
        self.mark_stuck(id, &start);
        false
    }

    /// Records, once for the start under `identity`, the report that a
    /// settle at `now` read its agent unread past its stage's working
    /// `limit`, which runs from the latest of the stage's beginning, the
    /// last answer its agent took in its session and the head's last move,
    /// as an agent working past it is read. The report is an end of the
    /// place owed to each of its recipients, naming `unread`, what flume
    /// could not read of the agent. The agent is not quiet, so its stage is
    /// not read stuck and the agent is not ended. A start whose agent a
    /// reading cleared before its limit, or that has its report, records
    /// none
    /// (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced,
    /// each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    fn report_unread(
        &self,
        id: &PlaceId,
        identity: &Identity,
        now: Seconds,
        limit: Seconds,
        unread: &[String],
    ) {
        self.ask(
            id,
            UnreadReported {
                identity: identity.clone(),
                at: now,
                limit,
                unread: unread.to_vec(),
            },
        );
    }

    /// Records, once for the start under `identity`, the report that a
    /// settle at `now` read its agent waiting on its own work past its
    /// stage's working `limit`, counted from the latest of the settles'
    /// first reading of it so, the stage's beginning, the last answer its
    /// agent took in its session and the head's last move, so an agent's
    /// work before its wait counts for none of it. The report is an end of
    /// the place owed to each of its recipients, naming `tasks`, each task
    /// of its own work its profile named, by its id alone: what the agent
    /// said that the task is are its own words, which stay on its computer:
    /// in the start's folder, as [`OWN_TASKS`], beside what `flume status`
    /// reads of the agent. The agent is not quiet, so its
    /// stage is not ended or read stuck and the agent is not ended. A start
    /// whose own work a reading saw end before its limit, or that has its
    /// report, records none
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said,
    /// a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
    /// each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    fn report_own_work(
        &self,
        id: &PlaceId,
        identity: &Identity,
        now: Seconds,
        limit: Seconds,
        tasks: &[OwnTask],
    ) {
        let reported = self.ask(
            id,
            OwnWorkReported {
                identity: identity.clone(),
                at: now,
                limit,
                tasks: tasks
                    .iter()
                    .map(|task| OwnTask {
                        description: None,
                        ..task.clone()
                    })
                    .collect(),
            },
        );
        if reported != Some(true) || tasks.iter().all(|task| task.description.is_none()) {
            return;
        }
        let folder = crate::command::run_folder(&self.store.folder(id), identity);
        let text = serde_json::to_string(tasks).unwrap_or_default();
        let written = self
            .store
            .write_file(id, &format!("{folder}/{OWN_TASKS}"), &text);
        if let Err(why) = written {
            self.log(&format!(
                "what the tasks of the agent {identity} are could not be kept: {why}"
            ));
        }
    }

    /// Ends short, needing an answer, the stage `start` runs, where a
    /// settle read it stuck: its agent quiet since flume's first reading of
    /// it so, at least `limit` before `now`, with nothing delivered and
    /// nothing said. The end's words say so, name the agent and the one
    /// command that clears it, [`crate::ends::clear_command`]; it carries
    /// what a stuck end carries, the agent's last words and the commits
    /// since the start, and keeps the agent open for the answer until
    /// this stop and the start's `keep_open` where its terminal hands a running
    /// agent words, as an agent's own stop-short does. Its one end is the
    /// one notice its place's recipients are sent. It ends no agent, and
    /// writes nothing when another settle moved the stage or read its
    /// agent otherwise since. True when this write ended it
    /// (a-stuck-stage-ends-short-in-flumes-words-with-one-notice).
    fn end_idle(&self, id: &PlaceId, start: &StartHeld, now: Seconds, limit: Seconds) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let Some(index) = held.index_of(&start.identity) else {
            return false;
        };
        let stage = &held.stages[index];
        let since = stage
            .start
            .as_ref()
            .filter(|start| !start.exited())
            .and_then(|start| start.first_quiet);
        let Some(since) = since.filter(|since| now.saturating_sub(*since) >= limit) else {
            return false;
        };
        if stage.state != StageState::Stuck {
            return false;
        }
        let words = crate::ends::idle_words(&held, index, &start.identity, limit);
        let keep_open = self
            .sends(start)
            .then(|| crate::agent_acts::keep_open(start));
        let end = StageEnd {
            words: Some(words),
            needs: Some(StopKind::NeedsAnswer),
            idle_since: Some(since),
            ..self.read_out(&held, start, false)
        };
        self.ask(
            id,
            StageIdled {
                identity: start.identity.clone(),
                since,
                keep_open,
                end,
            },
        )
        .unwrap_or(false)
    }

    /// A running conversation whose kind hibernates it, or the talk of an open
    /// elaboration whatever its kind says ([`sleeps`]), read as `reading`
    /// reads its agent: quiet, asking nothing, no own work running and no
    /// message being handed to it, its quiet kept in its start's
    /// `first_quiet` from flume's first reading of it so and cleared
    /// whenever it is read otherwise; once quiet its start's
    /// `hibernate_after`, hibernated for its idling, `0` hibernating it
    /// never so, nor while anything is unread or a message unconfirmed at
    /// its agent's address, its quiet starting again then. True when it was
    /// hibernated
    /// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
    fn idle(&self, id: &PlaceId, start: &StartHeld, reading: &AgentReading) -> bool {
        let now = self.host.now();
        let handing = start.handing.is_some_and(|until| now < until);
        // What waits at the agent's address is no idling: its quiet starts
        // again once it has read it all and confirmed each message
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        let quiet = reading.quiet() && !handing && !self.waited_at(id);
        let since = match (quiet, start.first_quiet) {
            (false, None) => return false,
            (false, Some(_)) => {
                self.ask(
                    id,
                    IdleOver {
                        identity: start.identity.clone(),
                    },
                );
                return false;
            }
            (true, None) => {
                self.ask(
                    id,
                    IdleBegun {
                        identity: start.identity.clone(),
                    },
                );
                return false;
            }
            (true, Some(since)) => since,
        };
        let hibernates = self.store.read(id).and_then(|read| {
            let index = read.state.index_of(&start.identity)?;
            Some(sleeps(&read.state, index))
        });
        if hibernates != Some(true) {
            return false;
        }
        let due = hibernate_after(start).is_some_and(|after| now.saturating_sub(since) >= after);
        due && self
            .hibernate_stage(id, HibernatedBy::Idle, false)
            .unwrap_or(false)
    }

    /// Whether anything at the address of the place's agent holds off its
    /// hibernation ([`Engine::waits_at`]).
    fn waited_at(&self, id: &PlaceId) -> bool {
        self.store
            .read(id)
            .is_some_and(|read| self.waits_at(&read.state).is_some())
    }

    /// A stuck stage carries its agent's last words while it stays stuck,
    /// and one that is stuck no more carries none. What else the agent left
    /// is read when the stage ends.
    fn mark_stuck(&self, id: &PlaceId, start: &StartHeld) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let Some(index) = read.state.index_of(&start.identity) else {
            return;
        };
        let stage = &read.state.stages[index];
        let end = match (stage.state, stage.end.is_some()) {
            (StageState::Stuck, false) => Some(StageEnd {
                last_words: self.last_said(&read.state, start),
                ..StageEnd::default()
            }),
            (StageState::Begun, true) => None,
            _ => return,
        };
        self.ask(id, ReadOut { stage: index, end });
    }

    /// The step after `begun_after` for the never-begun stage at `at`, else
    /// the current one: where its start's observation is exited and its
    /// terminal reads something other than stopped under the start's
    /// identity, what stands there is never the stage's agent, a process
    /// the terminal brought back or restored after its own restart among
    /// them (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    /// For a stage that is not a conversation, it is ended once quiet, as
    /// a lost stage's is; in a conversation's pane it is left for a person,
    /// the stage's end saying so once, sent nothing and never ended. True
    /// when it changed something.
    pub(crate) fn brought_back(&self, id: &PlaceId, at: Option<usize>) -> bool {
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
        let Some(start) = stage.start.clone() else {
            return false;
        };
        // The stage's own agent is observed first: a start whose agent
        // lives is the stage's, and this step leaves it.
        if !self.observe(id, &start, crate::Look::Life).exited() {
            return false;
        }
        if self.stands(id, &start) == AgentState::Stopped {
            return false;
        }
        if talks(&held, index) {
            return self
                .ask(
                    id,
                    LeftInPane {
                        identity: start.identity,
                    },
                )
                .unwrap_or(false);
        }
        let reading = self.read_agent(id, &start);
        self.end_foreign(id, &start, &reading)
    }

    /// Ends, once quiet, what stands under a lost stage's start's identity
    /// that is no agent of the stage's, a session the terminal brought back
    /// with no word that it started among them, read from its terminal
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). True
    /// when it was ended; false where nothing stands.
    fn end_foreign(&self, id: &PlaceId, start: &StartHeld, reading: &AgentReading) -> bool {
        let stands = self.stands(id, start);
        if stands == AgentState::Stopped || !reading.quiet_as(stands) {
            return false;
        }
        if self.close_agent(id, start).is_err() {
            return false;
        }
        true
    }

    /// Before the start of the stage at `index` opens, ends each copy the
    /// terminal brought back in the place: what its terminal reads
    /// standing under the identity of a stage's start that ran an agent,
    /// one whose open went unanswered among them, and whose observation is
    /// exited, as a terminal's restore leaves a
    /// plain resume in a pane. Such a copy is never that start's agent,
    /// whose exit its watch heard, and counts in no room. None
    /// stands on a terminal that holds no agent, as [`Engine::stands`]
    /// reads it. One read quiet, as
    /// [`AgentReading::quiet_as`] reads it from its terminal's state, is
    /// ended as a stop with no force ends it, a refusal recorded as a
    /// failed end. One that stands not quiet, unread, in a conversation's
    /// pane, where a person may be talking, or not ended is left, and the
    /// start waits for room while it stands: the answer names it, none
    /// where nothing stands
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages,
    /// each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub(crate) fn end_copies(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
    ) -> Option<crate::live::LiveRead> {
        let mut holds = None;
        for (at, stage) in held.stages.iter().enumerate() {
            let Some(start) = stage
                .start
                .as_ref()
                .filter(|start| !start.command && (start.named || start.unanswered.is_some()))
            else {
                continue;
            };
            if !self.observe(id, start, crate::Look::Life).exited() {
                continue;
            }
            let stands = self.stands(id, start);
            if stands == AgentState::Stopped {
                continue;
            }
            let identity = &start.identity;
            let why = if talks(held, at) {
                Some("in its conversation's pane".to_string())
            } else if !self.read_agent(id, start).quiet_as(stands) {
                Some("not quiet".to_string())
            } else if let Err(reason) = self.close_agent(id, start) {
                Some(format!("not ended: {reason}"))
            } else {
                self.log(&format!(
                    "flume ended the agent the terminal brought back under {identity} in {id}, before the start of {}",
                    held.stages[index].name
                ));
                None
            };
            if let Some(why) = why {
                holds.get_or_insert(crate::live::LiveRead {
                    processes: vec![],
                    unread: Some(format!(
                        "the agent the terminal brought back under {identity} still stands, {why}"
                    )),
                });
            }
        }
        holds
    }

    /// The stage under `identity` ended as `state`, with what it
    /// delivered and every line written of what it made since the stage
    /// started, read from its count before a delivery lets the count go,
    /// its agent ended or lost
    /// (a-stage-records-what-it-makes-and-flume-carries-it-as-written). A
    /// repetition that delivered its group with a task still unticked
    /// records no end, and its stage repeats. Its count is kept, so the
    /// stage's end carries every repetition's lines in order
    /// (a-repeating-stage-works-one-task-group-at-a-time). False when it
    /// had ended.
    pub(crate) fn ended(
        &self,
        id: &PlaceId,
        identity: &Identity,
        state: StageState,
        head: Revision,
        report: Option<String>,
    ) -> bool {
        self.ended_with(id, identity, state, head, report, None)
    }

    /// [`Engine::ended`] by the person's round where `round` gives the entry
    /// of its newest act: the round's end is taken in the one write of the
    /// stage's end, once (every-act-of-flume-is-safe-to-repeat).
    pub(crate) fn ended_with(
        &self,
        id: &PlaceId,
        identity: &Identity,
        state: StageState,
        head: Revision,
        report: Option<String>,
        round: Option<u64>,
    ) -> bool {
        self.ended_or_why(id, identity, state, head, report, round)
            .unwrap_or_else(|why| {
                self.log(&why);
                false
            })
    }

    /// [`Engine::ended_with`], or why the store refused the write.
    pub(crate) fn ended_or_why(
        &self,
        id: &PlaceId,
        identity: &Identity,
        state: StageState,
        head: Revision,
        report: Option<String>,
        round: Option<u64>,
    ) -> Result<bool, String> {
        let ended = StageEnded {
            identity: identity.clone(),
            state,
            head,
            report,
            last_words: self.words_recorded(id, identity),
            words: None,
            lines: self.store.made(id),
            round,
        };
        Ok(self.ask_or_why(id, ended)?.unwrap_or(false))
    }

    /// The last words of the agent under `identity` as its own record holds
    /// them, for the event of its good end, its caller's finish of its
    /// question among them; none where it said none, or
    /// where its profile reads them from its terminal, whose bytes no event
    /// holds.
    pub(crate) fn words_recorded(&self, id: &PlaceId, identity: &Identity) -> Option<String> {
        let held = self.store.read(id)?.state;
        let start = held.stages[held.index_of(identity)?].start.as_ref()?;
        let agent = self.agent(&start.program)?;
        agent
            .parts()
            .builds(Part::LastWords)
            .then(|| agent.last_words(&self.store.folder(id), identity))
            .flatten()
            .filter(|words| !words.trim().is_empty())
    }
}

/// How long the start's conversation may idle before it is hibernated:
/// its settings' `hibernate_after` as resolved at its start, and flume's
/// own hour where they hold none that reads, in a settings file's form or a
/// launch's ([`read_kept_time`]). None for no time, which hibernates it
/// never on its idling
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
pub(crate) fn hibernate_after(start: &StartHeld) -> Option<Seconds> {
    let after = start
        .settings
        .hibernate_after
        .as_deref()
        .and_then(|given| read_kept_time(given).ok())
        .unwrap_or(HIBERNATE_AFTER);
    (after > 0).then_some(after)
}

/// How a delivered start ends its stage: a repetition with a task of the
/// change still unticked at the head it delivered at repeats, recording
/// no end. Any other start, the last repetition among them, delivers the
/// stage (a-repeating-stage-works-one-task-group-at-a-time).
pub(crate) fn delivered_state(held: &HeldState, index: usize, facts: &Facts) -> StageState {
    if repeats_on(held, index, facts) {
        StageState::Repeating
    } else {
        StageState::Delivered
    }
}
