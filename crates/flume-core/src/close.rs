//! The close of a start's agent: a side effect begun for the request it
//! serves, run beside the place's task, its outcome `AgentClosed` naming
//! the effect alone. Its conclusion, in the place's task, takes the next
//! step for that request from one table, read from the place's state; a
//! close that failed takes the step for its failure from the same table
//! (`a-side-effect-that-commits-as-it-runs-runs-again-in-its-places-task`).

use crate::machine::Outcome;
use crate::start::Starts as _;
use crate::{Commit, Engine};
use flume_seams::*;

/// The key of the close of the start `n` of the stage `stage` open on the
/// place `held`, where one is.
pub(crate) fn closing(held: &HeldState, stage: &str, n: u32) -> Option<String> {
    held.effects.iter().find_map(|(key, effect)| {
        matches!(&effect.act, EffectAct::Close { stage: closing, start, .. }
            if closing == stage && *start == n)
        .then(|| key.clone())
    })
}

impl Engine {
    /// Closes the agent of `start` for the request `serves`: begun, for
    /// the place's reaction to run beside its task and conclude there; its
    /// key, the key of a close of the same start already open, which runs
    /// on, or the store's words refusing its beginning.
    pub(crate) fn close_for(
        &self,
        place: &PlaceId,
        start: &StartHeld,
        serves: CloseFor,
    ) -> Result<String, String> {
        let read = self
            .held(place)
            .ok_or_else(|| format!("no place {place} stands on this host"))?;
        let index = read
            .index_of(&start.identity)
            .ok_or_else(|| format!("the agent {} is no start of {place}", start.identity))?;
        let stage = read.stages[index].name.clone();
        if let Some(key) = closing(&read, &stage, start.n) {
            return Ok(key);
        }
        let act = EffectAct::Close {
            stage,
            start: start.n,
            serves,
        };
        let key = self.begin(place, act, vec![]).ok_or_else(|| {
            self.take_refusal()
                .unwrap_or_else(|| format!("the close of {} was not begun", start.identity))
        })?;
        Ok(key)
    }

    /// Runs the close `key` of the agent of `start`, committing nothing:
    /// the terminal's close, which takes an agent it reads gone as closed;
    /// `AgentClosed`, or the terminal's words refusing it.
    pub(crate) fn run_close(&self, key: &str, start: &StartHeld) -> Outcome {
        match self.agent_on(start).close() {
            Closed::Refused { reason } => Outcome::failed(key, reason),
            Closed::Closed => Outcome::of(key, Commit::of("v1.AgentClosed")),
        }
    }

    /// The next step once the agent of the start `n` of the stage `stage`
    /// is closed, or read stopped with no close, for the request `serves`,
    /// read from the place's state: the one table of what follows a close.
    pub(crate) fn after_close(&self, place: &PlaceId, stage: &str, n: u32, serves: &CloseFor) {
        let Some(held) = self.held(place) else {
            return;
        };
        let Some(index) = held.stages.iter().position(|held| held.name == stage) else {
            return;
        };
        let Some(start) = held.stages[index]
            .start
            .clone()
            .filter(|start| start.n == n)
        else {
            return;
        };
        match serves {
            CloseFor::Stop | CloseFor::Drop | CloseFor::Done | CloseFor::Retry => {
                self.ended_by_caller(place, &start.identity);
                self.caller_step(place, serves, Some(stage));
            }
            CloseFor::Finish => self.finished(place, &start),
            CloseFor::Delivered => self.delivered_closed(place, &start),
            CloseFor::Foreign | CloseFor::Tidy => {
                self.on_start(place, &start.identity, |held, index| {
                    vec![Commit::of("v1.AgentGone").of_start(held, index)]
                });
                if *serves == CloseFor::Tidy {
                    self.tidy_place(place, &mut crate::Tidied::default());
                }
            }
            CloseFor::Session => self.session_closed(place, &start.identity),
            CloseFor::LetGo => {
                self.let_go_closed(place, index);
            }
            CloseFor::Hibernation => {
                self.hibernation_closed(place, index, &start.identity);
            }
            CloseFor::Spent => self.spent_closed(place, &start),
            CloseFor::SendBack => {
                self.on_start(place, &start.identity, |held, index| {
                    vec![Commit::of("v1.AgentGone").of_start(held, index)]
                });
                self.sent_back(place, Some(index));
            }
            CloseFor::Uncarried => self.uncarried_closed(place, index, &start),
            CloseFor::Unsettled => self.unsettled_closed(place, index, &start),
        }
    }

