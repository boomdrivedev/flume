//! Side effects a place's act runs at once, each begun with its event and
//! ended with its outcome, so a restart finds one begun with no outcome and
//! runs it again (`an-act-is-done-only-after-its-event-is-committed`;
//! design 3, 5).

use crate::machine::Outcome;
use crate::start::Starts as _;
use crate::{Commit, Engine};
use flume_seams::*;

impl Engine {
    /// Runs `run`, the side effect `act` of the place, at once: begun with
    /// its event, run, and its outcome concluded against the place's
    /// state; the words of its failure where it failed, or of the store
    /// refusing its beginning (design 3, 5).
    pub(crate) fn effect(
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
        self.conclude(place, outcome);
        match failed {
            Some(words) => Err(words),
            None => Ok(()),
        }
    }

    /// Confirms to the merge queue `queue` the outcome `submission` names,
    /// once flume acted on it, as the side effect `confirm`
    /// (`flume-confirms-an-outcome-only-once-it-acted-on-it`).
    pub(crate) fn confirm_outcome(
        &self,
        place: &PlaceId,
        queue: &dyn MergeQueue,
        of: &PlaceRef,
        submission: &str,
    ) -> Result<(), String> {
        let act = EffectAct::Confirm {
            submission: submission.to_string(),
        };
        self.effect(place, act, |key| run_confirm(queue, of, submission, key))
    }

    /// Closes the agent of `start` through its terminal as the side effect
    /// `close`: begun, then closed, then `AgentClosed` naming it; or the
    /// effect failed in the terminal's words, which it gives (31, 51).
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
        self.effect(place, act, |key| self.run_close(place, key, start))
    }

    /// Runs the close `key` of the agent of `start`, committing nothing:
    /// the terminal's close, which takes an agent it reads gone as closed;
    /// `AgentClosed`, or the terminal's words refusing it (31; design 5).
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
