//! Reading a begun stage's end (39 to 45, 109, 118): a stage that is not
//! a conversation ends only at its deliverable, read at one head, once
//! its agent is quiet; a quiet terminal, an ended turn or a closed one
//! never ends it. An agent quiet past the stage's limit with nothing
//! delivered is read stuck and ended short at once in flume's words,
//! needing an answer, its agent kept open for it as an agent's own
//! stop-short keeps it; one working past it is reported so, and one that
//! stopped with nothing delivered is reported lost; flume ends none of
//! their agents. A conversation is read only for lost. After a restart,
//! an agent that did not survive reads lost, and one the terminal resumed
//! is taken only when its own record is its start's (77), one that is not
//! ended once quiet, but in a conversation's pane, where it is left, sent
//! nothing, for a person (core.10); one whose record cannot be read is
//! neither taken nor lost, and is not quiet (31, 93).
//! An agent its own record shows stopped at its account's usage limit is
//! ended once quiet and its stage started afresh, unless it delivered
//! (146). A conversation whose kind hibernates it is read for its quiet
//! as well, from flume's first reading of it quiet, asking nothing, with
//! no own work and no message being handed to it, started again whenever
//! it is read otherwise; once quiet its hibernate time, the settle
//! hibernates it (44, 90, 91, 212).

use crate::open_sessions::last_answer;
use crate::reading::lines_from;
use crate::reading::{repeats_on, AgentReading, Facts};
use crate::start::Starts;
use crate::{Engine, Step, HIBERNATE_AFTER, QUIET_LIMIT};
use flume_seams::*;

