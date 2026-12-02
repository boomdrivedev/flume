//! Reading a begun stage's end (39 to 45, 109, 118): a stage that is not
//! a conversation ends only at its deliverable, read at one head, once
//! its agent is quiet; a quiet terminal, an ended turn or a closed one
//! never ends it. An agent quiet past the stage's limit with nothing
//! delivered is reported stuck, one working past it is reported so, and
//! one that stopped with nothing delivered is reported lost; flume ends
//! none of them. A conversation is read only for lost. After a restart,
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
use crate::{Commit, Engine, HIBERNATE_AFTER, QUIET_LIMIT};
use flume_seams::*;

impl Engine {
    /// Reads the begun stage at `at`, else the current one: a session of a
    /// statechart kind's stage among them; true when it ended or was lost
    /// (31, 175).
    pub(crate) fn read_end(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.held(id) else {
            return false;
        };
        let held = read;
        let Some(index) = at.or(held.current) else {
            return false;
        };
        let declared = held.declared(index).clone();
        let Some(start) = held.stages[index].start.clone().filter(|start| start.live) else {
            return false;
        };
        // An agent whose open runs beside the task is read once it ends.
        if crate::start::opening(&held, &start.identity) {
            return false;
        }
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
            && self.read_spent(id, &start, &reading, || {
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
            self.on_start(id, &identity, |held, index| {
                vec![Commit::of("v1.AgentLost")
                    .of_start(held, index)
                    .with("live", !stopped)
                    .with("end", &end)]
            });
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
            return self.close_for(id, &start, CloseFor::Delivered).is_ok();
        }
        let now = self.host.now();
        let limit = declared.quiet_limit.unwrap_or(QUIET_LIMIT);
        let answered = last_answer(&held, index, &start);
        let asking = reading.asking == Reading::Yes;
        self.on_start(id, &identity, |held, index| {
            let state = held.stages[index].state;
            let Some(start) = held.stages[index].start.as_ref() else {
                return vec![];
            };
            let mut facts_read = vec![];
            // Since when a settle read the agent asking a person, so the
            // place's wait on a person opens and ends at the settles that
            // read it (90, 217).
            match (asking, start.asking_since) {
                (true, None) => facts_read.push(asking_since(held, index, Some(now))),
                (false, Some(_)) => facts_read.push(asking_since(held, index, None)),
                _ => {}
            }
            // A new head reads the agent's quiet again from then.
            let mut first_quiet = start.first_quiet;
            let mut last_head_move = start.last_head_move;
            if start.last_head != facts.head {
                facts_read.push(
                    Commit::of("v1.HeadMoved")
                        .of_start(held, index)
                        .with("head", &facts.head)
                        .with("moved_at", now),
                );
                first_quiet = None;
                last_head_move = now;
            }
            if facts.delivered {
                if first_quiet.is_some() {
                    facts_read.extend(quiet_since(held, index, None));
                }
                if start.past_limit {
                    facts_read.push(past_limit(held, index, false));
                }
                if state == StageState::Stuck {
                    facts_read.push(stuck(held, index, false));
                }
                return facts_read;
            }
            if reading.quiet() {
                let since = match first_quiet {
                    Some(since) => since,
                    None => {
                        facts_read.push(
                            Commit::of("v1.AgentQuiet")
                                .of_start(held, index)
                                .with("since", now),
                        );
                        now
                    }
                };
                if now.saturating_sub(since) >= limit && state != StageState::Stuck {
                    facts_read.push(stuck(held, index, true));
                }
            } else {
                if first_quiet.is_some() {
                    facts_read.push(Commit::of("v1.AgentQuiet").of_start(held, index));
                }
                if state == StageState::Stuck {
                    facts_read.push(stuck(held, index, false));
                }
                if reading.state == AgentState::Working {
                    // From the latest of the stage's beginning, the last
                    // answer its agent took in its session, and the head's
                    // last move (42, 118).
                    let from = start
                        .begun_at
                        .unwrap_or(start.started_at)
                        .max(last_head_move)
                        .max(answered.unwrap_or_default());
                    let past = now.saturating_sub(from) >= limit;
                    if past != start.past_limit {
                        facts_read.push(past_limit(held, index, past));
                    }
                }
            }
            facts_read
        });
        self.mark_stuck(id, &start);
        false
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
                self.on_start(id, &start.identity, |held, index| {
                    quiet_since(held, index, None)
                });
                return false;
            }
            (true, None) => {
                self.on_start(id, &start.identity, |held, index| {
                    let since = held.stages[index]
                        .start
                        .as_ref()
                        .and_then(|start| start.first_quiet)
                        .unwrap_or(now);
                    quiet_since(held, index, Some(since))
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
        self.held(id)
            .and_then(|read| read.role)
            .is_some_and(|address| self.batch_pending(&address))
    }

    /// A stuck stage's end carries what was read of its agent while it
    /// stays stuck, and a stage that is stuck no more carries none (43).
    fn mark_stuck(&self, id: &PlaceId, start: &StartHeld) {
        let Some(read) = self.held(id) else {
            return;
        };
        let Some(index) = read.index_of(&start.identity) else {
            return;
        };
        let stage = &read.stages[index];
        let end = match (stage.state, stage.end.is_some()) {
            (StageState::Stuck, false) => Some(self.read_out(&read, start, false)),
            (StageState::Begun, true) => None,
            _ => return,
        };
        self.act_on(id, |held| {
            (
                (),
                vec![Commit::of("v1.StageEndRead")
                    .of_stage(held, index)
                    .with_some("end", end.as_ref())],
            )
        });
    }

    /// The agent of a lost stage that is no agent of the stage's, a
    /// session the terminal brought back with no word that it started
    /// among them, ended once quiet (77, 31); true when it was ended or
    /// its close begun.
    fn end_foreign(&self, id: &PlaceId, start: &StartHeld, reading: &AgentReading) -> bool {
        if reading.state != AgentState::Stopped {
            if !reading.quiet() {
                return false;
            }
            return self.close_for(id, start, CloseFor::Foreign).is_ok();
        }
        self.on_start(id, &start.identity, |held, index| {
            vec![Commit::of("v1.AgentGone").of_start(held, index)]
        });
        true
    }

    /// The stage whose start `start` delivered, its agent closed: ended as
    /// its delivery reads now, its deliverable at the branch's head (25,
    /// 40, 43).
    pub(crate) fn delivered_closed(&self, id: &PlaceId, start: &StartHeld) {
        let Some(held) = self.held(id) else {
            return;
        };
        let Some(index) = held.index_of(&start.identity) else {
            return;
        };
        let Ok(bound) = self.bound(&held.place) else {
            return;
        };
        let facts = self.facts(&held, &bound, Some(index));
        let state = delivered_state(&held, index, &facts);
        self.ended(id, &start.identity, state, facts.head, facts.report);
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
        self.on_start(id, &start.identity, |held, index| {
            vec![Commit::of("v1.AgentGone").of_start(held, index)]
        });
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
        let lines = self.made_of(id);
        self.act_on(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return (false, vec![]);
            };
            let stage = &held.stages[index];
            // A lost or hibernating stage has no agent to end, and ends at
            // its caller's finish (45, 109, 212).
            let lost = matches!(stage.state, StageState::Lost | StageState::Hibernating);
            let Some(start) = stage.start.as_ref().filter(|start| start.live || lost) else {
                return (false, vec![]);
            };
            let mut fact = Commit::of("v1.StageEnded")
                .of_start(held, index)
                .with("state", state)
                // The stage's delivery, or its caller's finish, lets go of
                // its count, so its next start counts afresh; any other end
                // keeps it.
                .with(
                    "counts_cleared",
                    state != StageState::Repeating
                        && matches!(state, StageState::Delivered | StageState::Finished),
                );
            if state == StageState::Repeating {
                return (true, vec![fact]);
            }
            let from = lines_from(Some(stage), start);
            let made = lines
                .iter()
                .skip(from)
                .map(|line| Made::read(line))
                .collect::<Vec<_>>();
            fact = fact.with(
                "end",
                StageEnd {
                    head: Some(head.clone()),
                    report: report.clone().map(Material::new),
                    made: made.into(),
                    ..StageEnd::default()
                },
            );
            let mut facts = vec![fact];
            // A statechart place is submitted once its run is over, never
            // at a session's delivery (111, 176).
            if index + 1 == held.stages.len()
                && held.place.materials.kind.lands
                && held.chart.is_none()
            {
                facts.push(Commit::of("v1.SubmissionDue").with("due", true));
            }
            (true, facts)
        })
        .unwrap_or(false)
    }

    /// An end flume asked for that the agent did not take, reported as a
    /// failure (31).
    pub(crate) fn failed_end(&self, id: &PlaceId, identity: &Identity, reason: &str) {
        let failure = format!("{identity} did not end when closed: {reason}");
        self.act_on(id, |held| {
            let facts = if held.failures.last() == Some(&failure) {
                vec![]
            } else {
                vec![Commit::of("v1.FailureRead").with("words", &failure)]
            };
            ((), facts)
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

/// Since when the agent of the stage at `index` of `held` asks a person,
/// as a settle read it; none once it asks no more.
fn asking_since(held: &HeldState, index: usize, since: Option<Seconds>) -> Commit {
    Commit::of("v1.AgentAsking")
        .of_start(held, index)
        .with_some("since", since)
}

/// Whether the agent of the stage at `index` of `held` worked past its
/// stage's limit.
fn past_limit(held: &HeldState, index: usize, past: bool) -> Commit {
    Commit::of("v1.AgentPastLimit")
        .of_start(held, index)
        .with("past", past)
}

/// Whether the stage at `index` of `held` stands stuck, or at work again.
fn stuck(held: &HeldState, index: usize, stuck: bool) -> Commit {
    Commit::of("v1.StageStuck")
        .of_stage(held, index)
        .with("stuck", stuck)
}

/// Since when the agent of the stage at `index` of `held` is quiet, none
/// where it is quiet no more; nothing where its start holds that already.
pub(crate) fn quiet_since(held: &HeldState, index: usize, since: Option<Seconds>) -> Vec<Commit> {
    let held_since = held.stages[index]
        .start
        .as_ref()
        .and_then(|start| start.first_quiet);
    if held.stages[index].start.is_none() || held_since == since {
        return vec![];
    }
    vec![Commit::of("v1.AgentQuiet")
        .of_start(held, index)
        .with_some("since", since)]
}
