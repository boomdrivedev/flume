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

use crate::start::StartReason;
use crate::{Commit, Engine};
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
        let _ = now;
        let recorded = self.act_on(id, |held| {
            if uncarried(held, start).is_some() {
                return ((), vec![]);
            }
            (
                (),
                vec![Commit::of("v1.StartUncarried")
                    .of_start(held, index)
                    .with("words", words)],
            )
        });
        if recorded.is_none() {
            return false;
        }
        let reading = self.read_agent(id, start);
        if !reading.quiet() {
            return false;
        }
        if reading.state != AgentState::Stopped {
            return self.close_for(id, start, CloseFor::Uncarried).is_ok();
        }
        self.uncarried_closed(id, index, start);
        true
    }

    /// The carried start `start` of the stage at `index` read as not begun,
    /// its agent closed or read stopped: the stage started afresh after
    /// it, carrying nothing, with the words its cause gives, the reading's
    /// words as its record holds them (31, 35, 112, 146, 179).
    pub(crate) fn uncarried_closed(&self, id: &PlaceId, index: usize, start: &StartHeld) {
        let identity = &start.identity;
        let Some(words) = self
            .held(id)
            .and_then(|held| uncarried(&held, start).map(str::to_string))
        else {
            return;
        };
        let again = words_after(start);
        let carry = after_uncarried(start, words);
        {
            let _room = self.host.room();
            let order = self.queue().next_order();
            self.on_start(id, identity, |held, at| {
                vec![Commit::of("v1.StageRequeued").of_start(held, at).with(
                    "room",
                    RoomWait {
                        order,
                        words: again.clone(),
                        carry: carry.clone(),
                        ..RoomWait::default()
                    },
                )]
            });
        }
        self.start_stage(id, index, again);
    }
}