impl Engine {
    /// Reads the begun stage at `at`, else the current one: a session of a
    /// statechart kind's stage among them; true when it ended or was lost
    /// (31, 175).
    pub(crate) fn read_end(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let Some(index) = at.or(held.current) else {
            return false;
        };
        let declared = held.declared(index).clone();
        let Some(start) = held.stages[index].start.clone().filter(|start| start.live) else {
            return false;
        };
        let Ok(bound) = self.bound(&held.place) else {
            return false;
        };
        let identity = start.identity.clone();
        let reading = self.read_agent(id, &start);
        if held.stages[index].state == StageState::Lost {
            if declared.conversation {
                return self.left_stopped(id, &start, &reading);
            }
            return self.end_foreign(id, &start, &reading);
        }
        let foreign = reading.started == Reading::No || reading.own_record == Reading::No;
        let gone = reading.state == AgentState::Stopped || foreign;
        if gone && !declared.conversation {
            let facts = self.facts(&held, &bound, Some(index));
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
            let stopped = reading.state == AgentState::Stopped;
            // An agent the terminal brought back in a conversation's pane is
            // left there, sent nothing: a person may be at it (77; core.10).
            let left = !stopped && declared.conversation;
            let end = StageEnd {
                left_in_pane: left,
                ..self.read_out(&held, &start, false)
            };
            self.end_start(
                id,
                &identity,
                |start, state| {
                    start.live = !stopped;
                    *state = StageState::Lost;
                },
                Some(end),
            );
            if !stopped && !left {
                self.end_foreign(id, &start, &reading);
            }
            return true;
        }
        if declared.conversation {
            return declared.hibernates && self.idle(id, &start, &reading);
        }
        let facts = self.facts(&held, &bound, Some(index));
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
        self.with_start(id, &identity, |start, state| {
            // Since when a settle read the agent asking a person, so the
            // place's wait on a person opens and ends at the settles that
            // read it (90, 217).
            match (asking, start.asking_since) {
                (true, None) => start.asking_since = Some(now),
                (false, Some(_)) => start.asking_since = None,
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
                    // From the latest of the stage's beginning, the last
                    // answer its agent took in its session, and the head's
                    // last move (42, 118).
                    let from = start
                        .begun_at
                        .unwrap_or(start.started_at)
                        .max(start.last_head_move)
                        .max(answered.unwrap_or_default());
                    start.past_limit = now.saturating_sub(from) >= limit;
                }
            }
        });
        // A stage read stuck ends short in flume's words, so its place waits
        // on its caller and does not hang; its agent is quiet, and is kept
        // open for an answer as an agent's own stop-short is (44, 198).
        if self.end_idle(id, &start, now, limit) {
            return true;
        }
        self.mark_stuck(id, &start);
        false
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
    /// writes nothing where another settle moved the stage or read its
    /// agent otherwise since; true when this write ended it (41, 42, 43,
    /// 44, 198).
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
            .filter(|start| start.live)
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
                    .is_some_and(|start| start.live && start.first_quiet == Some(since));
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
    /// never so, nor a role's run while a batch handed to nothing is
    /// pending at its address, whose quiet starts again then. True when
    /// it was hibernated (44, 54, 90, 91, 212, 214).
    fn idle(&self, id: &PlaceId, start: &StartHeld, reading: &AgentReading) -> bool {
        let now = self.host.now();
        let handing = start.handing.is_some_and(|until| now < until);
        // A batch waiting to be handed to a role's run is no idling: its
        // quiet starts again once it has taken it (212, 214).
        let quiet = reading.quiet() && !handing && !self.batch_waits_on(id);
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

    /// Whether the place is a role's run whose address holds a batch
    /// handed to it by nothing, which waits to be handed to its session
    /// (212, 214).
    fn batch_waits_on(&self, id: &PlaceId) -> bool {
        self.store
            .read(id)
            .and_then(|read| read.state.role)
            .is_some_and(|address| self.batch_pending(&address))
    }

    /// A stuck stage's end carries what was read of its agent while it
    /// stays stuck, and a stage that is stuck no more carries none (43).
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

    /// The agent of a lost stage that is no agent of the stage's, a
    /// session the terminal brought back with no word that it started
    /// among them, ended once quiet (77, 31); true when it was ended.
    fn end_foreign(&self, id: &PlaceId, start: &StartHeld, reading: &AgentReading) -> bool {
        let identity = &start.identity;
        if reading.state != AgentState::Stopped {
            if !reading.quiet() {
                return false;
            }
            if let Closed::Refused { reason } = self.agent_on(start).close() {
                self.failed_end(id, identity, &reason);
                return false;
            }
        }
        self.with_start(id, identity, |start, _| start.live = false);
        true
    }

    /// The agent a conversation's lost stage left in its pane, one the
    /// terminal brought back that is no agent of the stage's: sent
    /// nothing and never ended by flume, its start going not live once the
    /// terminal reads it stopped, as when a person ends it; true when it
    /// went not live (31, 77; core.10). Its caller's stop, drop or done
    /// ends it as the place's agent (51, 52, 114).
    fn left_stopped(&self, id: &PlaceId, start: &StartHeld, reading: &AgentReading) -> bool {
        if reading.state != AgentState::Stopped {
            return false;
        }
        self.with_start(id, &start.identity, |start, _| start.live = false);
        true
    }

    /// The stage under `identity` ended as `state`, with what it
    /// delivered and every line written of what it made since the stage
    /// started, read from its count before a delivery lets the count go,
    /// its agent ended or lost (25, 40, 43, 45, 129); a repetition that
    /// delivered its group with a task still unticked records no end,
    /// and its stage repeats, its count kept so the stage's end carries
    /// every repetition's lines in order (129, 140); false when it had
    /// ended.
    pub(crate) fn ended(
        &self,
        id: &PlaceId,
        identity: &Identity,
        state: StageState,
        head: Revision,
        report: Option<String>,
    ) -> bool {
        let lines = self.store.made(id);
        self.update(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return Step::Keep(false);
            };
            let stage = &mut held.stages[index];
            // A lost or hibernating stage has no agent to end, and ends at
            // its caller's finish (45, 109, 212).
            let lost = matches!(stage.state, StageState::Lost | StageState::Hibernating);
            let Some(start) = stage.start.as_mut().filter(|start| start.live || lost) else {
                return Step::Keep(false);
            };
            start.live = false;
            start.first_quiet = None;
            start.past_limit = false;
            stage.state = state;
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
            // keeps it (25).
            if matches!(state, StageState::Delivered | StageState::Finished) {
                stage.counts = None;
            }
            // A statechart place is submitted once its run is over, never
            // at a session's delivery (111, 176).
            if index + 1 == held.stages.len() && held.place.kind.lands && held.chart.is_none() {
                held.submission.due = true;
            }
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// An end flume asked for that the agent did not take, reported as a
    /// failure (31).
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
/// longer reads; none for `0`, which hibernates it never on its idling
/// (32, 212).
pub(crate) fn hibernate_after(start: &StartHeld) -> Option<Seconds> {
    let after = start
        .settings
        .hibernate_after
        .as_deref()
        .and_then(|given| read_span(given).ok())
        .unwrap_or(HIBERNATE_AFTER);
    (after > 0).then_some(after)
}

/// How a delivered start ends its stage: a repetition with a task of the
/// change still unticked at the head it delivered at repeats, recording
/// no end; any other start, the last repetition among them, delivers the
/// stage (40, 43, 140).
fn delivered_state(held: &HeldState, index: usize, facts: &Facts) -> StageState {
    if repeats_on(held, index, facts) {
        StageState::Repeating
    } else {
        StageState::Delivered
    }
}
