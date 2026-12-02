//! Side effects a place's act begins, each begun with its event and ended
//! with its outcome, so a restart finds one begun with no outcome and runs
//! it again (`an-act-is-done-only-after-its-event-is-committed`).

use crate::machine::Outcome;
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
            Some(ReadyThen::Retry { stage }) => held
                .stages
                .iter()
                .position(|held| &held.name == stage)
                .filter(|_| failed)
                .map(|index| (index, StageState::WaitingOnReadiness)),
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
            ReadyThen::Retry { stage: name } => {
                let index = held.stages.iter().position(|stage| &stage.name == name)?;
                let stage = &held.stages[index];
                let reached = matches!(stage.state, StageState::Stopped | StageState::OnHold)
                    || stage.start.as_ref().is_some_and(|start| start.live);
                if reached {
                    return None;
                }
                // The retry's words, from its `RetryAsked`, after the
                // question its stop-short asked.
                let words = crate::acts::asked_retry(&held, Some(name))
                    .and_then(|retry| retry.words.clone());
                let words = crate::acts::answered(stage, words);
                let lost = crate::acts::lost_at(&held, index);
                Some(self.retry_start(place, index, words, lost))
            }
        }
    }

    /// Begins the side effect `act` of the place, which the place's
    /// reaction runs beside its task and concludes in the task; nothing
    /// where the same effect is open; or the store's words refusing its
    /// beginning.
    pub(crate) fn effect(&self, place: &PlaceId, act: EffectAct) -> Result<(), String> {
        // The same effect open runs on: a reaction begins it once.
        if self
            .held(place)
            .is_some_and(|held| held.effects.values().any(|open| open.act == act))
        {
            return Ok(());
        }
        let word = act.word();
        self.begin(place, act, vec![]).ok_or_else(|| {
            self.take_refusal()
                .unwrap_or_else(|| format!("the {word} of {place} was not begun"))
        })?;
        Ok(())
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
            .find_map(|event| match event {
                Event::EffectFailed(failed) if *failed.effect == key => {
                    Some(failed.words.to_string())
                }
                _ => None,
            })
    }

    /// The words the first effect `first` the place `id` in flume's store
    /// began failed in, where it failed: a launch's make among them, which
    /// leaves its place gone.
    pub(crate) fn first_failure_of(&self, id: &str, first: First) -> Option<String> {
        let key = self
            .drive
            .events(id)
            .unwrap_or_default()
            .iter()
            .find_map(|event| match (event, first) {
                (Event::EffectBegun(begun), First::Make) => match &begun.effect {
                    v1::Effect::Make { key } => Some(key.to_string()),
                    _ => None,
                },
                (Event::EffectBegun(begun), First::OpenBranch) => match &begun.effect {
                    v1::Effect::OpenBranch { key, .. } => Some(key.to_string()),
                    _ => None,
                },
                _ => None,
            })?;
        self.failure_in(id, &key)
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

/// The first effect of a place whose failure a launch reads: its make, or
/// a base place's branch's open.
#[derive(Clone, Copy, Debug)]
pub(crate) enum First {
    Make,
    OpenBranch,
}
