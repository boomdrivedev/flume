//! How the elaboration that a place runs stands, as status and the place's
//! line give it: its agent works, it waits on the person, it is open and idle
//! since a time, or it was closed
//! (an-elaboration-stays-open-until-it-is-closed,
//! rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).

use crate::chart::first_at;
use crate::held::waiting_now;
use crate::line::SEPARATOR;
use crate::round::{idle_since, waits_on_round};
use crate::talk_round::open_talk;
use crate::{ElaborationStands, ElaborationStatus, Engine};
use flume_seams::*;

impl Engine {
    /// The elaboration of the place `held` as it stands, none for a place of
    /// none. `waits` says that a terminal reads the agent of a talk waiting for
    /// input, which the held state does not say of a talk that never
    /// hibernates.
    pub(crate) fn elaboration_status(
        &self,
        held: &HeldState,
        waits: bool,
    ) -> Option<ElaborationStatus> {
        let id = held.place.elaboration.clone()?;
        let kept = self.rounds_kept(held);
        let mut status = ElaborationStatus {
            id,
            stands: ElaborationStands::Works,
            since: None,
            waiting: vec![],
            untold: kept.untold,
            unread: kept.unread,
            closed_by: None,
        };
        if let Some(closed) = &held.closed {
            status.stands = ElaborationStands::Closed;
            status.since = Some(closed.at);
            status.closed_by.clone_from(&closed.by);
            // They went with the talk.
            status.untold.clear();
            status.unread = None;
            return Some(status);
        }
        if held.phase != Phase::Live {
            return Some(status);
        }
        let on_round = |held: &HeldState, index| {
            waits_on_round(held, index) && idle_since(held, index).is_none()
        };
        let idles = |held: &HeldState, index| idle_since(held, index).is_some();
        if let Some(index) = first_at(held, on_round) {
            let round = held.stages[index].round.clone().unwrap_or_default();
            status.stands = ElaborationStands::Waits;
            status.since = Some(round.since);
            status.waiting = round.waiting;
        } else if let Some(waiting) = waiting_now(held, None) {
            status.stands = ElaborationStands::Waits;
            status.since = waiting.on.since;
        } else if let Some(index) = first_at(held, idles) {
            status.stands = ElaborationStands::Idle;
            status.since = idle_since(held, index);
        } else if let Some(index) = open_talk(held) {
            let stage = &held.stages[index];
            let start = stage.start.as_ref()?;
            let asleep = start.hibernated.as_ref().map(|of| of.since);
            let quiet = asleep.or(start.first_quiet);
            if waits || quiet.is_some() {
                status.stands = match kept.waits.is_empty() {
                    true => ElaborationStands::Idle,
                    false => ElaborationStands::Waits,
                };
                status.since = quiet.max(kept.answered_at);
                status.waiting = kept.waits;
            }
        }
        Some(status)
    }
}

/// The state `state` of a live place's line, as [`crate::line::state_words`]
/// gives it, with how its elaboration stands: in place of the words of an agent
/// that is asleep or in conversation, and beside any others once it was closed.
pub(crate) fn state_with(state: String, of: Option<&ElaborationStatus>) -> String {
    let Some(of) = of else {
        return state;
    };
    let quiet = [
        "in conversation",
        "hibernating",
        "waits on the person's round",
    ];
    match of.stands {
        ElaborationStands::Closed => format!("{state}{SEPARATOR}{}", of.words()),
        ElaborationStands::Waits | ElaborationStands::Idle if quiet.contains(&state.as_str()) => {
            of.words()
        }
        _ => state,
    }
}
