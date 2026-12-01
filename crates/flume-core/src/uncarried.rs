//! A carried start that does not begin (146, 161, 179; S79): where a
//! start that carries the conversation of its stage's agent stopped at
//! its account's usage limit would be read never begun, at its agent's
//! stop, at the stage's limit or on a prompt it did not receive, it is
//! recorded so on the place with what happened, its agent is sent nothing
//! more, and once quiet it is ended and its stage started afresh with
//! flume's words after the start that stopped, or after a lost
//! conversation with its retry's words, or after a hibernated agent with
//! its resume's words, carrying nothing. No end is delivered of it, no
//! caller is waited on and no bound of the kind's counted (31, 35, 112,
//! 213).

use crate::start::{StartReason, Starts};
use crate::{Commit, Decision, Engine};
use flume_seams::*;

/// What happened to a carried start whose agent stopped before it said it
/// started (146, S79).
pub(crate) const ENDED_FIRST: &str =
    "the start that carried its conversation ended before it said it started";

/// What happened to a carried start whose agent did not say it started by
/// the stage's limit (35, 146).
pub(crate) const NOT_BY_THE_LIMIT: &str =
    "the start that carried its conversation did not say it started by the stage's limit";

/// What happened to a carried start whose agent did not receive its
/// prompt (38, 146).
pub(crate) const NOT_RECEIVED: &str =
    "the start that carried its conversation did not receive its prompt";

/// Whether `start` carries its stage's conversation (179).
pub(crate) fn carries(start: &StartHeld) -> bool {
    start
        .conversation
        .as_ref()
        .is_some_and(|conversation| conversation.carried)
}

/// The words a carried start that did not begin was recorded with, none
/// where it was not (146).
pub(crate) fn uncarried<'a>(held: &'a HeldState, start: &StartHeld) -> Option<&'a str> {
    held.uncarried
        .iter()
        .find(|read| read.stage == start.identity.stage && read.start == start.n)
        .map(|read| read.words.as_str())
}

/// The wait of a stage whose carried start `start` did not begin: after
/// the start whose agent stopped at its account's usage limit, was
/// reported lost or hibernated, for the same cause, carrying nothing, with
/// `why`. A resume names the hibernated agent by its whole identity, the
/// resume before its own among it (146, 179, 213).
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
/// begin is given, as its cause has them: [`StartReason::Spent`]'s after a
/// spent agent; after a lost conversation, the retry's words the carried
/// start was given, which its claim puts after [`StartReason::Lost`]'s;
/// after a resume, the resume's words, which its claim puts after
/// [`StartReason::Hibernated`]'s (49, 146, 179, 213).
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
    /// started afresh after the start whose agent stopped at its account's
    /// usage limit or whose conversation was lost, carrying nothing, with
    /// the words its cause gives ([`words_after`]); true when the stage
    /// moved (31, 35, 112, 146, 179).
    pub(crate) fn read_uncarried(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        words: &str,
    ) -> bool {
        let now = self.host.now();
        let Some(words) = self.decide(id, Commit::of("v1.StartUncarried"), |held| {
            if let Some(read) = uncarried(held, start) {
                return Decision::Keep(read.to_string());
            }
            held.uncarried.push(UncarriedStart {
                stage: held.stages[index].name.clone(),
                start: start.n,
                at: now,
                words: words.to_string(),
            });
            Decision::Commit(words.to_string())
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
            self.decide(id, Commit::of("v1.StartUncarried"), |held| {
                let Some(at) = held.index_of(identity) else {
                    return Decision::Keep(());
                };
                let stage = &mut held.stages[at];
                if let Some(start) = stage.start.as_mut() {
                    start.live = false;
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
                Decision::Commit(())
            });
        }
        self.start_stage(id, index, again);
        true
    }
}
