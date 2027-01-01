//! What a drop takes back of the merge queue. Whoever drops a place is done
//! with it, so nothing of it lands afterwards, and no queue holds it
//! (a-drop-or-a-done-makes-the-work-over).
//!
//! The drop asks the merge queue, through its seam, to withdraw each entry of
//! the place before the place's end is written. A submission that landed first
//! is the place's landing, and the place is over as landed, where the branch
//! holds nothing past it; else the drop stands, and the submission's end alone
//! says that it landed
//! (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
//! What the merge queue did not take out then is owed: the drop stands, the
//! place is kept with words that say so, and each settle asks again until the
//! queue holds nothing of it. The open submission and the open take in the
//! place's own state say what is owed, so a restart asks it too.

use crate::base::{submission_open, waits_after_refusal};
use crate::machine::asks::merges::{EntryPastWord, LeftSubmissionEnded, PastWordEnded};
use crate::machine::asks::requests::WithdrawBegins;
use crate::machine::asks::runs::sent_past_word;
use crate::submit::ended_as;
use crate::take::{read_of, Read};
use crate::Engine;
use flume_seams::*;

/// What an entry of the merge queue is to its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    Submission,
    Earlier,
    Take,
}

/// What became of an entry once its withdrawal was asked.
enum Left {
    /// It left its queue, and this is its end.
    Ended(Verdict),
    /// The merge queue holds no record of it.
    NoRecord,
    /// The merge queue holds it still, or did not answer, as these words say.
    Owed(String),
}

