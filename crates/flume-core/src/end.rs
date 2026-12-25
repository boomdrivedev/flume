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

use crate::open_sessions::last_answer;
use crate::reading::lines_from;
use crate::reading::{repeats_on, AgentReading, Facts};
use crate::start::Starts;
use crate::{Engine, Step, HIBERNATE_AFTER, QUIET_LIMIT};
use flume_seams::*;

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
        let reading = self.read_agent(id, &start);
        if held.stages[index].state == StageState::Lost {
            // An agent a conversation's lost stage left in its pane is a
            // person's, sent nothing and never ended by a settle; its
            // caller's stop, drop or done ends it
            // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
            if declared.conversation {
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
        if gone && !declared.conversation {
            let facts = self.facts(&held, &bound, Some(index));
            if facts.delivered && declared.proposes() {
                return self.wait_on_round(id, index, &start, false);
            }
            if facts.delivered {
                let state = delivered_state(&held, index, &facts);
                return self.ended(id, &identity, state, facts.head, facts.report);
            }
        }
        if !foreign
            && self.read_spent(id, index, &start, &reading, || {
                !declared.conversation && self.facts(&held, &bound, Some(index)).delivered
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
            let left = stands && declared.conversation;
            let end = StageEnd {
                left_in_pane: left,
                ..self.read_out(&held, &start, false)
            };
            self.end_start(
                id,
                &identity,
                |_, state| {
                    *state = StageState::Lost;
                },
                Some(end),
            );
            if stands && !left {
                self.end_foreign(id, &start, &reading);
            }
            return true;
        }
        if declared.conversation {
            return declared.hibernates && self.idle(id, &start, &reading);
        }
        let facts = self.facts(&held, &bound, Some(index));
        // A delivered stage that proposes waits on the person's round in
        // place of its end, its agent hibernated and its session kept; the
        // round's end ends it (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
        // which departs from
        // a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows
        // by that wait alone).
        if facts.delivered && reading.quiet() && declared.proposes() {
            // The agent has yet to act on what waits at its address
            // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
            if self.waited_at(id) {
                return false;
            }
            return self.wait_on_round(id, index, &start, true);
        }
        if facts.delivered && reading.quiet() {
            if let Closed::Refused { reason } = self.agent_on(&start).close() {
                self.failed_end(id, &identity, &reason);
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
        self.with_start(id, &identity, |start, state| {
            // Since when a settle read the agent asking a person, so the
            // place's wait on a person opens and ends at the settles that
            // read it (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
            match (asking, start.asking_since) {
                (true, None) => start.asking_since = Some(now),
                (false, Some(_)) => start.asking_since = None,
                _ => {}
            }
            match (unread, start.unread_since) {
                (true, None) => start.unread_since = Some(now),
                (false, Some(_)) => start.unread_since = None,
                _ => {}
            }
            match (on_own_work, start.own_work_since) {
                (true, None) => start.own_work_since = Some(now),
                (false, Some(_)) => start.own_work_since = None,
                _ => {}
            }
            if start.last_head != facts.head {
                start.last_head = facts.head.clone();
                start.last_head_move = now;
                start.first_quiet = None;
            }
            if facts.delivered {
                start.first_quiet = None;
                start.past_limit = false;
                if *state == StageState::Stuck {
                    *state = StageState::Begun;
                }
                return;
            }
            if reading.quiet() {
                let since = *start.first_quiet.get_or_insert(now);
                if now.saturating_sub(since) >= limit {
                    *state = StageState::Stuck;
                }
            } else {
                start.first_quiet = None;
                if *state == StageState::Stuck {
                    *state = StageState::Begun;
                }
                if reading.state == AgentState::Working {
                    start.past_limit = now.saturating_sub(working_from(start, answered)) >= limit;
                }
            }
        });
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
        self.update(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return Step::Keep(());
            };
            let stage = &held.stages[index];
            let Some(start) = stage.start.as_ref().filter(|start| !start.exited()) else {
                return Step::Keep(());
            };
            let Some(since) = start.unread_since else {
                return Step::Keep(());
            };
            let from = working_from(start, last_answer(held, index, start));
            if now.saturating_sub(from) < limit {
                return Step::Keep(());
            }
            let of = EndOf::Unread {
                stage: stage.name.clone(),
                start: start.n,
                since,
                unread: unread.to_vec(),
            };
            if held.ends.iter().any(|end| end.same(&of)) {
                return Step::Keep(());
            }
            held.ends.push(EndHeld {
                of,
                read_at: now,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
            Step::Write(())
        });
    }

    /// Records, once for the start under `identity`, the report that a
    /// settle at `now` read its agent waiting on its own work past its
    /// stage's working `limit`, counted from the latest of the settles'
    /// first reading of it so, the stage's beginning, the last answer its
    /// agent took in its session and the head's last move, so an agent's
    /// work before its wait counts for none of it. The report is an end of
    /// the place owed to each of its recipients, naming `tasks`, each task
    /// of its own work its profile named. The agent is not quiet, so its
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
        self.update(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return Step::Keep(());
            };
            let stage = &held.stages[index];
            let Some(start) = stage.start.as_ref().filter(|start| !start.exited()) else {
                return Step::Keep(());
            };
            let Some(since) = start.own_work_since else {
                return Step::Keep(());
            };
            let from = working_from(start, last_answer(held, index, start)).max(since);
            if now.saturating_sub(from) < limit {
                return Step::Keep(());
            }
            let of = EndOf::OwnWork {
                stage: stage.name.clone(),
                start: start.n,
                since,
                tasks: tasks.to_vec(),
            };
            if held.ends.iter().any(|end| end.same(&of)) {
                return Step::Keep(());
            }
            held.ends.push(EndHeld {
                of,
                read_at: now,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
            Step::Write(())
        });
    }

    /// Ends short, needing an answer, the stage `start` runs, where a
    /// settle read it stuck: its agent quiet since flume's first reading of
    /// it so, at least `limit` before `now`, with nothing delivered and
    /// nothing said. The end's words say so, name the agent and the one
    /// command that clears it, [`crate::ends::clear_command`]; it carries
    /// what a stuck end carries, the agent's last words and the commits
    /// since the start, and keeps the agent open for the answer until
    /// `now` and the start's `keep_open` where its terminal hands a running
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
        let open_until = self
            .sends(start)
            .then(|| now.saturating_add(crate::agent_acts::keep_open(start)));
        let end = StageEnd {
            words: Some(words),
            needs: Some(StopKind::NeedsAnswer),
            open_until,
            idle_since: Some(since),
            ..self.read_out(&held, start, false)
        };
        self.update(id, |held| {
            let Some(index) = held.index_of(&start.identity) else {
                return Step::Keep(false);
            };
            let stage = &mut held.stages[index];
            let same = stage.state == StageState::Stuck
                && stage
                    .start
                    .as_ref()
                    .is_some_and(|start| !start.exited() && start.first_quiet == Some(since));
            if !same {
                return Step::Keep(false);
            }
            stage.state = StageState::EndedShort;
            stage.end = Some(end.clone());
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// A running conversation whose kind hibernates it, read as `reading`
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
                self.with_start(id, &start.identity, |start, _| start.first_quiet = None);
                return false;
            }
            (true, None) => {
                self.with_start(id, &start.identity, |start, _| {
                    start.first_quiet.get_or_insert(now);
                });
                return false;
            }
            (true, Some(since)) => since,
        };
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

    /// A stuck stage's end carries what was read of its agent while it
    /// stays stuck, and a stage that is stuck no more carries none.
    fn mark_stuck(&self, id: &PlaceId, start: &StartHeld) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let Some(index) = read.state.index_of(&start.identity) else {
            return;
        };
        let stage = &read.state.stages[index];
        let end = match (stage.state, stage.end.is_some()) {
            (StageState::Stuck, false) => Some(self.read_out(&read.state, start, false)),
            (StageState::Begun, true) => None,
            _ => return,
        };
        self.update(id, |held| {
            held.stages[index].end = end.clone();
            Step::Write(())
        });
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
        if held.declared(index).conversation {
            let identity = &start.identity;
            return self
                .update(id, |held| {
                    let Some(index) = held.index_of(identity) else {
                        return Step::Keep(false);
                    };
                    let stage = &mut held.stages[index];
                    if stage.state != StageState::NeverBegun {
                        return Step::Keep(false);
                    }
                    match stage.end.as_mut() {
                        Some(end) if !end.left_in_pane => {
                            end.left_in_pane = true;
                            Step::Write(true)
                        }
                        _ => Step::Keep(false),
                    }
                })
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
        let identity = &start.identity;
        let stands = self.stands(id, start);
        if stands == AgentState::Stopped || !reading.quiet_as(stands) {
            return false;
        }
        if let Closed::Refused { reason } = self.agent_on(start).close() {
            self.failed_end(id, identity, &reason);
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
            let on = self.agent_on(start);
            let stands = self.stands(id, start);
            if stands == AgentState::Stopped {
                continue;
            }
            let identity = &start.identity;
            let why = if held.declared(at).conversation {
                Some("in its conversation's pane".to_string())
            } else if !self.read_agent(id, start).quiet_as(stands) {
                Some("not quiet".to_string())
            } else if let Closed::Refused { reason } = on.close() {
                self.failed_end(id, identity, &reason);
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
        self.ended_with(id, identity, state, head, report, |_| true)
    }

    /// [`Engine::ended`], in the one write where `with` holds of the held
    /// state it reads and changes it first: so a round's end is taken with
    /// the stage's end, once (every-act-of-flume-is-safe-to-repeat).
    pub(crate) fn ended_with(
        &self,
        id: &PlaceId,
        identity: &Identity,
        state: StageState,
        head: Revision,
        report: Option<String>,
        with: impl Fn(&mut HeldState) -> bool,
    ) -> bool {
        let lines = self.store.made(id);
        self.update(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return Step::Keep(false);
            };
            if !with(held) {
                return Step::Keep(false);
            }
            let stage = &mut held.stages[index];
            // A lost or hibernating stage has no agent to end, and ends at
            // its caller's finish (a-conversation-ends-only-on-its-callers-finish).
            // A stage ends once: only while it runs, waits on its answer, or
            // is lost or hibernating, never again once ended.
            let lost = matches!(stage.state, StageState::Lost | StageState::Hibernating);
            let ends = lost || stage.state.running() || stage.state == StageState::EndedShort;
            let Some(start) = stage.start.as_mut().filter(|_| ends) else {
                return Step::Keep(false);
            };
            start.first_quiet = None;
            start.past_limit = false;
            stage.state = state;
            stage.untaken = None;
            if state == StageState::Repeating {
                stage.end = None;
                return Step::Write(true);
            }
            let from = stage
                .start
                .as_ref()
                .map_or(0, |start| lines_from(Some(&*stage), start));
            stage.made_from = None;
            let made = lines
                .iter()
                .skip(from)
                .map(|line| Made::read(line))
                .collect();
            stage.end = Some(StageEnd {
                head: Some(head.clone()),
                report: report.clone(),
                made,
                ..StageEnd::default()
            });
            // The stage's delivery, or its caller's finish, lets go of
            // its count, so its next start counts afresh; any other end
            // keeps it (a-deliverable-counts-only-when-made-since-its-stage-started).
            if matches!(state, StageState::Delivered | StageState::Finished) {
                stage.counts = None;
            }
            // A statechart place is submitted once its run is over, never
            // at a session's delivery.
            if index + 1 == held.stages.len() && held.place.kind.lands && held.chart.is_none() {
                held.submission.due = true;
                held.submission.cut_off = false;
            }
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// Reports, as a failure, an end flume asked for that the agent did not
    /// take (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub(crate) fn failed_end(&self, id: &PlaceId, identity: &Identity, reason: &str) {
        let failure = format!("{identity} did not end when closed: {reason}");
        self.update(id, |held| {
            if held.failures.last() != Some(&failure) {
                held.failures.push(failure.clone());
            }
            Step::Write(())
        });
    }
}

/// How long the start's conversation may idle before it is hibernated:
/// its settings' `hibernate_after` as resolved at its start, flume's own
/// hour for a start written before it resolved one or one whose value no
/// longer reads. None for `0`, which hibernates it never on its idling
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order).
pub(crate) fn hibernate_after(start: &StartHeld) -> Option<Seconds> {
    let after = start
        .settings
        .hibernate_after
        .as_deref()
        .and_then(|given| read_span(given).ok())
        .unwrap_or(HIBERNATE_AFTER);
    (after > 0).then_some(after)
}

/// Since when a start's agent counts toward its stage's working limit: the
/// latest of the stage's beginning, `answered`, the last answer its agent
/// took in its session, and the head's last move
/// (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended).
fn working_from(start: &StartHeld, answered: Option<Seconds>) -> Seconds {
    start
        .begun_at
        .unwrap_or(start.started_at)
        .max(start.last_head_move)
        .max(answered.unwrap_or_default())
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
