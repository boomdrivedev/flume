//! Which commit of a place may go to the merge queue. [`may_send`] alone says
//! it, from what the place holds, and each way to the merge queue asks it: a
//! caller's retry, a move on a question, flume's own next step and a submit
//! that goes on after a stop. The commit is read only by what it answers, so
//! none of them reads the head for itself.

use crate::base::base_place;
use crate::machine::asks::runs::{finish_words, holds_for_word, owed_before_submission};
use crate::Engine;
use flume_seams::*;

/// The commit of a place that may go to the merge queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MaySend {
    /// The head of the place's branch.
    Head,
}

/// What of the place `held` may go to the merge queue now: its head, once
/// each stage that its kind names has delivered and its caller finished each
/// manual one that waits for that word; else why nothing may, naming the
/// stage. The kind's list of stages against those delivered decides it, and
/// never whether an agent is live, since none is between two stages. A base
/// place has no stage
/// (flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict,
/// a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn may_send(held: &HeldState) -> Result<MaySend, String> {
    let place = &held.place.id;
    if let Some(at) = stage_to_come(held) {
        let stage = &held.stages[at];
        let name = match &stage.session {
            Some(session) => &session.stage,
            None => &stage.name,
        };
        let ends = match stage.state {
            StageState::EndedShort => format!(
                ". It waits on an answer: where it owes nothing more, flume finish {place} --owes-nothing ends it"
            ),
            _ => String::new(),
        };
        return Err(format!(
            "not submitted: {name} is still to come. flume submits the place {place} by itself once each of its stages has delivered{ends}"
        ));
    }
    if let Some(at) = word_owed(held) {
        return Err(format!("not submitted: {}", finish_words(held, at)));
    }
    if held.chart.as_ref().is_some_and(|chart| !chart.over) {
        return Err(format!(
            "not submitted: the run of its statechart is not over. flume submits the place {place} by itself once it is"
        ));
    }
    Ok(MaySend::Head)
}

/// The index of the manual stage of `held` that delivered and whose word its
/// caller owes, before the stage after it or before the submission. None where
/// the close of its elaboration left it nothing more to do.
fn word_owed(held: &HeldState) -> Option<usize> {
    if crate::elaborations::runs_nothing_more(held) {
        return None;
    }
    (0..held.stages.len())
        .find(|at| holds_for_word(held, *at))
        .or_else(|| owed_before_submission(held))
}

/// The index of the first stage of `held` that its kind names and that has not
/// delivered, but for one that the close of its elaboration leaves out. A
/// statechart names its stages as its run goes, so there it is the first
/// session at work, and once the run is over the one that a retry took up
/// again.
pub(crate) fn stage_to_come(held: &HeldState) -> Option<usize> {
    if base_place(&held.place.kind) || crate::elaborations::runs_nothing_more(held) {
        return None;
    }
    let comes = |at: &usize| {
        let ended = matches!(
            held.stages[*at].state,
            StageState::Delivered | StageState::Finished
        );
        !ended
            && match &held.chart {
                Some(chart) if chart.over => crate::amendments::works_again(held, *at),
                Some(_) => crate::chart::is_at(held, *at),
                None => !crate::elaborations::passes(held, held.declared(*at)),
            }
    };
    (0..held.stages.len()).find(comes)
}

impl Engine {
    /// The commit that `may` names of `place`, as a submit gives it to the
    /// merge queue, or why it cannot be read: a base place's by its branch's
    /// name, at the revision where the merge queue says the branch lives, and
    /// any other's as its worktree has it.
    pub(crate) fn commit_to_send(
        &self,
        may: MaySend,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
    ) -> Result<SubmitHead, String> {
        let MaySend::Head = may;
        if base_place(&place.kind) {
            let head = self.base_place_head(place, queue).map_err(|reason| {
                format!("the head of {} could not be read: {reason}", place.branch)
            })?;
            return Ok(SubmitHead::Branch {
                branch: place.branch.clone(),
                revision: head,
            });
        }
        let head = self.history.head(&place.repository, &place.branch);
        Ok(SubmitHead::Worktree {
            head: head.unwrap_or_else(|| place.base_revision.clone()),
        })
    }

    /// The commit of `held` that may be sent now, or that may be once its
    /// stages are over; none where the branch is gone, or why it cannot be
    /// read. What a landing is compared with, so that the submission after it
    /// is made of that same commit.
    pub(crate) fn may_come(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
    ) -> Result<Option<Revision>, String> {
        match may_send(held) {
            Ok(MaySend::Head) | Err(_) => self.head_held(&held.place, queue),
        }
    }

    /// Whether an entry made at `made_at` holds another commit of `held` than
    /// the one that may be sent now, or why that one cannot be read. No while
    /// nothing may be sent.
    pub(crate) fn made_of_another(
        &self,
        held: &HeldState,
        made_at: &Revision,
        queue: &dyn MergeQueue,
    ) -> Result<bool, String> {
        if may_send(held).is_err() {
            return Ok(false);
        }
        let now = self.may_come(held, queue)?;
        Ok(now.is_some_and(|now| now != *made_at))
    }
}
