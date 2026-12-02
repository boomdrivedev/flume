//! Side effects a place's act runs at once, each begun with its event and
//! ended with its outcome, so a restart finds one begun with no outcome and
//! runs it again (`an-act-is-done-only-after-its-event-is-committed`).

use crate::machine::Outcome;
use crate::start::Starts as _;
use crate::{Answer, Commit, Engine};
use flume_seams::*;

impl Engine {
    /// The outcome of the readiness `readiness` of the place `held`: its
    /// stage left waiting on readiness where it failed and the kind does
    /// not start unready, a launch's first stage held where a hold names
    /// it or it waits; and whether what follows it, `then`, goes on. With
    /// nothing to follow, as after a restart, the current stage waits where
    /// it has not started.
    pub(crate) fn readiness_ran(
        &self,
        held: &HeldState,
        readiness: &Readiness,
        then: Option<&ReadyThen>,
    ) -> (Commit, bool) {
        let ran = Commit::of("v1.ReadinessRan").with("readiness", readiness);
        let kind = &held.place.materials.kind;
        let failed = readiness.failed().is_some() && !kind.starts_unready;
        let state = match then {
            // A statechart place's first stage starts at its first tick.
            Some(ReadyThen::Launch) if kind.is_statechart() => None,
            Some(ReadyThen::Launch) => {
                let first = &kind.stages[0];
                let holds = held.hold_on(&first.name).is_some() || first.waits;
                if failed {
                    Some((0, StageState::WaitingOnReadiness))
                } else if holds {
                    Some((0, StageState::OnHold))
                } else {
                    None
                }
            }
            Some(ReadyThen::Retry { index, .. }) => {
                failed.then_some((*index, StageState::WaitingOnReadiness))
            }
            None => {
                let index = held.current.unwrap_or(0);
                let unstarted = held.stages.get(index).is_some_and(|stage| {
                    matches!(
                        stage.state,
                        StageState::NotReached | StageState::WaitingOnReadiness
                    )
                });
                (failed && unstarted).then_some((index, StageState::WaitingOnReadiness))
            }
        };
        match state {
            Some((index, state)) => (ran.with("index", index).with("state", state), false),
            None => (ran, true),
        }
    }

    /// What follows a readiness that passed: a launch's first stage
    /// started, or a statechart place's first tick, and a retry's stage
    /// started; none where the place's work is over, or a stop, a hold or
    /// another start reached the stage since the act began it. Gives the
    /// retry's answer (`a-readiness-runs-beside-its-places-task`).
    pub(crate) fn ready_then(&self, place: &PlaceId, then: &ReadyThen) -> Option<Answer> {
        let held = self.held(place)?;
        if held.phase != Phase::Live {
            return None;
        }
        match then {
            ReadyThen::Launch if held.chart.is_some() => {
                self.settle_place(place);
                None
            }
            ReadyThen::Launch => {
                let unreached = held.current.is_none()
                    && held
                        .stages
                        .first()
                        .is_some_and(|stage| stage.state == StageState::NotReached);
                let first = held.place.materials.kind.stages.first()?;
                if !unreached {
                } else if held.hold_on(&first.name).is_some() || first.waits {
                    // A hold asked while the readiness ran holds the first
                    // stage.
                    self.act_on(place, |held| {
                        ((), vec![Commit::of("v1.StageOnHold").of_stage(held, 0)])
                    });
                } else {
                    self.start_stage(place, 0, None);
                }
                None
            }
            ReadyThen::Retry { index, words, lost } => {
                let stage = held.stages.get(*index)?;
                let reached = matches!(stage.state, StageState::Stopped | StageState::OnHold)
                    || stage.start.as_ref().is_some_and(|start| start.live);
                if reached {
                    return None;
                }
                Some(self.retry_start(place, *index, words.clone(), lost.clone()))
            }
        }
    }

    /// Begins the side effect `act` of the place and hands it to the
    /// engine's effects, which run it beside the place's task and conclude
    /// it in the task: the words of its failure where it has failed by now,
    /// or of the store refusing its beginning; nothing where it succeeded or
    /// runs still.
    pub(crate) fn effect(&self, place: &PlaceId, act: EffectAct) -> Result<(), String> {
        let word = act.word();
        let key = self.begin(place, act, vec![]).ok_or_else(|| {
            self.take_refusal()
                .unwrap_or_else(|| format!("the {word} of {place} was not begun"))
        })?;
        self.dispatch(place, &key);
        match self.failure_of(place, &key) {
            Some(words) => Err(words),
            None => Ok(()),
        }
    }

