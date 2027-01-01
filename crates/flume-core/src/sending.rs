//! Which commit of a place may go to the merge queue. [`may_send`] alone says
//! it, from what the place holds, and each way to the merge queue asks it: a
//! caller's retry, a move on a question, flume's own next step and a submit
//! that goes on after a stop. The commit is read only by what it answers, so
//! none of them reads the head for itself.

use crate::base::base_place;
use crate::machine::asks::runs::{
    finish_words, holds_for_word, last_word, owed_before_submission, word_given, WordPassed,
};
use crate::Engine;
use flume_seams::*;

/// The commit of a place that may go to the merge queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MaySend {
    /// The head of the place's branch.
    Head,
    /// This commit alone, which the word of the caller holds for, while the
    /// branch stands at it.
    Word(Revision),
}

/// What of the place `held` may go to the merge queue now: its head, once
/// each stage that its kind names has delivered and its caller finished each
/// manual one that waits for that word; else why nothing may, naming the
/// stage. Where the last of them waited for the word, that holds for the commit
/// it was given at alone ([`Engine::word_passed`]). The kind's list of stages
/// against those delivered decides it, and never whether an agent is live,
/// since none is between two stages. A base place has no stage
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
    Ok(match word_given(held) {
        Some((_, given)) => MaySend::Word(given.clone()),
        None => MaySend::Head,
    })
}

/// The index of the manual stage of `held` that delivered and whose word its
/// caller owes, before the stage after it or before the submission. Where the
/// close of its elaboration left it nothing more to do, only one whose word a
/// later commit passed.
fn word_owed(held: &HeldState) -> Option<usize> {
    if crate::elaborations::runs_nothing_more(held) {
        let given = |at: &usize| held.stages[*at].start.as_ref()?.word_at.as_ref();
        return owed_before_submission(held).filter(|at| given(at).is_some());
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
        let head = head.unwrap_or_else(|| place.base_revision.clone());
        match may {
            MaySend::Word(given) if given != head => Err(format!(
                "a commit came after your word: it was given at {given}, and the branch {} stands at {head}",
                place.branch
            )),
            MaySend::Word(_) | MaySend::Head => Ok(SubmitHead::Worktree { head }),
        }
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
            Ok(MaySend::Head | MaySend::Word(_)) | Err(_) => self.head_held(&held.place, queue),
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
        match may_send(held) {
            Err(_) => Ok(false),
            Ok(MaySend::Word(given)) => Ok(given != *made_at),
            Ok(MaySend::Head) => {
                let now = self.head_held(&held.place, queue)?;
                Ok(now.is_some_and(|now| now != *made_at))
            }
        }
    }

    /// Whether `entry` of the place's branch on its base is of a commit that
    /// its caller's last word does not hold for, so that it is no submission of
    /// the place, whoever sent it: neither the commit of that word nor one that
    /// this holds. An entry whose end the place has, one from before its
    /// submission and one that names no head are none
    /// (a-stages-end-takes-the-policy-auto-or-manual).
    pub(crate) fn is_past_word(&self, held: &HeldState, entry: &Submission) -> bool {
        let (ours, place) = (&held.submission, &held.place);
        let ended = ours.id.as_ref() == Some(&entry.id) && ours.verdict.is_some();
        let Some((given, made)) = last_word(held).zip(entry.head.as_ref()) else {
            return false;
        };
        !ended
            && entry.target == place.base
            && ours.before.as_ref() != Some(&entry.id)
            && !self.covers(place, given, made)
    }

    /// Whether the branch of `held`, read anew, stands at the commit that its
    /// caller's word holds for, so that this one may be sent whatever else the
    /// merge queue has of the place; or why the head cannot be read.
    pub(crate) fn stands_at_word(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
    ) -> Result<bool, String> {
        let Some((_, given)) = word_given(held) else {
            return Ok(false);
        };
        self.history.anew();
        Ok(self.head_held(&held.place, queue)?.as_ref() == Some(given))
    }

    /// Whether a word that was given at the commit `given` holds for `made`: that
    /// commit, or one before it.
    pub(crate) fn covers(&self, place: &PlaceRecord, given: &Revision, made: &Revision) -> bool {
        let shared = || self.history.merge_base(&place.repository, given, made);
        given == made || shared().as_ref() == Some(made)
    }

    /// Whether a commit came after the word that the place's submission goes
    /// by, or why the head cannot be read. The place then waits for its
    /// caller's finish again, which this writes.
    pub(crate) fn word_passed(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
    ) -> Result<bool, String> {
        let Some((index, given)) = word_given(held).filter(|_| may_send(held).is_ok()) else {
            return Ok(false);
        };
        // Read anew, since a settle keeps what it read of the head.
        self.history.anew();
        match self.head_held(&held.place, queue)? {
            Some(head) if head != *given => Ok(self
                .ask(&held.place.id, WordPassed { index, head })
                .unwrap_or(false)),
            _ => Ok(false),
        }
    }
}
