//! Side effects a place's act runs at once, each begun with its event and
//! ended with its outcome, so a restart finds one begun with no outcome and
//! runs it again (`an-act-is-done-only-after-its-event-is-committed`;
//! design 3, 5).

use crate::machine::Outcome;
use crate::start::Starts as _;
use crate::{Commit, Engine};
use flume_seams::*;

impl Engine {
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
        let key = self.begin(place, act, vec![]).ok_or_else(|| {
            self.take_refusal()
                .unwrap_or_else(|| format!("the agent {} was not closed", start.identity))
        })?;
        let outcome = self.run_close(place, &key, start);
        let failed = (outcome.name() == "v1.EffectFailed").then(|| {
            outcome
                .commit
                .field("words")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string()
        });
        self.conclude(place, outcome);
        match failed {
            Some(words) => Err(words),
            None => Ok(()),
        }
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