    /// The words the effect `key` of the place failed in, where it is no
    /// longer open and failed.
    pub(crate) fn failure_of(&self, place: &PlaceId, key: &str) -> Option<String> {
        let read = self.held(place)?;
        if read.effects.contains_key(key) {
            return None;
        }
        self.failure_in(read.store_id()?, key)
    }

    /// The words the effect `key` of the place `id` in flume's store failed
    /// in, where it failed; read from its events, which a place its failure
    /// removed keeps.
    pub(crate) fn failure_in(&self, id: &str, key: &str) -> Option<String> {
        self.drive
            .events(id)
            .unwrap_or_default()
            .iter()
            .rev()
            .find(|event| event.name() == "v1.EffectFailed" && event.json()["effect"] == key)
            .map(|event| {
                event.json()["words"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            })
    }

    /// Runs `run`, the side effect `act` of the place, at once, in the
    /// place's task: begun with its event, run, and its outcome concluded;
    /// the words of its failure where it failed, or of the store refusing
    /// its beginning or its outcome.
    fn effect_at_once(
        &self,
        place: &PlaceId,
        act: EffectAct,
        run: impl FnOnce(&str) -> Outcome,
    ) -> Result<(), String> {
        let word = act.word();
        let key = self.begin(place, act, vec![]).ok_or_else(|| {
            self.take_refusal()
                .unwrap_or_else(|| format!("the {word} of {place} was not begun"))
        })?;
        let outcome = run(&key);
        let failed = outcome.failure();
        let concluded = self.conclude(place, outcome);
        match failed {
            Some(words) => Err(words),
            // An outcome the store refused leaves the effect open, for the
            // place's reaction to run again.
            None if !concluded => Err(self.take_refusal().unwrap_or_else(|| {
                format!("the outcome of the {word} of {place} was not committed")
            })),
            None => Ok(()),
        }
    }

    /// Confirms to the merge queue `queue` the outcome `submission` names,
    /// once flume acted on it, as the side effect `confirm`
    /// (`flume-confirms-an-outcome-only-once-it-acted-on-it`).
    pub(crate) fn confirm_outcome(&self, place: &PlaceId, submission: &str) -> Result<(), String> {
        let act = EffectAct::Confirm {
            submission: submission.to_string(),
        };
        self.effect(place, act)
    }

    /// Closes the agent of `start` through its terminal as the side effect
    /// `close`: begun, then closed, then `AgentClosed` naming it; or the
    /// effect failed in the terminal's words, which it gives.
    pub(crate) fn close_agent(&self, place: &PlaceId, start: &StartHeld) -> Result<(), String> {
        let read = self
            .held(place)
            .ok_or_else(|| format!("no place {place} stands on this host"))?;
        let index = read
            .index_of(&start.identity)
            .ok_or_else(|| format!("the agent {} is no start of {place}", start.identity))?;
        let act = EffectAct::Close {
            stage: read.stages[index].name.clone(),
            start: start.n,
        };
        self.effect_at_once(place, act, |key| self.run_close(place, key, start))
    }

    /// Runs the close `key` of the agent of `start`, committing nothing:
    /// the terminal's close, which takes an agent it reads gone as closed;
    /// `AgentClosed`, or the terminal's words refusing it.
    pub(crate) fn run_close(&self, place: &PlaceId, key: &str, start: &StartHeld) -> Outcome {
        if let Closed::Refused { reason } = self.agent_on(start).close() {
            return Outcome::failed(key, reason);
        }
        let closed = self.held(place).and_then(|read| {
            let index = read.index_of(&start.identity)?;
            Some(Commit::of("v1.AgentClosed").of_start(&read, index))
        });
        match closed {
            Some(closed) => Outcome::of(key, closed),
            None => Outcome::failed(
                key,
                format!("the agent {} is no start of {place}", start.identity),
            ),
        }
    }
}

/// Runs the confirm `key` of the outcome `submission` to `queue`,
/// committing nothing: `OutcomeConfirmed`, or the merge queue's words.
pub(crate) fn run_confirm(
    queue: &dyn MergeQueue,
    of: &PlaceRef,
    submission: &str,
    key: &str,
) -> Outcome {
    match queue.confirm(of, submission) {
        Confirmed::Confirmed => Outcome::of(key, Commit::of("v1.OutcomeConfirmed")),
        Confirmed::CouldNotRead { reason } => Outcome::failed(key, reason),
    }
}