impl Engine {
    /// Asks the merge queue to withdraw each entry of the live place `held`,
    /// which its caller drops, and answers the commit of its submission where
    /// that landed first. The withdrawal begins by its event, and the error is
    /// why the store refused that, with nothing withdrawn
    /// (an-act-is-done-only-after-its-event-is-committed). What the merge
    /// queue did not take out is no error: the drop stands, and the place's
    /// tidy asks again.
    pub(crate) fn withdraw_for_drop(&self, held: &HeldState) -> Result<Option<Revision>, String> {
        let (place, ours) = (&held.place, &held.submission);
        let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
            return Ok(None);
        };
        // One that flume holds no id of: the branch's newest entry names it.
        let unnamed = ours.cut_off
            || waits_after_refusal(held)
            || (submission_open(held) && ours.id.is_none());
        let entries = self.entries(held, queue.as_ref());
        if !place.kind.lands || (entries.is_empty() && !unnamed) {
            return Ok(None);
        }
        self.ask_or_why(&place.id, WithdrawBegins)?;
        // A landing that is not known to hold the whole branch leaves the drop
        // as it was asked.
        let whole = |at: Option<&Revision>| {
            let at = at.or(ours.sent.as_ref());
            self.holds_more(held, queue.as_ref(), at) == Ok(false)
        };
        let mut landed = None;
        for (of, id) in entries {
            let left = self.leaves(place, queue.as_ref(), of, &id);
            if let (Of::Submission, Left::Ended(Verdict::Landed { commit, .. })) = (of, left) {
                landed = Some(commit);
            }
        }
        if landed.is_some() || !unnamed {
            return Ok(landed.filter(|_| whole(None)));
        }
        let SubmissionRead::Found { submission } = self.read_over(held, queue.as_ref()) else {
            return Ok(None);
        };
        if ours.before.as_ref() == Some(&submission.id) {
            return Ok(None);
        }
        if let SubmissionState::Landed { commit } = submission.state {
            return Ok(whole(submission.head.as_ref()).then_some(commit));
        }
        if !in_queue(&submission.state) {
            return Ok(None);
        }
        match self.leaves(place, queue.as_ref(), Of::Submission, &submission.id) {
            Left::Ended(Verdict::Landed { commit, .. }) => {
                Ok(whole(submission.head.as_ref()).then_some(commit))
            }
            _ => Ok(None),
        }
    }

    /// Asks again the withdrawal of each entry that the dropped place `held`
    /// has in the merge queue, and records the end of each that left it.
    /// Otherwise the words that say what is still owed, while which the place
    /// is not tidied. A place with nothing open asks the merge queue nothing.
    pub(crate) fn withdrawal_owed(&self, held: &HeldState) -> Option<String> {
        let (place, ours) = (&held.place, &held.submission);
        if !place.kind.lands {
            return None;
        }
        let queue = self.bound(place).ok()?.merge_queue?;
        if ours.submitting && !ours.cut_off {
            return Some(
                "the merge queue has not answered the submit that flume made of it, so its withdrawal is still owed".into(),
            );
        }
        for (of, id) in self.entries(held, queue.as_ref()) {
            match self.leaves(place, queue.as_ref(), of, &id) {
                Left::Owed(words) => return Some(words),
                Left::Ended(verdict) if of == Of::Submission => {
                    if let Some(words) = self.left_ended(held, verdict) {
                        return Some(words);
                    }
                }
                Left::Ended(_) | Left::NoRecord => {}
            }
        }
        // The ends of the earlier ones and of the take are recorded as a
        // landed place's are.
        match ours.earlier.is_empty() && !held.take.open() {
            true => None,
            false => self.still_queued(held),
        }
    }

    /// Withdraws the newest entry of the branch of the dropped place `held`,
    /// as its tidy `read` it, where the queue holds it and the place's state
    /// names none: one that an intake made of the place's request, one of a
    /// submit that was cut off, or one that a hand submitted. Otherwise the
    /// words that say what is still owed.
    pub(crate) fn withdraw_newest(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        read: SubmissionRead,
    ) -> Option<String> {
        let (place, ours) = (&held.place, &held.submission);
        let waits = submission_open(held) && ours.id.is_none();
        let request = ours.request.as_ref().filter(|_| waits);
        let newest = match read {
            SubmissionRead::Found { submission }
                if ours.before.as_ref() != Some(&submission.id) =>
            {
                Some(submission)
            }
            _ => None,
        };
        let own = |entry: &Submission| request.is_some() && entry.request.as_ref() == request;
        let Some(newest) = newest.filter(|newest| own(newest) || in_queue(&newest.state)) else {
            // No intake took the request in yet, and the merge queue withdraws
            // an entry alone.
            return match queue.read_request(&place.place_ref(), request?) {
                RequestRead::Held => Some(format!(
                    "the merge queue has not taken in the request {} yet, so its withdrawal is still owed",
                    request?
                )),
                RequestRead::NotHeld { .. } => None,
                RequestRead::CouldNotRead { reason } => Some(format!(
                    "the withdrawal of the request {} is still owed: {reason}",
                    request?
                )),
            };
        };
        match self.leaves(place, queue, Of::Submission, &newest.id) {
            Left::Owed(words) => Some(words),
            Left::Ended(verdict) if own(&newest) => self.left_ended(held, verdict),
            Left::Ended(_) | Left::NoRecord => None,
        }
    }

    /// The merge queue has `entry` of the live place `id` at a commit that its
    /// caller's word does not hold for ([`Engine::is_past_word`]), made by the
    /// submit that `asked` names where one is being made. flume takes it out of
    /// the queue again, and the place waits for the word again where its branch
    /// left the commit of that one. True when it changed something, or why the
    /// store refused it
    /// (a-stages-end-takes-the-policy-auto-or-manual).
    pub(crate) fn taken_past_word(
        &self,
        id: &PlaceId,
        queue: &dyn MergeQueue,
        entry: &Submission,
        asked: Option<u32>,
    ) -> Result<bool, String> {
        self.history.anew();
        let read = self.store.read(id);
        // A branch that is gone left the word's commit too.
        let head = read.and_then(|read| {
            let head = self.head_held(&read.state.place, queue).ok()?;
            head.or_else(|| entry.head.clone())
        });
        let entry = entry.clone();
        let wrote = self.ask_or_why(id, EntryPastWord { entry, head, asked })?;
        Ok(self.withdraw_past_word(id, queue) || wrote == Some(true))
    }

    /// Asks the merge queue to withdraw the place's submission of a commit that
    /// its caller's word does not hold for, and records what it ended as, a
    /// landing that came first among them, which ends nothing of the place.
    /// While the queue holds it, the next settle asks again. True when its end
    /// was recorded now.
    pub(crate) fn withdraw_past_word(&self, id: &PlaceId, queue: &dyn MergeQueue) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let (place, ours) = (&read.state.place, &read.state.submission);
        let past = sent_past_word(&read.state).filter(|_| submission_open(&read.state));
        let past = past.is_some_and(|(sent, given)| !self.covers(place, given, sent));
        let Some(entry) = ours.id.as_ref().filter(|_| past) else {
            return false;
        };
        match self.leaves(place, queue, Of::Submission, entry) {
            Left::Ended(verdict) => {
                let number = ours.submits;
                let ended = PastWordEnded { number, verdict };
                self.ask(id, ended).unwrap_or(false)
            }
            Left::Owed(words) => {
                if self.lapses.first(&id.0, &words) {
                    self.log(&words);
                }
                false
            }
            Left::NoRecord => false,
        }
    }

    /// Asks the merge queue to withdraw `entry` of the live `place`, whose
    /// caller's word doesn't hold for it, while the commit of that word cannot
    /// be sent in its place. The next settle asks again.
    pub(crate) fn withdraw_unsent(
        &self,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
        entry: &Submission,
    ) {
        if !in_queue(&entry.state) {
            return;
        }
        let words = match self.leaves(place, queue, Of::Submission, &entry.id) {
            Left::Owed(words) => words,
            Left::Ended(Verdict::Withdrawn) => format!(
                "flume took submission #{} of the place {} out of the merge queue: its caller's word does not hold for its commit",
                entry.id, place.id
            ),
            Left::Ended(_) | Left::NoRecord => return,
        };
        if self.lapses.first(&place.id.0, &words) {
            self.log(&words);
        }
    }

    /// Each entry that the merge queue may hold of the place, by its id.
    fn entries(&self, held: &HeldState, queue: &dyn MergeQueue) -> Vec<(Of, String)> {
        let (place, ours, take) = (&held.place, &held.submission, &held.take);
        let own = ours.id.iter().filter(|_| submission_open(held));
        let mut entries: Vec<_> = own.map(|id| (Of::Submission, id.clone())).collect();
        let earlier = ours.earlier.iter().filter(|one| one.verdict.is_none());
        entries.extend(earlier.map(|one| (Of::Earlier, one.id.clone())));
        if !take.open() {
            return entries;
        }
        // A take that an intake made of its request, or that was cut off, is
        // known by the branch's newest take.
        let taken = take.id.clone().or_else(|| {
            let newest = queue.read_taken(&place.repository, &place.branch, &place.base);
            match newest.read {
                SubmissionRead::Found { submission }
                    if read_of(take, &submission) == Read::Ours =>
                {
                    Some(submission.id)
                }
                _ => None,
            }
        });
        entries.extend(taken.map(|id| (Of::Take, id)));
        entries
    }

    /// Asks the merge queue to withdraw the entry `id`, and says what became
    /// of it. A base place's take stands in the queue of the place's own
    /// branch, and every other entry in that of its base.
    fn leaves(&self, place: &PlaceRecord, queue: &dyn MergeQueue, of: Of, id: &str) -> Left {
        let onto = match of {
            Of::Take => &place.branch,
            Of::Submission | Of::Earlier => &place.base,
        };
        let owed = |why: &str| {
            Left::Owed(format!(
                "the withdrawal of #{id} from the queue of {onto} is still owed, and the next settle asks it again: {why}"
            ))
        };
        let why = match queue.withdraw(&place.repository, onto, id) {
            Withdrawal::Withdrawn => return Left::Ended(Verdict::Withdrawn),
            Withdrawal::Asked => {
                return owed("the merge queue takes it out once the step it is at has ended")
            }
            Withdrawal::Decided => None,
            Withdrawal::Refused { reason } => Some(reason),
        };
        let read = match of {
            Of::Take => queue.read_take(&place.repository, &place.branch, &place.base, id),
            Of::Submission | Of::Earlier => queue.read_entry(&place.repository, onto, id),
        };
        match read {
            SubmissionRead::Found { submission } => {
                match ended_as(queue, place, &submission.state) {
                    Some(verdict) => Left::Ended(verdict),
                    None => owed(why.as_deref().unwrap_or("its end could not be read whole")),
                }
            }
            SubmissionRead::None => Left::NoRecord,
            SubmissionRead::CouldNotRead { reason } => owed(why.as_deref().unwrap_or(&reason)),
        }
    }

    /// Records that the open submission of the dropped place ended as
    /// `verdict`, or answers that it was not written.
    fn left_ended(&self, held: &HeldState, verdict: Verdict) -> Option<String> {
        let number = held.submission.submits;
        let ended = LeftSubmissionEnded { number, verdict };
        match self.ask(&held.place.id, ended) {
            Some(true) => None,
            _ => Some("the end of its submission was not written".into()),
        }
    }
}

/// Whether an entry in `state` can still land.
fn in_queue(state: &SubmissionState) -> bool {
    match state {
        SubmissionState::Waiting | SubmissionState::UnderTest | SubmissionState::Held { .. } => {
            true
        }
        SubmissionState::Landed { .. }
        | SubmissionState::Failed { .. }
        | SubmissionState::Conflict { .. }
        | SubmissionState::Withdrawn => false,
    }
}
