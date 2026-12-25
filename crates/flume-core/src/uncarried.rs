//! A carried start that does not begin: where a start that carries the
//! conversation of its stage's agent stopped at its account's usage limit
//! would be read never begun, at its agent's stop, at the stage's limit
//! or on a prompt it did not receive, it is recorded so on the place with
//! what happened, its agent is sent nothing more, and once quiet it is
//! ended and its stage started afresh with flume's words after the start
//! that stopped, or after a lost conversation with its retry's words, or
//! after a hibernated agent with its resume's words, carrying nothing
//! (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
//! No end is delivered of it, no caller is waited on and no bound of the
//! kind's counted.

use crate::start::{StartReason, Starts};
use crate::{Engine, Step};
use flume_seams::*;

/// What happened to a carried start whose agent stopped before it said it
/// started.
pub(crate) const ENDED_FIRST: &str =
    "the start that carried its conversation ended before it said it started";

/// What happened to a carried start whose agent did not say it started by
/// the stage's limit.
pub(crate) const NOT_BY_THE_LIMIT: &str =
    "the start that carried its conversation did not say it started by the stage's limit";

/// What happened to a carried start whose agent did not receive its
/// prompt.
pub(crate) const NOT_RECEIVED: &str =
    "the start that carried its conversation did not receive its prompt";

/// Whether `start` carries its stage's conversation.
pub(crate) fn carries(start: &StartHeld) -> bool {
    start
        .conversation
        .as_ref()
        .is_some_and(|conversation| conversation.carried)
}

/// The words a carried start that did not begin was recorded with, none
/// where it was not.
pub(crate) fn uncarried<'a>(held: &'a HeldState, start: &StartHeld) -> Option<&'a str> {
    held.uncarried
        .iter()
        .find(|read| read.stage == start.identity.stage && read.start == start.n)
        .map(|read| read.words.as_str())
}

/// The wait of a stage whose carried start `start` did not begin: after
/// the start whose agent stopped at its account's usage limit, was
/// reported lost or hibernated, for the same cause, carrying nothing,
/// with `why`. A resume names the hibernated agent by its whole identity,
/// the resume before its own among it.
pub(crate) fn after_uncarried(start: &StartHeld, why: String) -> Option<CarryFrom> {
    let conversation = start.conversation.as_ref()?;
    let resume = match conversation.cause {
        CarryCause::Hibernated => start.identity.resume.saturating_sub(1),
        _ => 0,
    };
    Some(CarryFrom {
        start: Identity {
            start: conversation.from,
            resume,
            ..start.identity.clone()
        },
        cause: conversation.cause,
        carry: false,
        why: Some(why),
        resumed_by: None,
    })
}

/// The words the fresh start after the carried start `start` that did not
/// begin is given, as its cause has them: [`StartReason::Spent`]'s after
/// a spent agent; after a lost conversation, the retry's words the
/// carried start was given, which its claim puts after
/// [`StartReason::Lost`]'s; after a resume, the resume's words, which its
/// claim puts after [`StartReason::Hibernated`]'s.
pub(crate) fn words_after(start: &StartHeld) -> Option<String> {
    match start
        .conversation
        .as_ref()
        .map(|conversation| conversation.cause)
    {
        Some(CarryCause::Lost) => start.words.clone(),
        Some(CarryCause::Hibernated) => {
            start.resumes.last().and_then(|resume| resume.words.clone())
        }
        _ => Some(StartReason::Spent.words()),
    }
}

impl Engine {
    /// The carried start `start` of the stage at `index` read as not
    /// begun, as `words` say: recorded on the place once; once its agent
    /// is quiet, at once where it stopped, the agent ended and the stage
    /// started afresh after the start whose agent stopped at its
    /// account's usage limit or whose conversation was lost, carrying
    /// nothing, with the words its cause gives ([`words_after`]); true
    /// when the stage moved.
    pub(crate) fn read_uncarried(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        words: &str,
    ) -> bool {
        let now = self.host.now();
        let Some(words) = self.update(id, |held| {
            if let Some(read) = uncarried(held, start) {
                return Step::Keep(read.to_string());
            }
            held.uncarried.push(UncarriedStart {
                stage: held.stages[index].name.clone(),
                start: start.n,
                at: now,
                words: words.to_string(),
            });
            Step::Write(words.to_string())
        }) else {
            return false;
        };
        let reading = self.read_agent(id, start);
        if !reading.quiet() {
            return false;
        }
        let identity = &start.identity;
        if reading.state != AgentState::Stopped {
            if let Closed::Refused { reason } = self.agent_on(start).close() {
                self.failed_end(id, identity, &reason);
                return false;
            }
        }
        let again = words_after(start);
        let carry = after_uncarried(start, words);
        {
            let _room = self.host.room();
            let order = self.queue().next_order();
            self.wait_or_due(id, index, |held| {
                let Some(at) = held.index_of(identity) else {
                    return Step::Keep(());
                };
                let stage = &mut held.stages[at];
                if let Some(start) = stage.start.as_mut() {
                    start.first_quiet = None;
                    start.past_limit = false;
                }
                stage.state = StageState::WaitingForRoom;
                stage.end = None;
                stage.room = Some(RoomWait {
                    order,
                    words: again.clone(),
                    carry: carry.clone(),
                    ..RoomWait::default()
                });
                Step::Write(())
            });
        }
        // The ended agent's exit its watch heard is written once its stage
        // no longer runs it, so it holds no room and no place.
        self.record_of(id, Some(identity));
        self.start_stage(id, index, again);
        true
    }
}