    /// The step once the close of the agent of the start `n` of the stage
    /// `stage` failed in the terminal's words `reason`, for the request
    /// `serves`: the failed end kept with the place; a hibernation's claim
    /// let go; a tidy's place kept while its agent is live. A caller's act
    /// is answered with the words.
    pub(crate) fn close_failed(
        &self,
        place: &PlaceId,
        stage: &str,
        n: u32,
        serves: &CloseFor,
        reason: &str,
    ) {
        let Some(held) = self.held(place) else {
            return;
        };
        let Some((index, start)) = held
            .stages
            .iter()
            .enumerate()
            .find(|(_, held)| held.name == stage)
            .and_then(|(index, held)| Some((index, held.start.clone()?)))
        else {
            return;
        };
        if start.n != n {
            return;
        }
        self.failed_end(place, &start.identity, reason);
        match serves {
            CloseFor::Hibernation => self.hibernation_refused(place, index, &start.identity),
            // A retry whose close failed records no answer: a claim it
            // stood on is let go.
            CloseFor::Retry => {
                let key = crate::acts::asked_retry(&held, Some(stage))
                    .and_then(|asked| asked.key.clone());
                if let Some(key) = key {
                    self.let_go_unanswered(place, &key);
                }
            }
            CloseFor::Tidy => {
                self.keep(
                    place,
                    Kept::AgentLive {
                        identity: start.identity.to_string(),
                    },
                    &mut crate::Tidied::default(),
                );
            }
            _ => {}
        }
    }

    /// The start under `identity` ended at its caller's stop, drop, done or
    /// retry, its agent closed or read stopped: a start still coming up
    /// never begun with what was read of it before its close, any other
    /// gone, its stage stopped where it had not ended.
    pub(crate) fn ended_by_caller(&self, place: &PlaceId, identity: &Identity) {
        self.on_start(place, identity, |held, index| {
            let stage = &held.stages[index];
            if stage.state == StageState::Starting {
                if let Some(end) = &stage.end {
                    return vec![Commit::of("v1.AgentNeverBegun")
                        .of_start(held, index)
                        .with("stopped", true)
                        .with("end", end)];
                }
            }
            let mut facts = vec![Commit::of("v1.AgentGone").of_start(held, index)];
            if stage.state.running() || stage.state == StageState::Starting {
                facts.push(Commit::of("v1.StageStopped").of_stage(held, index));
            }
            facts
        });
    }

    /// What follows the end of the place's agent at its caller's stop,
    /// drop, done or retry, or the caller's act where no agent was live: a
    /// stop's hibernation over, a drop's or a done's work over and the
    /// place settled, so its tidy begins, and a retry's stage started; a
    /// retry of a conversation reported lost carries the conversation of
    /// the start `lost`.
    pub(crate) fn caller_step(&self, place: &PlaceId, serves: &CloseFor, closed: Option<&str>) {
        match serves {
            CloseFor::Stop => {
                // An agent kept open whose close read hibernated, not yet
                // ended: its caller's stop is the cause now.
                self.stop_hibernated(place);
            }
            CloseFor::Drop | CloseFor::Done => {
                let over = if *serves == CloseFor::Drop {
                    Over::Dropped
                } else {
                    Over::Done
                };
                if self
                    .held(place)
                    .is_some_and(|held| held.phase == Phase::Live)
                {
                    self.over(place, over);
                }
                self.settle_place(place);
            }
            CloseFor::Retry => {
                self.retried(place, closed, None);
            }
            _ => {}
        }
    }
}
