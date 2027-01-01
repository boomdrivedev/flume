//! A landing kind's submission. flume makes it at the place's head once
//! its last stage delivered and its agent ended, unless the launch holds
//! it or the work is over, and holds no wait on it
//! (flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict).
//! flume makes every submission of a place. While a submission is open,
//! each settle that follows it collects its outcomes through the merge
//! queue's inbox, and flume holds no outcome of it; no other settle reads
//! the inbox but the one that submits the place anew. Where the merge
//! queue decided the submission as it took it in, the outcome comes with
//! submit's answer. Each outcome is acted on once, then confirmed to the
//! merge queue so no later settle is given it. An outcome a settle could
//! not act on is left unconfirmed for the next
//! (flume-confirms-an-outcome-only-once-it-acted-on-it). A landing makes
//! the work over where the base then holds each change of the branch and no
//! stage goes on; else the head is submitted too, once the place's stages
//! are over ([`Engine::work_left`]). A failure or a conflict starts the kind's fix round, as
//! found work from its last stage does where the fix round is a stage
//! before it, and every going-back counts together up to the kind's
//! bound. A withdrawal, and a landing before flume submits, are read from
//! the merge queue's record of the branch, never from a submission it
//! held before the place's launch or before flume's submit. An open
//! submission's base is driven one round per command, and the place is
//! never submitted anew for it
//! (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
//! Each submit reads the base's records first, as a settle reads them,
//! so a landing no settle read, as across a restart of flume host, ends
//! the work and nothing is submitted. A submit refused, as one of a
//! branch that holds nothing left to merge, is read against them again:
//! a landing there ends the work, and an open entry of the branch stays
//! the place's submission. So does an open entry whose request the
//! submit opened again. While the place waits on its caller after a
//! refusal, each settle reads the base's records again, a watch's among
//! them: a landing there ends the work, and an entry of the branch there
//! that is waiting, under test or held becomes the place's submission
//! and ends the wait. So a submit whose answer flume could not read is
//! followed to its landing.
//! Where the merge queue answers a submit with a request it holds and no
//! entry, the submission is open and undecided until an intake takes the
//! request in, its base driven as an open submission's is. The entry
//! taken in from it is followed in the merge queue's record, which gives
//! its outcome where the merge queue delivered it to the request rather
//! than the place. That outcome is acted on once, whichever of the record
//! and the inbox gives it first. An outcome of a submission before the
//! one flume last made decides nothing of the place, and is confirmed
//! with no act. A branch the merge queue could not read is passed over
//! and named in status. It decides nothing of the place unless it is the
//! place's base, where its submission is: the record and the inbox of
//! every other branch are still read and acted on.
//!
//! Each place but a base place is submitted under a subject, the type that
//! its kind lands as and its launch's title ([`crate::subject`]), which the
//! merge queue writes as the landing's first line. A base place is
//! submitted under its launch's title as a `chore(bolt)`, and under no
//! subject where its launch gave no title. A take gives none
//! (flume-lands-a-place-under-its-title-and-its-kinds-type).
//!
//! A base place's submission is made only by its caller's ask, a retry or a
//! request to merge ([`crate::merge_requests`])
//! (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
//! Its branch is submitted by name at the revision where the merge queue
//! says it lives, from the repository with no worktree. Its outcomes are
//! read from the merge queue's record of its branch alone, never an
//! inbox. A failure or a conflict starts no stage: the place waits on its
//! caller with the merge queue's words, and where its kind names a fix,
//! flume launches that fix
//! (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
//!
//! A submission whose landing the forge refused, which the merge queue
//! holds, is neither failed nor landed. Read held from the inbox or the
//! merge queue's record, it has the place wait on its caller to retry its
//! kind's fix round with the forge's words, while the place waits on that
//! submission alone. It starts no stage, launches no fix, counts no
//! going-back, takes no verdict and steps no round for it. It stays the
//! place's open submission, read again at each settle
//! (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
//! Where the merge queue holds the base, so that the submission waits
//! behind the hold, by the inbox's notice or the submission's record, the
//! place's recipients are told once for the hold, and nothing of the
//! place moves
//! (a-key-the-tree-does-not-bear-out-holds-the-branch).

use crate::amendments::{holds_the_end, refuses_submission};
use crate::base::{base_place, submission_open, waits_after_refusal, waits_unheld};
use crate::machine::asks::merges::{
    After, BackInQueue, BranchHoldRead, Claimed, EarlierEnd, EarlierEnded, HeadDue, InboxRead,
    InboxUnread, LandedBehind, LandingHeld, LeftBaseMergeEnded, MadeBeforeTheEnd, NewerFollowed,
    NoAnswer, NothingHeld, OverWith, ReadAfterRefusal, RequestReadAgain, StaysOpen,
    SubmissionClaimed, SubmitAnswered, TakenIn, UnheldEnded, VerdictGiven, WorkFound, WorkOver,
    GONE,
};
use crate::machine::asks::runs::word_lapsed;
use crate::machine::words::{check_name, of_host};
use crate::sending::may_send;
use crate::start::Starts;
use crate::subject::{subject_by, turns_on_default};
use crate::Engine;
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// How long a settle leaves a request that the merge queue has not taken
/// in, from its submit or its last read, before it reads it again
/// (a-host-fetches-only-for-an-act-even-under-load).
pub(crate) const REQUEST_AGAIN: Seconds = 5 * 60;

/// How long flume waits after each submit in a row that got no answer before
/// it asks again, the first a minute. Once one submit more than there are
/// waits got no answer, the place waits on its caller.
const SUBMIT_AGAIN: [Seconds; 4] = [60, 5 * 60, 15 * 60, 30 * 60];

/// When flume asks again for the submission that got no answer; none where
/// none is so.
pub(crate) fn submits_again_at(ours: &SubmissionHeld) -> Option<Seconds> {
    let unanswered = ours.unanswered.as_ref()?;
    let waited = usize::try_from(unanswered.times.saturating_sub(1)).unwrap_or(usize::MAX);
    let wait = SUBMIT_AGAIN[waited.min(SUBMIT_AGAIN.len() - 1)];
    Some(unanswered.at + wait)
}

/// The end of a landing place that holds no change against its base.
struct NothingLeft {
    /// The commit at the branch's head whose files were compared.
    head: Revision,
    /// flume's words of it, naming the base, its revision and the head.
    words: String,
}

/// The end that says that `hold` keeps `branch`, its check and its file as an
/// event names them, `home` the home of the computer's user.
pub fn held_branch(branch: &str, hold: &BranchHold, home: Option<String>) -> EndOf {
    EndOf::BranchHeld {
        branch: branch.into(),
        check: check_name(&hold.check),
        file: of_host(&hold.file, home),
        since: hold.since,
    }
}

impl Engine {
    /// The submission's step for a live place; true when it changed
    /// something. Its inbox is asked only while its submission is open: a
    /// place flume has not submitted, or whose outcome it holds, has
    /// nothing pending in the merge queue for a settle to collect, and
    /// its withdrawal and its landing by hand are read from the record, as
    /// [`Engine::read_branch`] reads it
    /// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
    /// Collecting the place's outcomes counts as a change only where it
    /// moved the place's held state: an outcome the merge queue hands
    /// again, one flume acted on before, changes nothing, so the step
    /// goes on, and the settle reads the place's stage, its prompt's
    /// receipt and its end, rather than spending its steps on the inbox.
    pub(crate) fn submission(&self, held: &HeldState) -> bool {
        let place = &held.place;
        if !place.kind.lands {
            return false;
        }
        let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
            return false;
        };
        let id = &place.id;
        let ours = &held.submission;
        // A submit that flume host's end cut off is no submission yet: the
        // base's records say, as it goes on, whether the merge queue made
        // it.
        if ours.cut_off && held.live_start().is_none() {
            return self.due(held, queue.as_ref());
        }
        if self.read_earlier(held, queue.as_ref()) {
            return true;
        }
        if self.withdraw_past_word(id, queue.as_ref()) {
            return true;
        }
        let base = base_place(&place.kind);
        let mut inbox_read = false;
        if !base && submission_open(held) {
            let version = || self.store.read(id).map(|read| read.version);
            let before = version();
            let collected = self.collect(id, queue.as_ref(), &place.place_ref());
            if collected.changed && version() != before {
                return true;
            }
            inbox_read = collected.read;
        }
        let across = self.read_branch(held, queue.as_ref());
        let newest = match on_base(&place.base, across.clone()) {
            SubmissionRead::Found { submission } => Some(submission),
            SubmissionRead::None => None,
            SubmissionRead::CouldNotRead { .. } => {
                self.queue_unread(id);
                None
            }
        };
        // One of a commit that came after the caller's word is no submission of
        // the place, and its landing ends nothing.
        if let Some(past) = newest.as_ref().filter(|of| self.is_past_word(held, of)) {
            return self.past_word_read(held, queue.as_ref(), past);
        }
        if let Some(commit) = newest
            .as_ref()
            .and_then(|newest| self.landed_set_aside(held, queue.as_ref(), newest))
        {
            return self.over(id, Over::Landed { commit });
        }
        let read_all = base || inbox_read;
        match own_read(held, across) {
            SubmissionRead::CouldNotRead { .. } => false,
            SubmissionRead::Found { submission } => match &submission.state {
                SubmissionState::Landed { commit } if submission.target == place.base => {
                    self.landed(held, queue.as_ref(), &submission, commit)
                        || (read_all
                            && !is_ours(ours, &submission)
                            && self.unheld(held, queue.as_ref(), newest.as_ref()))
                }
                // An entry of the place's request at another commit than the
                // one flume sent stands neither for its submission nor for
                // its outcome, so the head is sent.
                _ if of_another_commit(ours, &submission) => {
                    self.ask(id, HeadDue).unwrap_or(false) || self.due(held, queue.as_ref())
                }
                // An entry the refused submit may have made, read while
                // the place waits on its caller after the refusal, or one
                // anybody sent, read while it waits because the merge
                // queue held nothing of it.
                SubmissionState::Waiting
                | SubmissionState::UnderTest
                | SubmissionState::Held { .. }
                    if submission.target == place.base
                        && (waits_after_refusal(held) || waits_unheld(held)) =>
                {
                    self.read_after_refusal(id, &submission)
                }
                // An entry the refused submit made, its answer lost, and
                // the merge queue decided before a settle read it: the
                // place's submission too, its end acted on next.
                SubmissionState::Failed { .. }
                | SubmissionState::Conflict { .. }
                | SubmissionState::Withdrawn
                    if submission.target == place.base
                        && waits_after_refusal(held)
                        && !ours.earlier.iter().any(|one| one.id == submission.id) =>
                {
                    self.read_after_refusal(id, &submission)
                }
                // A landing the forge refused, which the merge queue
                // holds: the place waits on its caller, or, once a retry
                // of its caller's has delivered its stages again, its
                // submission is made, withdrawing the held one
                // (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
                SubmissionState::Held { words } if is_ours(&held.submission, &submission) => {
                    self.landing_held(id, words) || self.due(held, queue.as_ref())
                }
                // A held landing's withdrawal is taken though `waiting`
                // holds its words.
                SubmissionState::Withdrawn
                    if is_ours(&held.submission, &submission)
                        && ours.verdict != Some(Verdict::Withdrawn)
                        && (ours.waiting.is_none() || ours.landing_refused) =>
                {
                    self.verdict(id, Verdict::Withdrawn);
                    true
                }
                // The place's own failure or conflict is read from the
                // record where no inbox gives it: of a submission by name,
                // a base place's; of a request's entry, whose outcome is
                // the request's; and where this settle's inbox was read
                // and gave nothing of it. A later inbox's outcome of it is
                // confirmed with no act, since the place holds its verdict
                // (flume-confirms-an-outcome-only-once-it-acted-on-it).
                SubmissionState::Failed { .. } | SubmissionState::Conflict { .. }
                    if (base || submission.request.is_some() || inbox_read)
                        && is_ours(&held.submission, &submission)
                        && ours.verdict.is_none() =>
                {
                    self.taken_in(id, &submission);
                    match recorded(queue.as_ref(), place, &submission.state) {
                        Some(outcome) => {
                            self.outcome(id, outcome, || {});
                            true
                        }
                        None => false,
                    }
                }
                state if state.open() => {
                    if self.follow_newer(held, queue.as_ref(), &submission) {
                        return true;
                    }
                    let taken = self.taken_in(id, &submission);
                    // A held landing back in the queue, once another
                    // submission it carried left, ends the place's wait.
                    let own = is_ours(&held.submission, &submission);
                    let back = own && self.back_in_queue(id);
                    let told = own && self.hold_read(id, &submission);
                    let stepped =
                        self.step_base(queue.as_ref(), &place.repository, &submission.target);
                    taken || back || told || stepped
                }
                _ => {
                    self.follow_newer(held, queue.as_ref(), &submission)
                        || self.due(held, queue.as_ref())
                        || (read_all && self.unheld(held, queue.as_ref(), newest.as_ref()))
                }
            },
            SubmissionRead::None => {
                self.due(held, queue.as_ref())
                    || (read_all && self.unheld(held, queue.as_ref(), newest.as_ref()))
            }
        }
    }

    /// The newest entry of the live place `held` is `past`, of a commit that its
    /// caller's word does not hold for. Where the branch stands at the word's
    /// commit, that one is submitted, which has the merge queue withdraw `past`;
    /// while it can't be, `past` alone is withdrawn. Where the branch left that
    /// commit, `past` is taken out and the word is asked for anew. Nothing is
    /// done while the head cannot be read. True when it changed something
    /// (a-stages-end-takes-the-policy-auto-or-manual).
    fn past_word_read(&self, held: &HeldState, queue: &dyn MergeQueue, past: &Submission) -> bool {
        let id = &held.place.id;
        match self.stands_at_word(held, queue) {
            Ok(true) => {
                let sent = self.ask(id, HeadDue).unwrap_or(false) || self.due(held, queue);
                if !sent {
                    self.withdraw_unsent(&held.place, queue, past);
                }
                sent
            }
            Ok(false) => self.taken_past_word(id, queue, past, None).unwrap_or(false),
            Err(reason) => {
                let words = format!(
                    "whether the word for the place {id} still holds is not known: {reason}"
                );
                if self.lapses.first(&id.0, &words) {
                    self.log(&words);
                }
                false
            }
        }
    }

    /// The landing of `entry` on the place's base as `commit`, which makes the
    /// work over where nothing of it is left ([`Engine::work_left`]). Else the
    /// place goes on: the landing is its submission's end where the entry is
    /// its own, and its head is submitted once its stages are over. A landing
    /// while a stage runs ends nothing, whoever sent the entry, since the
    /// stage's commits come yet. While the head or the worktree cannot be
    /// read, nothing is done. True when it changed something
    /// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
    fn landed(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        entry: &Submission,
        commit: &Revision,
    ) -> bool {
        let (ours, id) = (&held.submission, &held.place.id);
        let own = is_ours(ours, entry);
        if !(own && runs_again(held)) {
            let at = entry.head.as_ref().or(ours.sent.as_ref().filter(|_| own));
            match self.work_left(held, queue, at) {
                Err(reason) => {
                    self.landing_unread(id, &reason);
                    return false;
                }
                Ok(false) => {
                    let commit = commit.clone();
                    return self.over(id, Over::Landed { commit });
                }
                Ok(true) => {}
            }
        }
        let wrote = match own {
            true => {
                self.taken_in(id, entry);
                let behind = LandedBehind {
                    was: Some(entry.id.clone()),
                    commit: commit.clone(),
                };
                self.ask(id, behind).unwrap_or(false)
            }
            false => false,
        };
        wrote || self.ask(id, HeadDue).unwrap_or(false) || self.due(held, queue)
    }

    /// Says once in flume's log why nothing follows from a landing of the
    /// place `id`.
    fn landing_unread(&self, id: &PlaceId, reason: &str) {
        let words = format!(
            "whether a landing of the place {id} holds its whole branch is not known: {reason}"
        );
        if self.lapses.first(&id.0, &words) {
            self.log(&words);
        }
    }

    /// Whether work of the live place is left once an entry at the commit `at`
    /// landed: a stage goes on ([`Engine::stage_goes_on`]), or the branch holds more
    /// ([`Engine::holds_more`]); or why that cannot be read.
    fn work_left(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        at: Option<&Revision>,
    ) -> Result<bool, String> {
        Ok(self.stage_goes_on(held)? || self.holds_more(held, queue, at)?)
    }

    /// Whether a stage of the live place goes on, so that no landing ends the
    /// work, or why its worktree cannot be read. A stage that runs, or that
    /// comes with no move of the caller's, does: its agent may have written
    /// what no commit holds yet. One that waits on the caller does only while
    /// the worktree holds a file that is changed or new. Read at each settle,
    /// since nothing of it is written.
    fn stage_goes_on(&self, held: &HeldState) -> Result<bool, String> {
        if !stages_to_come(held) {
            return Ok(false);
        }
        if crate::status::waiting_on(held, None).is_none() {
            return Ok(true);
        }
        Ok(!self.files_left(&held.place)?.is_empty())
    }

    /// Each file of the worktree of `place` that is changed or new, so that no
    /// commit holds it, or why the worktree cannot be read.
    fn files_left(&self, place: &PlaceRecord) -> Result<Vec<String>, String> {
        match self.bound(place)?.place.read(&place.place_ref()) {
            PlaceRead::Live { holds, .. } => Ok([holds.uncommitted, holds.untracked].concat()),
            PlaceRead::Gone => Ok(vec![]),
            PlaceRead::CouldNotRead { reason } => Err(format!(
                "the worktree of {} could not be read: {reason}",
                place.id
            )),
        }
    }

    /// What keeps the live place where `entry` landed its whole branch and only
    /// files that no commit holds keep it, while its stage waits on its caller,
    /// and what ends it; none for any other place, and where that cannot be
    /// read ([`Engine::stage_goes_on`]).
    pub(crate) fn kept_by_files(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        entry: &Submission,
    ) -> Option<String> {
        let place = &held.place;
        let commit = landed_on(entry, &place.base)?;
        let own = is_ours(&held.submission, entry);
        if (own && runs_again(held)) || !stages_to_come(held) {
            return None;
        }
        crate::status::waiting_on(held, None)?;
        let files = self.files_left(place).ok().filter(|of| !of.is_empty())?;
        let sent = held.submission.sent.as_ref().filter(|_| own);
        let whole = self.holds_more(held, queue, entry.head.as_ref().or(sent)) == Ok(false);
        whole.then(|| {
            format!(
                "its work landed already, as {commit}, and only what no commit holds in its worktree keeps the place: {}. Once that is gone from the worktree, the place ends by itself as landed; once it is committed, it is work that is still to land",
                crate::answer::and_list(&files)
            )
        })
    }

    /// The commit that the place's own submission was made at: the one that
    /// flume sent, else the head that the merge queue's record of the entry
    /// names, as of a submission that an older flume made. None where the
    /// record names none, or why it cannot be read.
    fn made_at(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
    ) -> Result<Option<Revision>, String> {
        let (ours, place) = (&held.submission, &held.place);
        if ours.sent.is_some() {
            return Ok(ours.sent.clone());
        }
        let read = match &ours.id {
            Some(id) => queue.read_entry(&place.repository, &place.base, id),
            None => own_read(
                held,
                queue.read_submission(&place.repository, &place.branch),
            ),
        };
        match read {
            SubmissionRead::Found { submission } if is_ours(ours, &submission) => {
                Ok(submission.head)
            }
            SubmissionRead::Found { .. } | SubmissionRead::None => Ok(None),
            SubmissionRead::CouldNotRead { reason } => Err(format!(
                "the entry of {} could not be read: {reason}",
                place.branch
            )),
        }
    }

    /// Whether the place's branch holds a change that its base lacks once an
    /// entry at the commit `at` landed, or why its head cannot be read. A
    /// merge queue may write the commit anew, so the changes say it and never
    /// the commit's name alone, as they do when the branch is removed
    /// (a-branch-goes-only-when-its-base-holds-each-change-of-it). What the
    /// entry itself held landed with it, whatever this host's copy of the
    /// base holds yet. A branch that is gone holds nothing more, and an entry
    /// whose commit nobody knows is taken as one of the head.
    pub(crate) fn holds_more(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        at: Option<&Revision>,
    ) -> Result<bool, String> {
        let place = &held.place;
        let Some(at) = at else {
            return Ok(false);
        };
        let head = self.may_come(held, queue).map_err(|reason| {
            format!("the head of {} could not be read: {reason}", place.branch)
        })?;
        let Some(head) = head.filter(|head| head != at) else {
            return Ok(false);
        };
        let repository = &place.repository;
        let landed_whole = self.history.same_files(repository, &head, at) == Some(true)
            || self.history.merge_base(repository, &head, at).as_ref() == Some(&head);
        if landed_whole || self.nothing_left(held, queue).is_some() {
            return Ok(false);
        }
        // The place seam judges the branch that stands on this host, which a
        // base place's that lives on a remote may not be.
        let judged = !base_place(&place.kind)
            || self.history.head(repository, &place.branch).as_ref() == Some(&head);
        Ok(!judged || self.kept_head(place).is_some())
    }

    /// The newest submission of the place's branch as a settle reads it:
    /// what flume host heard of it, with at most one ask. Where nothing is
    /// heard, the merge queue is asked for a place with something submitted.
    /// One with nothing submitted asks nothing: it takes what a settle that
    /// names no place read for all such places together, else none, and a
    /// landing by a hand is read at its submit, which reads the records first
    /// (a-settle-reads-only-the-places-where-something-is-pending,
    /// an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
    fn read_branch(&self, held: &HeldState, queue: &dyn MergeQueue) -> ReadAcross {
        let place = &held.place;
        if let Some(heard) = queue.heard(&place.repository, &place.base, &place.branch) {
            return heard;
        }
        if something_submitted(held) {
            return queue.read_submission(&place.repository, &place.branch);
        }
        let read = self.unsubmitted.of(place);
        read.unwrap_or_else(|| SubmissionRead::None.into())
    }

    /// The newest submission of the branch of a place whose work is over, as
    /// its tidy reads it: as [`Engine::read_branch`] reads it, but asked of
    /// the merge queue wherever nothing else gives it, since nothing of a
    /// place goes while its merge queue cannot be read.
    pub(crate) fn read_over(&self, held: &HeldState, queue: &dyn MergeQueue) -> SubmissionRead {
        let place = &held.place;
        let read = queue
            .heard(&place.repository, &place.base, &place.branch)
            .or_else(|| self.unsubmitted.of(place))
            .unwrap_or_else(|| queue.read_submission(&place.repository, &place.branch));
        on_base(&place.base, read)
    }

    /// Reads each repository once for all its live places with nothing
    /// submitted that nothing is heard of, for a settle that names no place,
    /// which keeps what was read until the guard it gives drops.
    pub(crate) fn read_unsubmitted(&self) -> UnsubmittedWhile<'_> {
        let mut asks: BTreeMap<String, (Arc<dyn MergeQueue>, BTreeSet<String>)> = BTreeMap::new();
        for read in self.store.read_every() {
            let held = &read.state;
            let place = &held.place;
            if held.phase != Phase::Live || !place.kind.lands || something_submitted(held) {
                continue;
            }
            let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
                continue;
            };
            let (repository, branch) = (&place.repository, &place.branch);
            if queue.heard(repository, &place.base, branch).is_none() {
                let (_, branches) = asks
                    .entry(repository.clone())
                    .or_insert_with(|| (queue, BTreeSet::new()));
                branches.insert(branch.clone());
            }
        }
        for (repository, (queue, branches)) in asks {
            let names: Vec<&str> = branches.iter().map(String::as_str).collect();
            let read = queue.read_submissions(&repository, &names);
            let mut kept = crate::lock(&self.unsubmitted.0);
            for (branch, read) in names.into_iter().zip(read) {
                kept.insert((repository.clone(), branch.to_string()), read);
            }
        }
        UnsubmittedWhile(&self.unsubmitted)
    }

    /// The commit `newest`, the branch's newest entry, landed as, where it
    /// is one flume set aside before a submit of the place's, landed on the
    /// base at the place's own head: the merge queue landed the very work
    /// the place holds, whichever flume lost it. One at another head can be
    /// an earlier place's of the same name, and is none
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    fn landed_set_aside(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        newest: &Submission,
    ) -> Option<Revision> {
        let (ours, place) = (&held.submission, &held.place);
        if ours.submits == 0
            || ours.submitting
            || ours.before.as_ref() != Some(&newest.id)
            || held.live_start().is_some()
            || self.stage_goes_on(held) != Ok(false)
        {
            return None;
        }
        let commit = landed_on(newest, &place.base)?;
        let own = if base_place(&place.kind) {
            self.base_place_held(place, queue).ok()
        } else {
            self.history.head(&place.repository, &place.branch)
        };
        (own.is_some() && newest.head == own).then_some(commit)
    }

    /// `newest`, a live entry of the place's branch on its base that is not
    /// the place's, made its submission where the place's own is read
    /// decided, other than landed, or gone: a hand's submit withdrew it.
    /// The own one's end is told as an earlier submission's by the same
    /// write, and the live one is then one submission more, so each end
    /// keeps its own number; where the own one has no end to tell, its
    /// number passes to the live one. An own entry landed ends the work
    /// where the branch holds nothing more.
    /// True when it wrote something
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    fn follow_newer(&self, held: &HeldState, queue: &dyn MergeQueue, newest: &Submission) -> bool {
        let (ours, place) = (&held.submission, &held.place);
        if self.is_past_word(held, newest) {
            let taken = self.taken_past_word(&place.id, queue, newest, None);
            return taken.unwrap_or(false);
        }
        let live = newest.state.open() || matches!(newest.state, SubmissionState::Held { .. });
        if !live
            || newest.target != place.base
            || ours.submitting
            || !waits_on_its_submission(held)
            || is_ours(ours, newest)
            || ours.before.as_ref() == Some(&newest.id)
        {
            return false;
        }
        let end = match (&ours.id, &ours.request) {
            (Some(id), _) => match queue.read_entry(&place.repository, &place.base, id) {
                SubmissionRead::CouldNotRead { .. } => {
                    self.queue_unread(&place.id);
                    return false;
                }
                SubmissionRead::None => None,
                SubmissionRead::Found { submission } => {
                    if let Some(commit) = landed_on(&submission, &place.base) {
                        let at = submission.head.as_ref().or(ours.sent.as_ref());
                        match self.holds_more(held, queue, at) {
                            Ok(false) => return self.over(&place.id, Over::Landed { commit }),
                            Ok(true) => {}
                            Err(reason) => {
                                self.landing_unread(&place.id, &reason);
                                return false;
                            }
                        }
                    }
                    match ended_as(queue, place, &submission.state) {
                        Some(verdict) => Some((id.clone(), verdict)),
                        None => return false,
                    }
                }
            },
            // The place's request stands, whoever else sent its branch.
            (None, Some(_)) => return false,
            (None, None) => None,
        };
        self.ask(
            &place.id,
            NewerFollowed {
                was: ours.id.clone(),
                end,
                newest: newest.clone(),
            },
        )
        .unwrap_or(false)
    }

    /// The place waits on its submission alone, and this settle's reads,
    /// all answered, gave no live entry of it as the branch's `newest`:
    /// its own entry, where a newer one stands past it, read by its id and
    /// taken as any read of it; a request that no intake took in read once
    /// [`REQUEST_AGAIN`] has passed; and where the merge queue holds
    /// neither, the place's wait on its caller, with words of what the
    /// records hold, its words standing as first written. A read with no
    /// answer changes nothing. True when it wrote something
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    fn unheld(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        newest: Option<&Submission>,
    ) -> bool {
        let (ours, place) = (&held.submission, &held.place);
        if !waits_on_its_submission(held) || ours.submitting {
            return false;
        }
        let entry = match (newest.filter(|newest| is_ours(ours, newest)), &ours.id) {
            (Some(newest), _) => Some(newest.clone()),
            (None, Some(id)) => match queue.read_entry(&place.repository, &place.base, id) {
                SubmissionRead::CouldNotRead { .. } => {
                    self.queue_unread(&place.id);
                    return false;
                }
                SubmissionRead::None => None,
                SubmissionRead::Found { submission } => Some(submission),
            },
            (None, None) => None,
        };
        if let Some(entry) = entry {
            return self.own_entry(held, queue, &entry);
        }
        if let (Some(request), None) = (&ours.request, &ours.id) {
            return self.request_again(held, queue, request);
        }
        let words = nothing_held(newest, &place.base);
        self.ask(&place.id, NothingHeld { words }).unwrap_or(false)
    }

    /// The place's own entry as the records hold it, past the branch's
    /// newest: acted on where it is decided, and followed while it is live.
    fn own_entry(&self, held: &HeldState, queue: &dyn MergeQueue, entry: &Submission) -> bool {
        let place = &held.place;
        match &entry.state {
            SubmissionState::Withdrawn => {
                self.verdict(&place.id, Verdict::Withdrawn);
                true
            }
            SubmissionState::Held { words } => self.landing_held(&place.id, words),
            state if state.open() => {
                let told = self.hold_read(&place.id, entry);
                told || self.end_unheld(&place.id)
                    || self.step_base(queue, &place.repository, &entry.target)
            }
            state => match recorded(queue, place, state) {
                Some(outcome) => self.outcome(&place.id, outcome, || {}),
                None => false,
            },
        }
    }

    /// The place's request, which no intake took in, read again once
    /// [`REQUEST_AGAIN`] has passed since its submit or its last read: the
    /// place waits on its caller where the merge queue does not hold it,
    /// its words saying why, and that wait ends where it does. Status reads
    /// none. True when it was read now
    /// (a-host-fetches-only-for-an-act-even-under-load).
    fn request_again(&self, held: &HeldState, queue: &dyn MergeQueue, request: &str) -> bool {
        let now = self.host.now();
        let read_at = held.submission.request_read;
        if read_at.is_some_and(|at| now < at + REQUEST_AGAIN) {
            return false;
        }
        let place = &held.place;
        let read = queue.read_request(&place.place_ref(), request);
        self.ask(
            &place.id,
            RequestReadAgain {
                request: request.to_string(),
                read,
                read_at: now,
            },
        )
        .unwrap_or(false)
    }

    /// The hold on its target that the record of the place's own open
    /// `entry` gives, told: true when it was told now
    /// (a-key-the-tree-does-not-bear-out-holds-the-branch).
    fn hold_read(&self, id: &PlaceId, entry: &Submission) -> bool {
        entry
            .branch_hold
            .as_ref()
            .and_then(|hold| self.branch_held(id, &entry.target, hold))
            .unwrap_or(false)
    }

    /// The merge queue's `hold` on `branch`, which keeps the live place's
    /// submission or its take waiting, recorded as an end of the place in
    /// one write, once for the hold by its key, whichever read or notice
    /// finds it. It moves nothing else of the place. Whether it was
    /// recorded now, where the end stands, written now or before; none
    /// where the place is not live or the write was refused
    /// (a-key-the-tree-does-not-bear-out-holds-the-branch,
    /// flume-confirms-an-outcome-only-once-it-acted-on-it).
    pub(crate) fn branch_held(
        &self,
        id: &PlaceId,
        branch: &str,
        hold: &BranchHold,
    ) -> Option<bool> {
        let of = held_branch(branch, hold, self.host.login("HOME"));
        self.ask(id, BranchHoldRead { of }).flatten()
    }

    /// The wait of a place whose submission the merge queue held nothing of
    /// ended, its entry read live again; true when it was ended now.
    fn end_unheld(&self, id: &PlaceId) -> bool {
        self.ask(id, UnheldEnded).unwrap_or(false)
    }

    /// Collects the place's pending outcomes and acts on each once, in
    /// the order given, confirming each to the merge queue once the
    /// place's state holds what it decided and before the stage it sends
    /// the place back to starts, so a later settle is given only what is
    /// new; an outcome told already, or of a submission the place never
    /// made, is confirmed with no act and told to nobody, and one whose act
    /// was not written is left unconfirmed for the next settle
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it). One of an
    /// earlier submission whose end is not told has that end written first,
    /// which records it, and moves the place no more. An inbox
    /// that cannot be read is named in status and acts on nothing, and a
    /// branch it passed over is named in status and decides nothing of
    /// the outcomes it gave. The outcome of a request's entry, which the
    /// merge queue's record gives as well, is acted on only where neither
    /// gave it since flume's submit. A confirm the merge queue could not
    /// take leaves the outcome pending, given again by the next inbox and
    /// acted on there no more than once.
    ///
    /// The notice of a hold on the branch, of the place's submission or of
    /// an earlier one still open, is told once for the hold and moves
    /// nothing. A merge queue may read a confirmation as covering all that
    /// it gave before, so the notice is confirmed only where its end
    /// stands, this inbox passed no branch over, and each outcome that it
    /// gave before the notice was acted on
    /// (a-key-the-tree-does-not-bear-out-holds-the-branch).
    fn collect(&self, id: &PlaceId, queue: &dyn MergeQueue, place: &PlaceRef) -> Collected {
        match queue.inbox(place) {
            Inbox::CouldNotRead { reason } => {
                self.queue_unread(id);
                self.ask(id, InboxUnread { reason });
                Collected::default()
            }
            Inbox::Outcomes {
                outcomes,
                passed_over,
            } => {
                let mut changed = self
                    .ask(
                        id,
                        InboxRead {
                            passed_over: passed_over.clone(),
                        },
                    )
                    .unwrap_or(false);
                // Whether all that this inbox gave so far was acted on.
                let mut whole = passed_over.is_empty();
                for handed in outcomes {
                    let Some(read) = self.store.read(id) else {
                        break;
                    };
                    let ours = &read.state.submission;
                    let acted = ours.request.is_some() && ours.verdict.is_some();
                    let earlier = ours.earlier.iter().any(|one| one.id == handed.submission);
                    // Whether a request's entry holds the commit sent.
                    let holds = match earlier {
                        true => None,
                        false => self.request_holds(&read.state, queue, &handed),
                    };
                    let confirm = || {
                        if let Some(key) = &handed.key {
                            let _ = queue.confirm(place, key);
                        }
                    };
                    if let SubmissionOutcome::BranchHeld { branch, hold } = &handed.outcome {
                        let own = earlier || decides(ours, &handed.submission);
                        whole &= !own || self.branch_held(id, branch, hold).is_some();
                        if whole {
                            confirm();
                        }
                    } else if earlier {
                        let told = match verdict_of(handed.outcome) {
                            Some(verdict) => {
                                self.end_earlier(id, &handed.submission, EarlierEnd::As(verdict))
                            }
                            // A landing the forge refused ends nothing.
                            None => true,
                        };
                        whole &= told;
                        if told {
                            confirm();
                        }
                    } else if holds == Some(Err(())) {
                        whole = false;
                    } else if !decides(ours, &handed.submission)
                        || acted
                        || holds == Some(Ok(false))
                        || self.failed_past_a_newer(&read.state, queue, &handed.outcome)
                    {
                        confirm();
                    } else {
                        whole &= self.outcome(id, handed.outcome, confirm);
                    }
                    changed = true;
                }
                Collected {
                    changed,
                    read: !passed_over.iter().any(|over| over.branch == place.base),
                }
            }
        }
    }

    /// Whether the entry of an outcome `handed` to the place, whose request no
    /// settle read taken in, holds the commit that flume sent; an error where
    /// that cannot be read, and none for any other outcome.
    fn request_holds(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        handed: &Owed,
    ) -> Option<Result<bool, ()>> {
        let (ours, place) = (&held.submission, &held.place);
        if ours.id.is_some() || !decides(ours, &handed.submission) {
            return None;
        }
        Some(
            match queue.read_entry(&place.repository, &place.base, &handed.submission) {
                SubmissionRead::CouldNotRead { .. } => Err(()),
                SubmissionRead::None => Ok(true),
                SubmissionRead::Found { submission } => Ok(sent_as(ours, &submission)),
            },
        )
    }

    /// Whether `outcome`, the failure or the conflict of the place's own
    /// submission, is told as an earlier one's, a newer live entry of its
    /// branch made its submission: see [`Engine::follow_newer`].
    fn failed_past_a_newer(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        outcome: &SubmissionOutcome,
    ) -> bool {
        let place = &held.place;
        if !matches!(
            outcome,
            SubmissionOutcome::Failed { .. } | SubmissionOutcome::Conflict { .. }
        ) || held.submission.id.is_none()
        {
            return false;
        }
        match on_base(&place.base, self.read_branch(held, queue)) {
            SubmissionRead::Found { submission } => self.follow_newer(held, queue, &submission),
            SubmissionRead::None | SubmissionRead::CouldNotRead { .. } => false,
        }
    }

    /// Reads each earlier submission whose end is not known, by its id on
    /// the place's base, and writes what became of it: a landing, a failure
    /// or a conflict as its end, which that write records; a withdrawal so
    /// too, but one that flume's own later submit made, which goes and is
    /// told to nobody; and one the records hold no more goes as well. An
    /// entry still live, or that could not be read, stays for a later
    /// settle. True when it wrote something
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    fn read_earlier(&self, held: &HeldState, queue: &dyn MergeQueue) -> bool {
        let place = &held.place;
        let mut changed = false;
        for one in &held.submission.earlier {
            let end = match queue.read_entry(&place.repository, &place.base, &one.id) {
                SubmissionRead::CouldNotRead { .. } => {
                    self.queue_unread(&place.id);
                    continue;
                }
                SubmissionRead::None => EarlierEnd::NoRecord,
                SubmissionRead::Found { submission } => {
                    match ended_as(queue, place, &submission.state) {
                        Some(Verdict::Withdrawn) if one.replaced => EarlierEnd::Replaced,
                        Some(verdict) => EarlierEnd::As(verdict),
                        None => continue,
                    }
                }
            };
            changed |= self.end_earlier(&place.id, &one.id, end);
        }
        changed
    }

    /// Ends each earlier submission and the take of the place that landed as
    /// the merge queue's records say, so its log leaves none open. Otherwise
    /// the words that say what the merge queue holds still, or could not
    /// say, while which the place is not tidied.
    pub(crate) fn still_queued(&self, held: &HeldState) -> Option<String> {
        let place = &held.place;
        let queue = self.bound(place).ok()?.merge_queue?;
        self.read_earlier(held, queue.as_ref());
        let held = self.store.read(&place.id)?.state;
        let earlier = &held.submission.earlier;
        if let Some(one) = earlier.iter().find(|one| one.verdict.is_none()) {
            return Some(held_still("submission", &one.id));
        }
        if !held.take.open() {
            return None;
        }
        let own = held.take.id.as_ref();
        let read = match own {
            Some(own) => queue.read_take(&place.repository, &place.branch, &place.base, own),
            None => {
                let newest = queue.read_taken(&place.repository, &place.branch, &place.base);
                match newest.read {
                    SubmissionRead::Found { submission }
                        if crate::take::read_of(&held.take, &submission)
                            != crate::take::Read::Ours =>
                    {
                        SubmissionRead::None
                    }
                    read => read,
                }
            }
        };
        let verdict = match read {
            SubmissionRead::CouldNotRead { reason } => return Some(reason),
            // The merge queue takes its request in later, and gives it an
            // entry then.
            SubmissionRead::None if own.is_none() && !held.take.cut_off => {
                let request = held.take.request.as_deref().unwrap_or("of it");
                return Some(format!(
                    "the merge queue has not taken in the take's request {request}"
                ));
            }
            SubmissionRead::None => Verdict::Refused {
                reason: GONE.into(),
            },
            SubmissionRead::Found { submission } => {
                match ended_as(queue.as_ref(), place, &submission.state) {
                    Some(verdict) => verdict,
                    None => return Some(held_still("take", &submission.id)),
                }
            }
        };
        let was = held.take.clone();
        match self.ask(&place.id, LeftBaseMergeEnded { was, verdict }) {
            Some(true) => None,
            _ => Some("the take's end was not written".into()),
        }
    }

    /// Confirms each outcome that the inbox still gives the place that
    /// landed, whose log holds its end already, so it moves nothing. A
    /// settle that read the landing in the merge queue's record leaves one.
    /// Otherwise the words that say why the inbox was not read or an outcome
    /// not confirmed, while which the place is not tidied
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    pub(crate) fn unconfirmed(&self, held: &HeldState) -> Option<String> {
        if held.submission.submits == 0 {
            return None;
        }
        let place = held.place.place_ref();
        let queue = self.bound(&held.place).ok()?.merge_queue?;
        let outcomes = match queue.inbox(&place) {
            Inbox::CouldNotRead { reason } => return Some(reason),
            Inbox::Outcomes { outcomes, .. } => outcomes,
        };
        let keys = outcomes.into_iter().filter_map(|handed| handed.key);
        let mut refused = keys.filter_map(|key| match queue.confirm(&place, &key) {
            Confirmed::Confirmed => None,
            Confirmed::CouldNotRead { reason } => Some(reason),
        });
        refused.next()
    }

    /// The earlier submission `entry` ended as `end` says, which the same
    /// write records and lets go of. True when that write was made.
    fn end_earlier(&self, id: &PlaceId, entry: &str, end: EarlierEnd) -> bool {
        self.ask(
            id,
            EarlierEnded {
                entry: entry.to_string(),
                end,
            },
        )
        .unwrap_or(false)
    }

    /// What stands of the place's submission that has no verdict, as the
    /// read before a submit gives it: `newest`, the branch's newest entry,
    /// where that is it, and otherwise its entry read by its id. The words
    /// of a read with no answer are the error.
    fn previous(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
        newest: Option<&Submission>,
    ) -> Result<Previous, String> {
        let (ours, place) = (&held.submission, &held.place);
        if !submission_open(held) {
            return Ok(Previous::None);
        }
        let entry = match (&ours.id, newest) {
            (_, Some(newest)) if is_ours(ours, newest) => Some(newest.clone()),
            (Some(id), _) => match queue.read_entry(&place.repository, &place.base, id) {
                SubmissionRead::Found { submission } => Some(submission),
                SubmissionRead::None => None,
                SubmissionRead::CouldNotRead { reason } => return Err(reason),
            },
            // A request that no intake took in has no entry.
            (None, _) => return Ok(Previous::None),
        };
        if let Some(commit) = entry
            .as_ref()
            .and_then(|entry| landed_on(entry, &place.base))
        {
            let named = entry.as_ref().and_then(|entry| entry.head.as_ref());
            if !self.holds_more(held, queue, named.or(ours.sent.as_ref()))? {
                return Ok(Previous::Landed(commit));
            }
        }
        let Some(id) = ours
            .id
            .clone()
            .or_else(|| entry.as_ref().map(|entry| entry.id.clone()))
        else {
            return Ok(Previous::None);
        };
        Ok(Previous::Earlier(EarlierSubmission {
            submit: ours.submits,
            id,
            replaced: false,
            verdict: entry.and_then(|entry| ended_as(queue, place, &entry.state)),
            sent: ours.sent.clone(),
        }))
    }

    /// The place's submission read held, its landing refused by the forge
    /// with `words`: the place waits on its caller to retry its kind's
    /// fix round with them, written once by compare-and-set while the
    /// place waits on that submission alone, its words and since standing
    /// as first written; nothing is started, launched, counted or decided
    /// for it
    /// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
    /// True when it was written now.
    pub(crate) fn landing_held(&self, id: &PlaceId, words: &str) -> bool {
        self.hold_landing(id, words).unwrap_or(false)
    }

    /// [`Engine::landing_held`]'s write: whether it was written now, or
    /// none where the place is gone or its state could not be written.
    fn hold_landing(&self, id: &PlaceId, words: &str) -> Option<bool> {
        self.ask(
            id,
            LandingHeld {
                words: words.to_string(),
            },
        )
    }

    /// The wait on a held landing ended by its submission's return to the
    /// queue; true when it was ended now.
    fn back_in_queue(&self, id: &PlaceId) -> bool {
        self.ask(id, BackInQueue).unwrap_or(false)
    }

    /// An entry of the place's branch on its base, waiting, under test or
    /// held, read while the place waits on its caller after a refusal or
    /// because the merge queue held nothing of its submission, or one
    /// decided after a refusal, made the place's submission: its id and its request the entry's,
    /// its verdict and its wait ended, its submits and the entry before it
    /// kept, written by compare-and-set only while the place still waits
    /// so. The settle then reads it as any submission of the place's
    /// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
    /// True when it was written now.
    fn read_after_refusal(&self, id: &PlaceId, entry: &Submission) -> bool {
        self.ask(
            id,
            ReadAfterRefusal {
                entry: entry.clone(),
            },
        )
        .unwrap_or(false)
    }

    /// The entry an intake took the place's request in as, recorded as
    /// the place's submission once read; true when it was recorded now.
    fn taken_in(&self, id: &PlaceId, submission: &Submission) -> bool {
        self.ask(
            id,
            TakenIn {
                submission: submission.clone(),
            },
        )
        .unwrap_or(false)
    }

    /// Drives `base`'s queue one round, once per repository and base in
    /// this command however many places wait on it. True when the round
    /// ran, so the place is read again.
    fn step_base(&self, queue: &dyn MergeQueue, repository: &str, base: &str) -> bool {
        let first = crate::lock(&self.stepped).insert((repository.to_string(), base.to_string()));
        if !first {
            return false;
        }
        matches!(queue.step(repository, base), Stepped::Stepped)
    }

    /// A due submission is made with no agent of the place live, and one
    /// that flume host's end cut off goes on: it waits on nothing else
    /// (each-wait-names-whom-or-what-it-waits-on). A place that its caller is
    /// dropping is not submitted: the settle that its drop runs first would
    /// land the work given up (a-drop-or-a-done-makes-the-work-over). A
    /// request the merge queue holds for the place, not yet taken in, is
    /// open and undecided, its base driven one round as an open submission's
    /// is, so an intake there takes it in.
    fn due(&self, held: &HeldState, queue: &dyn MergeQueue) -> bool {
        let ours = &held.submission;
        let place = &held.place;
        let ending = crate::lock(&self.ending).contains(&place.id);
        // One that waits until an agent has an amendment asks the merge queue
        // for nothing, but where a submit that was cut off may stand there.
        let waits = !ours.cut_off && holds_the_end(held);
        if ours.due && !ending && !waits && held.live_start().is_none() {
            // One that got no answer is asked again only after a while.
            if submits_again_at(ours).is_some_and(|at| self.host.now() < at) {
                return false;
            }
            return self.submit(&place.id, false).is_ok();
        }
        if ours.request.is_some() && ours.id.is_none() && ours.verdict.is_none() {
            return self.step_base(queue, &place.repository, &place.base);
        }
        false
    }

    /// Submits the place's branch at its head to its base, by flume host:
    /// asked of the engine's submitter where it holds one, a retry's with
    /// `retried`, else made here; or why it is not known to be made
    /// (a-worktree-names-its-one-submitter).
    pub(crate) fn submit(&self, id: &PlaceId, retried: bool) -> Result<(), NotMade> {
        match self.ask_submitter(SubmitterAct::Submit {
            place: id.clone(),
            retried,
        }) {
            Some(answer) => answer,
            None => self.submit_here(id, retried).map_err(NotMade::Refused),
        }
    }

    /// The subject that `place` is submitted under, [`subject_by`] the
    /// default branch as this host's copy holds it, read only where the
    /// subject turns on it.
    fn subject_of(&self, place: &PlaceRecord) -> Option<String> {
        let default = turns_on_default(place)
            .then(|| self.history.default_branch(&place.repository).ok())
            .flatten();
        subject_by(place, default.as_deref())
    }

    /// Submits the place's branch at its head to its base, holding no
    /// wait on the verdict
    /// (flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict):
    /// a base place's by its branch's name, at the revision where the
    /// merge queue says the branch lives, from the repository, and any
    /// other's from its worktree's head. A retry naming the submission
    /// submits whether or not one is due. The place is marked submitting,
    /// with no count, before the merge queue is called, and the submit is
    /// counted in the one write that records the merge queue's answer,
    /// its refusal among them, so no reader finds it counted without its
    /// answer.
    ///
    /// The base's records are read before any submit, the place's own
    /// read as a settle reads it: where they hold the branch landed on
    /// the base, with nothing more on it ([`Engine::holds_more`]), the
    /// place's work is over, landed, and nothing is submitted. So a host
    /// that restarted, or a caller's retry carried again, never submits
    /// anew a place whose submission landed while no settle read it
    /// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
    /// A place that holds no change against its base, as
    /// [`Engine::nothing_left`] reads it before the claim, is never
    /// submitted: its work is over as done in one write, which records the
    /// end that says so, and nothing is claimed or counted. Where the store
    /// refuses the end, nothing is written and the next settle reads the
    /// place again. A base place is submitted whatever it holds, and so is
    /// a place whose own entry stands in the queue, or may stand there
    /// unread, so none is left behind a place whose work is over
    /// (a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict).
    /// Where the merge queue answers the submit with the request that the
    /// place's open entry was taken in from, that entry stays the place's
    /// submission; and a refusal is read against the base's records
    /// again, as [`Engine::refused_at_submit`] reads it.
    ///
    /// A place with an amendment that no agent has is not submitted, and its
    /// work is not over as done: it waits on its caller's retry of a stage
    /// (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
    ///
    /// The same read says what became of the place's submission before this
    /// one, where flume holds no verdict of it: the claim's write tells the
    /// end it came to, and keeps one still live among the earlier ones,
    /// each read by its id until its end is known. Where that read gives no
    /// answer, nothing is claimed and nothing submitted: a due submission
    /// stays due
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    ///
    /// The claim's write clears the verdict of the submission before, and
    /// with it the revision its conflict was tested against. It keeps the
    /// branch's newest entry as the one before this submit. So a submit
    /// that flume host's end cut off goes on from
    /// the records: an entry of the place's there, which the cut-off submit
    /// made, becomes the place's submission, and nothing is submitted;
    /// where there is none, the place is submitted again; and where they,
    /// or the head that the entry is compared with, cannot be read, nothing
    /// is done, and the next settle reads them again
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    ///
    /// The error is why nothing was submitted, or the store's words where
    /// the merge queue answered and the store refused the record of it. A
    /// submit that the merge queue refused was made, its refusal the place's
    /// verdict.
    pub(crate) fn submit_here(&self, id: &PlaceId, retried: bool) -> Result<(), String> {
        let none =
            || format!("the place {id} has no submission to make: it is not live, or none is due");
        let written = |written: Result<bool, String>| {
            let unwritten = format!("the submission of the place {id} could not be written");
            match written {
                Ok(true) => Ok(()),
                Ok(false) => Err(unwritten),
                Err(why) => {
                    self.log(&why);
                    Err(format!("{unwritten}: {why}"))
                }
            }
        };
        let landed =
            |commit, with| written(self.over_or_why(id, Over::Landed { commit }, None, with));
        let unread = |reason: String| {
            let words = format!(
                "nothing of the place {id} is submitted while what became of its last submission cannot be read: {reason}"
            );
            // A retry's caller gets the words; a settle has none to tell, so
            // flume's log says them once.
            if !retried && self.lapses.first(&id.0, &words) {
                self.log(&words);
            }
            words
        };
        let Some(read) = self.store.read(id) else {
            return Err(none());
        };
        let held = read.state;
        if held.phase != Phase::Live || !(retried || held.submission.due) {
            return Err(none());
        }
        // A place past its lease's expiry submits nothing, its submission
        // left due until a renewal moves the expiry; an entry that a submit
        // cut off made before is read all the same
        // (a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing).
        let cut_off = held.submission.cut_off;
        let lapsed = self.lease_lapsed(&held).is_some();
        let past = || format!("the place {id} is past its lease's expiry, so it submits nothing");
        if lapsed && !cut_off {
            return Err(past());
        }
        let Some(queue) = self
            .bound(&held.place)
            .ok()
            .and_then(|bound| bound.merge_queue)
        else {
            return Err(format!("the place {id}'s merge queue is not bound"));
        };
        // The branch's newest entry now is never this submission, whose
        // entry is the one the submit makes, or the one an intake takes
        // its request in as later.
        let records = on_base(
            &held.place.base,
            queue.read_submission(&held.place.repository, &held.place.branch),
        );
        let could_not_read = matches!(records, SubmissionRead::CouldNotRead { .. });
        let newest = match records {
            SubmissionRead::Found { submission } => Some(submission),
            SubmissionRead::CouldNotRead { reason } if cut_off || submission_open(&held) => {
                return Err(unread(reason))
            }
            SubmissionRead::None | SubmissionRead::CouldNotRead { .. } => None,
        };
        let own = newest
            .clone()
            .filter(|newest| held.submission.before.as_ref() != Some(&newest.id));
        // One of a commit that came after the caller's word goes out of the
        // queue again, and that word is asked for anew. Where the branch stands
        // at the word's commit, this submit takes its place.
        if let Some(past) = own.as_ref().filter(|own| self.is_past_word(&held, own)) {
            let stands = self.stands_at_word(&held, queue.as_ref());
            if !stands.map_err(unread)? {
                self.taken_past_word(id, queue.as_ref(), past, None)?;
                let now = self.store.read(id).ok_or_else(none)?.state;
                return Err(may_send(&now).err().unwrap_or_else(none));
            }
        }
        // A submit that a stop cut off made an entry of the head as it was.
        // Work committed since is in no entry, so that one stands neither
        // for the place's submission nor for the end of its work. While the
        // head cannot be read, nobody knows which it is, and nothing is done.
        let made_at = own.as_ref().and_then(|own| own.head.as_ref());
        let outdated = match made_at.filter(|_| cut_off) {
            Some(made_at) => self
                .made_of_another(&held, made_at, queue.as_ref())
                .map_err(|reason| {
                    let branch = &held.place.branch;
                    unread(format!("the head of {branch} could not be read: {reason}"))
                })?,
            None => false,
        };
        if let Some(entry) = &own {
            if let Some(commit) = landed_on(entry, &held.place.base) {
                let own = is_ours(&held.submission, entry);
                let sent = held.submission.sent.as_ref().filter(|_| own);
                let more = self.work_left(&held, queue.as_ref(), entry.head.as_ref().or(sent));
                if !more.map_err(unread)? {
                    return landed(commit, OverWith::EntryMade(entry.clone()));
                }
            }
        }
        if cut_off {
            let made = own.as_ref().filter(|_| !outdated);
            if let Some(made) = made.filter(|own| own.target == held.place.base) {
                return written(self.made_before_the_end(id, made));
            }
            if lapsed {
                return Err(past());
            }
        }
        // A commit after the caller's word asks for the word again.
        let passed = self.word_passed(&held, queue.as_ref()).map_err(unread)?;
        let now = passed.then(|| self.store.read(id)).flatten();
        let held = now.map_or(held, |now| now.state);
        if let Some(why) = refuses_submission(&held).or_else(|| may_send(&held).err()) {
            return Err(why);
        }
        let earlier = match self
            .previous(&held, queue.as_ref(), newest.as_ref())
            .map_err(unread)?
        {
            Previous::None => None,
            Previous::Landed(commit) => return landed(commit, OverWith::Nothing),
            Previous::Earlier(earlier) => Some(earlier),
        };
        // An entry of the place's own that the queue holds, one whose
        // landing the forge refused among them, or a request of its that no
        // intake took in yet.
        let stands = could_not_read
            || submission_open(&held)
            || own.as_ref().is_some_and(|own| {
                own.state.open() || matches!(own.state, SubmissionState::Held { .. })
            });
        if !stands && !base_place(&held.place.kind) {
            if let Some(nothing) = self.nothing_left(&held, queue.as_ref()) {
                return written(self.ends_with_nothing(id, retried, nothing));
            }
        }
        let Some(state) = self.store.place_state(id) else {
            return Err(none());
        };
        let before = newest.map(|newest| newest.id);
        self.collect_before(id, retried);
        let claimed = self.ask_or_why(
            id,
            SubmissionClaimed {
                retried,
                earlier,
                was: held.submission.id.clone(),
                before: before.clone(),
            },
        );
        let mut claimed = match claimed {
            Ok(Some(Some(claimed))) => claimed,
            Ok(Some(None)) => return Err(none()),
            Ok(None) => return written(Ok(false)),
            Err(why) => return written(Err(why)),
        };
        let place = claimed.place.clone();
        let read_head = || {
            let held = self.store.read(id).ok_or_else(none)?.state;
            self.commit_to_send(may_send(&held)?, &place, queue.as_ref())
        };
        let not_sent = |reason: String, claimed: &Claimed, before: Option<String>| {
            let refused = self.submitted(id, Answered::Refused(reason), claimed, before);
            // A commit that came in the meantime has the place wait for
            // the word, and for no retry of the submission.
            if let Some(read) = self.store.read(id) {
                if let Err(why) = self.word_passed(&read.state, queue.as_ref()) {
                    self.log(&why);
                }
            }
            refused
        };
        let mut head = match read_head() {
            Ok(head) => head,
            Err(reason) => return not_sent(reason, &claimed, before),
        };
        // The place's own live entry at this head keeps its priority, which
        // its record gives: a merge queue gives an entry back only at the
        // priority it was made at, and otherwise makes a new one behind
        // those already queued (a-submission-carries-its-places-priority,
        // a-submit-at-its-live-entrys-head-gives-that-entry-back).
        let priority = own
            .as_ref()
            .filter(|own| own.state.open() && own.head.as_ref() == Some(sent(&head)))
            .and_then(|own| own.priority)
            .unwrap_or(claimed.priority);
        let mut of = SubmissionOf {
            place: state.id.clone(),
            launch: match &state.lease {
                Some(lease) => LaunchedBy::Lease {
                    launch: lease.launch.clone(),
                    number: lease.number,
                },
                None => LaunchedBy::Caller {
                    launch: place.launch_id.clone(),
                },
            },
            number: claimed.number,
            subject: self.subject_of(&place),
        };
        // The one call that gives the merge queue a commit to take. Its answer
        // names the commit that it took.
        let ask = |of: &SubmissionOf, head: &SubmitHead| {
            queue.submit(&place.place_ref(), of, head, priority)
        };
        let mut answered = ask(&of, &head);
        // A number that a submit whose answer was lost used for an earlier
        // commit is passed over for the next one. The head is read again, as
        // the entry can have the one that the branch came to meanwhile.
        while let Submitted::Another { submission } = &answered {
            self.history.anew();
            head = match read_head() {
                Ok(head) => head,
                Err(reason) => {
                    let held = self.store.read(id).ok_or_else(none)?.state;
                    if self.is_past_word(&held, submission) {
                        let asked = Some(claimed.number);
                        let taken = self.taken_past_word(id, queue.as_ref(), submission, asked);
                        return taken.map(drop).map_err(|why| self.unrecorded(id, why));
                    }
                    return not_sent(reason, &claimed, before);
                }
            };
            if submission.head.as_ref() == Some(sent(&head)) {
                break;
            }
            if claimed.number - claimed.prior.submits >= PASSED_NUMBERS {
                let reason = format!(
                    "the merge queue has other commits under each of the {PASSED_NUMBERS} numbers up to {}, the last one {}, and takes nothing of {}",
                    claimed.number, submission.id, place.branch
                );
                return self.submitted(id, Answered::Refused(reason), &claimed, before);
            }
            claimed.number += 1;
            of.number = claimed.number;
            answered = ask(&of, &head);
        }
        match answered {
            Submitted::Submitted { submission } | Submitted::Another { submission } => {
                let answer = Answered::Entry(&submission, sent(&head));
                self.submitted(id, answer, &claimed, before)
            }
            // The request the place's open entry was taken in from, opened
            // again: the entry stands in the queue, and stays the place's.
            Submitted::Requested { request } => {
                let at_head = |own: &Submission| {
                    own.state.open()
                        && own.request.as_ref() == Some(&request)
                        && own.head.as_ref().is_none_or(|made| made == sent(&head))
                };
                match own.filter(at_head) {
                    Some(open) => self.stays_open(id, &open, &claimed),
                    None => {
                        let answer = Answered::Request(request, sent(&head));
                        self.submitted(id, answer, &claimed, before)
                    }
                }
            }
            Submitted::Decided {
                submission,
                outcome,
                key,
            } => {
                let answer = Answered::Entry(&submission, sent(&head));
                self.submitted(id, answer, &claimed, before)?;
                self.outcome(id, outcome, || {
                    if let Some(key) = &key {
                        let _ = queue.confirm(&place.place_ref(), key);
                    }
                });
                Ok(())
            }
            Submitted::Refused { reason } => {
                self.refused_at_submit(id, queue.as_ref(), &claimed, before, reason)
            }
            Submitted::Unanswered { reason } => {
                self.unanswered_at_submit(id, queue.as_ref(), &claimed, before, reason)
            }
        }
    }

    /// The head of `place`'s branch, as the host's copy holds it: a base
    /// place's where its merge queue says it lives; none where the branch is
    /// gone, or why it cannot be read. A base place's branch can be gone once
    /// it landed. While the merge queue names a remote for it and the copy
    /// holds none of it there, that remote is asked. Once no ref of it is
    /// left, the merge queue names no remote, since it reads that from the
    /// branch, and the repository's own branch says whether it is gone.
    pub(crate) fn head_held(
        &self,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
    ) -> Result<Option<Revision>, String> {
        let (repository, branch) = (&place.repository, &place.branch);
        if !base_place(&place.kind) {
            return self.history.branch_held(repository, branch);
        }
        let reason = match self.base_place_held(place, queue) {
            Ok(head) => return Ok(Some(head)),
            Err(reason) => reason,
        };
        let remote = match queue.base_lives(repository, branch) {
            BaseLives::Remote { remote } => remote,
            BaseLives::Refused { reason } => return Err(reason),
            BaseLives::Local | BaseLives::Unlanded => {
                return self.history.branch_held(repository, branch);
            }
        };
        let head = self
            .fetcher()?
            .head(repository, &remote, branch, HeadFor::Submit);
        match head {
            RemoteHead::At { revision } => Ok(Some(revision)),
            RemoteHead::Lacks => Ok(None),
            RemoteHead::NoRemote => Err(reason),
            RemoteHead::Refused { reason } => Err(reason),
        }
    }

    /// The end of a place that holds no change against its base: the head
    /// compared, and words that name it and the base's revision that the
    /// place last took in, whose files are those at the head; none where it
    /// holds one, and where any of it cannot be read, so an unread history
    /// never ends work.
    ///
    /// The files are compared, never the commits, and with the revision
    /// last taken in, never with the base's newest head, which may have
    /// moved on since. That revision is the newest that the place's head
    /// holds of each of these: the revision it was cut from, the one its
    /// last conflict was tested against, and the base's head as the host's
    /// copy holds it, with no call to a remote
    /// (a-host-fetches-only-for-an-act-even-under-load,
    /// flumes-reads-start-no-git-process).
    fn nothing_left(&self, held: &HeldState, queue: &dyn MergeQueue) -> Option<NothingLeft> {
        let place = &held.place;
        let repository = &place.repository;
        let head = self.history.head(repository, &place.branch)?;
        let (base, _) = self.base_held(repository, &place.base, Some(queue)).ok()?;
        let mut taken = self
            .history
            .merge_base(repository, &head, &place.base_revision)?;
        for revision in held.submission.onto.iter().chain([&base]) {
            let shared = self.history.merge_base(repository, &head, revision)?;
            if self.history.holds_since(repository, &shared, &taken) {
                taken = shared;
            }
        }
        let same = self.history.same_files(repository, &head, &taken)?;
        same.then(|| {
            let short: String = taken.0.chars().take(7).collect();
            let words = format!(
                "nothing was left to do: {} holds the files of {} at {short}, so nothing is submitted; the last commit of its branch {} is {head}",
                place.short(),
                place.base,
                place.branch
            );
            NothingLeft { head, words }
        })
    }

    /// The place's work over as done with nothing submitted, its end
    /// recorded with the head compared and its words in the write that makes
    /// it so, while it is live with no agent running and its submission is
    /// due or `retried`. The head is never read again for the end, so a
    /// commit made since the comparison leaves the branch at another.
    fn ends_with_nothing(
        &self,
        id: &PlaceId,
        retried: bool,
        nothing: NothingLeft,
    ) -> Result<bool, String> {
        self.over_or_why(
            id,
            Over::Done,
            None,
            OverWith::NothingLeft {
                retried,
                words: nothing.words,
                head: nothing.head,
            },
        )
    }

    /// The merge queue's refusal of a submit, read against the base's
    /// records again first, the place's own read as before the submit's
    /// claim: a refusal is no outcome where the branch holds nothing left
    /// to merge because its work stands in the queue or landed. Where the
    /// records hold the branch landed on the base, the place's work is
    /// over, landed, in the write that counts the submit; where they hold
    /// an open entry of it, that entry stays the place's submission, read
    /// again at each settle; else the refusal is the place's verdict, as
    /// [`Engine::submitted`] records it
    /// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
    fn refused_at_submit(
        &self,
        id: &PlaceId,
        queue: &dyn MergeQueue,
        claimed: &Claimed,
        before: Option<String>,
        reason: String,
    ) -> Result<(), String> {
        match self.held_by_records(id, queue, claimed) {
            Some(written) => written,
            None => self.submitted(id, Answered::Refused(reason), claimed, before),
        }
    }

    /// A submit that got no answer, read against the base's records as a
    /// refusal is. Where they hold nothing of it, the submission stays due
    /// under its number, uncounted, and a settle asks again once its wait
    /// is over, reading the records first. Once as many got no answer as
    /// flume makes on its own, the place waits on its caller with the last
    /// words, as after a refusal
    /// (every-act-of-flume-is-safe-to-repeat,
    /// an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    fn unanswered_at_submit(
        &self,
        id: &PlaceId,
        queue: &dyn MergeQueue,
        claimed: &Claimed,
        before: Option<String>,
        reason: String,
    ) -> Result<(), String> {
        if let Some(written) = self.held_by_records(id, queue, claimed) {
            return written;
        }
        let earlier = claimed.prior.unanswered.as_ref();
        let times = earlier.map_or(0, |earlier| earlier.times) + 1;
        if usize::try_from(times).is_ok_and(|times| times <= SUBMIT_AGAIN.len()) {
            return self
                .ask_or_why(id, NoAnswer { words: reason })
                .map(drop)
                .map_err(|why| self.unrecorded(id, why));
        }
        let words = format!("it gave no answer to {times} submits, the last one: {reason}");
        self.submitted(id, Answered::Refused(words), claimed, before)
    }

    /// What the base's records hold of a submit whose answer names no entry,
    /// written: the place's work over where its branch landed with nothing
    /// more on it, or its open entry kept as its submission. None where they
    /// hold neither, or cannot be read.
    fn held_by_records(
        &self,
        id: &PlaceId,
        queue: &dyn MergeQueue,
        claimed: &Claimed,
    ) -> Option<Result<(), String>> {
        let (place, prior) = (&claimed.place, &claimed.prior);
        let own = match on_base(
            &place.base,
            queue.read_submission(&place.repository, &place.branch),
        ) {
            SubmissionRead::Found { submission }
                if prior.before.as_ref() != Some(&submission.id) =>
            {
                Some(submission)
            }
            _ => None,
        };
        if let Some((held, past)) = self.store.read(id).zip(own.as_ref()) {
            if self.is_past_word(&held.state, past) {
                // The word's commit is still to be sent, or a later settle
                // reads whether it is.
                if self.stands_at_word(&held.state, queue) != Ok(false) {
                    return None;
                }
                let asked = Some(claimed.number);
                let taken = self.taken_past_word(id, queue, past, asked);
                return Some(taken.map(drop).map_err(|why| self.unrecorded(id, why)));
            }
        }
        let landed = own.as_ref().and_then(|own| {
            let commit = landed_on(own, &place.base)?;
            let held = self.store.read(id)?.state;
            let whole = self.holds_more(&held, queue, own.head.as_ref()) == Ok(false);
            whole.then_some(commit)
        });
        if let Some(commit) = landed {
            let counted = OverWith::SubmitCounted(claimed.number);
            let written = self.over_or_why(id, Over::Landed { commit }, None, counted);
            return Some(written.map(drop).map_err(|why| self.unrecorded(id, why)));
        }
        own.filter(|own| own.state.open())
            .map(|open| self.stays_open(id, &open, claimed))
    }

    /// The entry `made`, which the merge queue made of a submit that flume
    /// host's end cut off, taken as the place's submission: counted once,
    /// in the one write that clears the mark, its state read by the settles
    /// after as any submission's. True when it was written now, or why the
    /// store refused it
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    fn made_before_the_end(&self, id: &PlaceId, made: &Submission) -> Result<bool, String> {
        let made = MadeBeforeTheEnd { made: made.clone() };
        Ok(self.ask_or_why(id, made)?.unwrap_or(false))
    }

    /// The submit counted, in one write, with the place's submission kept
    /// as `open`, the entry the base's records hold for its branch, open:
    /// its id, its request or the place's before the submit, and the
    /// place's earlier entry it never reads as its own as it stood before
    /// the submit, so a settle reads `open` again until it is decided.
    fn stays_open(&self, id: &PlaceId, open: &Submission, claimed: &Claimed) -> Result<(), String> {
        self.ask_or_why(
            id,
            StaysOpen {
                open: open.clone(),
                number: claimed.number,
                prior: claimed.prior.clone(),
            },
        )
        .map(drop)
        .map_err(|why| self.unrecorded(id, why))
    }

    /// Collects the place's inbox before flume submits it anew after an
    /// outcome, the one time a settle reads the inbox of a place whose
    /// submission is decided: anything pending for the place then is of a
    /// submission whose verdict flume holds, or of none of the place's,
    /// and is no outcome of the one it makes now, so the settles that
    /// follow collect that submission's alone, and an outcome flume acted
    /// on whose confirm the merge queue could not take is confirmed here,
    /// acted on no more.
    fn collect_before(&self, id: &PlaceId, retried: bool) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let place = &held.place;
        let ours = &held.submission;
        if held.phase != Phase::Live
            || !(retried || ours.due)
            || ours.verdict.is_none()
            || base_place(&place.kind)
        {
            return;
        }
        if let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) {
            self.collect(id, queue.as_ref(), &place.place_ref());
        }
    }

    /// The merge queue's answer to flume's submit recorded as the place's
    /// own, in one write with the submit's count: the entry it made, or
    /// the request it opened, the branch's newest entry before it never
    /// read as the place's, or its refusal, the place then waiting on its
    /// caller with the merge queue's words. An entry the merge queue gave
    /// back, the branch's newest before the submit, is the place's own and
    /// never held as the one before it: the earlier entry stays the one
    /// that the submission before the claim held
    /// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
    fn submitted(
        &self,
        id: &PlaceId,
        answer: Answered<'_>,
        claimed: &Claimed,
        before: Option<String>,
    ) -> Result<(), String> {
        let (submission, request, sent, refused) = match answer {
            Answered::Entry(entry, sent) => (Some(entry.clone()), None, Some(sent.clone()), None),
            Answered::Request(request, sent) => (None, Some(request), Some(sent.clone()), None),
            Answered::Refused(reason) => (None, None, None, Some(reason)),
        };
        self.ask_or_why(
            id,
            SubmitAnswered {
                submission,
                number: claimed.number,
                request,
                sent,
                prior: claimed.prior.clone(),
                before,
                refused,
            },
        )
        .map(drop)
        .map_err(|why| self.unrecorded(id, why))
    }

    /// The words for the asker of a submit of the place `id` whose answer
    /// from the merge queue the store refused with `why`. flume's log holds
    /// them too, since a settle that submits waits on no answer.
    fn unrecorded(&self, id: &PlaceId, why: String) -> String {
        let words = format!(
            "the merge queue answered the submission of the place {id}, which was not recorded: {why}"
        );
        self.log(&words);
        words
    }

    /// Acts on an outcome of the place's submission, or its refusal at
    /// submit: a failure or a conflict starts the kind's fix round with
    /// the merge queue's words. A base place has no stage to start: it
    /// waits on its caller with them, and where its kind names a fix,
    /// flume launches that fix. A failure or a conflict is acted on once
    /// for the submission flume made, decided in the write itself: two
    /// settles that read it at once, or one that reads it again from the
    /// record or the inbox, find the verdict held and change nothing, so
    /// it is counted once toward the kind's bound and never sends back
    /// over the fix round's agent (every-act-of-flume-is-safe-to-repeat).
    pub(crate) fn verdict(&self, id: &PlaceId, verdict: Verdict) {
        self.verdict_at(id, verdict, None, vec![], || {});
    }

    /// Acts on an outcome of the place's submission as
    /// [`Engine::verdict`] acts on its verdict, a conflict's at the
    /// base's revision the merge queue tested against, and takes a held
    /// landing as the place's wait, never as a verdict
    /// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands);
    /// true once the place's state holds what it decided, written now or
    /// before, so it may be confirmed. A held landing decides nothing,
    /// and the merge queue's record gives it again at each settle that
    /// reads the submission, so it is confirmed once the place's state is
    /// read and written for it. `confirm` runs once the place's state
    /// holds what the outcome decided, and before anything that write
    /// starts: see [`Engine::verdict_at`].
    pub(crate) fn outcome(
        &self,
        id: &PlaceId,
        outcome: SubmissionOutcome,
        confirm: impl FnOnce(),
    ) -> bool {
        let (onto, with) = match &outcome {
            SubmissionOutcome::Conflict { base, with, .. } => (Some(base.clone()), with.clone()),
            SubmissionOutcome::Held { words } => {
                let held = self.hold_landing(id, words).is_some();
                if held {
                    confirm();
                }
                return held;
            }
            SubmissionOutcome::Landed { commit } => {
                if let Some(done) = self.landed_behind(id, commit) {
                    if done {
                        confirm();
                    }
                    return done;
                }
                (None, vec![])
            }
            _ => (None, vec![]),
        };
        let Some(verdict) = verdict_of(outcome) else {
            return false;
        };
        self.verdict_at(id, verdict, onto, with, confirm)
    }

    /// The landing of the live place's own submission as `commit`, where the
    /// place's work goes on past it, as [`Engine::landed`] reads it: true once
    /// the place's state holds it, and false where nothing can be decided yet.
    /// None where the landing ends the work.
    fn landed_behind(&self, id: &PlaceId, commit: &Revision) -> Option<bool> {
        let held = self.store.read(id)?.state;
        let ours = &held.submission;
        if held.phase != Phase::Live {
            return None;
        }
        // A landing told already moves the place no more: the records say
        // whether its work is over.
        if matches!(ours.verdict, Some(Verdict::Landed { .. })) {
            return Some(true);
        }
        if !runs_again(&held) {
            let queue = self.bound(&held.place).ok()?.merge_queue?;
            let left = self
                .made_at(&held, queue.as_ref())
                .and_then(|at| self.work_left(&held, queue.as_ref(), at.as_ref()));
            match left {
                Ok(false) => return None,
                Ok(true) => {}
                Err(reason) => {
                    self.landing_unread(id, &reason);
                    return Some(false);
                }
            }
        }
        let behind = LandedBehind {
            was: ours.id.clone(),
            commit: commit.clone(),
        };
        Some(self.ask(id, behind).unwrap_or(false))
    }

    /// Acts on a verdict, a conflict's at `onto` where it is known, which
    /// the write that holds the verdict holds beside it, each other verdict
    /// holding none
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound);
    /// a base place's failure or conflict, where its kind names a fix,
    /// launches that fix as a conflict with its base does, decided in the
    /// write that holds the verdict, so it is acted on once
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    /// A base place's conflict that names the entries `with` it was
    /// contested with holds its wait on them in that write and launches
    /// nothing, the wait read at once after.
    /// True once the place's state holds it, written now or before; false
    /// where the place is gone or its state could not be written.
    ///
    /// `confirm` runs once that write holds the verdict, and before the
    /// fix round's stage starts or the base place's fix launches. A start
    /// writes the stage begun again and then opens its agent and sends its
    /// prompt, which can take long. A reader in that time, another settle
    /// or status among them, so never finds the stage begun again while
    /// the merge queue still owes the outcome. A settle beside this one
    /// reads the verdict held and collects no inbox, so the confirm here
    /// is the one the outcome gets.
    fn verdict_at(
        &self,
        id: &PlaceId,
        verdict: Verdict,
        onto: Option<Revision>,
        with: Vec<Contester>,
        confirm: impl FnOnce(),
    ) -> bool {
        let limit = self.defaults.send_backs;
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let places = self.fix_place_of(&read.state);
        // A base place's failure counts toward its kind's bound at the
        // base's revision the host's copy holds as it is read
        // (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
        let onto = match (&verdict, onto) {
            (Verdict::Failed { .. }, None) if base_place(&read.state.place.kind) => {
                self.base_as_held(&read.state.place)
            }
            (_, onto) => onto,
        };
        let kept = matches!(verdict, Verdict::Landed { .. })
            .then(|| self.kept_head(&read.state.place))
            .flatten();
        let back = self.ask(
            id,
            VerdictGiven {
                kept,
                verdict,
                onto,
                with,
                limit,
                places,
            },
        );
        let Some(back) = back else {
            return false;
        };
        confirm();
        match back {
            Some(After::Back(target)) => {
                self.start_stage(id, target, None);
            }
            Some(After::Fix(number, found)) => self.launch_fix(id, number, Some(&found)),
            Some(After::Contested) => self.contested(id),
            None => {}
        }
        true
    }

    /// Found work from the kind's last stage starts the kind's fix round
    /// with the findings as its words where the fix round is a stage
    /// before it, once the agent that stopped short is quiet and ended,
    /// so the place never has two agents
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    /// A found from any other stage, and from a last stage that is its
    /// kind's own fix round, goes back nowhere: it changes nothing here,
    /// its agent kept as any stop-short's, and is taken as needing an
    /// answer, which a caller's retry gives. True when it changed
    /// something. It reads the stage at `at`, else the current stage.
    pub(crate) fn found_work(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let Some(index) = at
            .or(held.current)
            .filter(|index| sent_back_by(&held, *index))
        else {
            return false;
        };
        if let Some(start) = held.stages[index]
            .start
            .clone()
            .filter(|start| !start.exited())
        {
            let reading = self.read_agent(id, &start);
            if reading.state != AgentState::Stopped {
                if !reading.quiet() {
                    return false;
                }
                if self.close_agent(id, &start).is_err() {
                    return false;
                }
            }
            self.record_of(id, Some(&start.identity));
        }
        let limit = self.defaults.send_backs;
        let back = self.ask(id, WorkFound { at, index, limit });
        match back.flatten() {
            Some(Some(target)) => {
                self.start_stage(id, target, None);
                true
            }
            Some(None) => true,
            None => false,
        }
    }

    /// The place's work is over, its end committed to flume's store
    /// before the write that makes it so, and nothing written where the
    /// store refuses it: true where the place's work is over
    /// (an-act-is-done-only-after-its-event-is-committed).
    pub(crate) fn over(&self, id: &PlaceId, over: Over) -> bool {
        self.over_when(id, over, None, OverWith::Nothing)
    }

    /// [`Engine::over`], in the one write where `with` holds of the held
    /// state it reads and changes it first, the end of the work carrying
    /// `words` where given: so a person's round that drops a place is
    /// taken with the place's end, once, with flume's words of it
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
    /// every-act-of-flume-is-safe-to-repeat). A landing place that holds no
    /// change against its base is over by it too, as done, `with`
    /// recording the end that stands in place of a done's. False where
    /// `with` does not
    /// hold, as where the place's work is over already. The end
    /// names the head of the branch that flume keeps of the place, as it
    /// stands before the write ([`Engine::kept_head`]), and of a dropped
    /// place that of the branch that its launch goes on from
    /// ([`Engine::goes_on_from`]).
    pub(crate) fn over_when(
        &self,
        id: &PlaceId,
        over: Over,
        words: Option<String>,
        with: OverWith,
    ) -> bool {
        self.over_or_why(id, over, words, with).unwrap_or(false)
    }

    /// [`Engine::over_when`], or why the store refused the write.
    pub(crate) fn over_or_why(
        &self,
        id: &PlaceId,
        over: Over,
        words: Option<String>,
        with: OverWith,
    ) -> Result<bool, String> {
        let read = self.store.read(id);
        let dropped = matches!(over, Over::Dropped);
        let head = read.and_then(|read| {
            let place = &read.state.place;
            let goes_on = dropped.then(|| self.goes_on_from(place)).flatten();
            goes_on.or_else(|| self.kept_head(place))
        });
        let ended = WorkOver {
            head,
            over,
            words,
            with,
        };
        let ended = self.ask_or_why(id, ended);
        Ok(ended?.unwrap_or(false))
    }
}

/// How many numbers a submit passes over at most, each one that the merge
/// queue has for another commit.
const PASSED_NUMBERS: u32 = 20;

/// What the merge queue answered a submit with: the entry that it made or the
/// request that it holds, of the commit that it was asked to take, or why it
/// took none.
enum Answered<'a> {
    Entry(&'a Submission, &'a Revision),
    Request(String, &'a Revision),
    Refused(String),
}

/// The revision that `head` is submitted at.
pub(crate) fn sent(head: &SubmitHead) -> &Revision {
    match head {
        SubmitHead::Worktree { head } => head,
        SubmitHead::Branch { revision, .. } => revision,
    }
}

/// read-submission's answer as a place on `base` takes it: a branch
/// passed over decides that branch alone, so the read stands past every
/// other one, and where the branch passed over is the base, the one
/// branch flume submits the place to, the place's own submission could
/// not be read, whatever the other branches gave.
pub(crate) fn on_base(base: &str, across: ReadAcross) -> SubmissionRead {
    match across
        .passed_over
        .into_iter()
        .find(|over| over.branch == base)
    {
        Some(over) => SubmissionRead::CouldNotRead {
            reason: format!("{}: {}", over.branch, over.words),
        },
        None => across.read,
    }
}

/// The merge queue's read of the place's branch as the place's own, on
/// its base: a submission it held before the place was launched, an
/// earlier place's of the same name, reads as none.
pub(crate) fn own_read(held: &HeldState, across: ReadAcross) -> SubmissionRead {
    match on_base(&held.place.base, across) {
        SubmissionRead::Found { submission }
            if held.submission.before.as_ref() == Some(&submission.id) =>
        {
            SubmissionRead::None
        }
        read => read,
    }
}

/// What a settle that names no place read of each branch with nothing
/// submitted that nothing was heard of, by its repository: each repository
/// read once for them all, and nothing kept outside that settle
/// (a-settle-reads-only-the-places-where-something-is-pending).
#[derive(Default)]
pub(crate) struct Unsubmitted(Mutex<BTreeMap<(String, String), ReadAcross>>);

impl Unsubmitted {
    fn of(&self, place: &PlaceRecord) -> Option<ReadAcross> {
        let key = (place.repository.clone(), place.branch.clone());
        crate::lock(&self.0).get(&key).cloned()
    }
}

/// One such settle's keeping of what it read.
pub(crate) struct UnsubmittedWhile<'a>(&'a Unsubmitted);

impl Drop for UnsubmittedWhile<'_> {
    fn drop(&mut self) {
        crate::lock(&self.0 .0).clear();
    }
}

/// Whether the merge queue can hold something that flume gave it of the
/// place: flume submitted it, keeps an earlier entry of it, or holds a
/// submit that has no answer yet or that a stop cut off. While the place waits
/// for a word that a commit passed, a busy merge queue may take a submit that
/// it was asked before.
fn something_submitted(held: &HeldState) -> bool {
    let ours = &held.submission;
    ours.made() || ours.cut_off || !ours.earlier.is_empty() || word_lapsed(held).is_some()
}

/// What one read of the place's inbox came to.
#[derive(Default)]
struct Collected {
    /// It changed something.
    changed: bool,
    /// It answered, and passed over no branch the place is submitted to.
    read: bool,
}

/// What stands of the submission before the one being made.
enum Previous {
    /// There is none, or it has its verdict, or it has no entry.
    None,
    Landed(Revision),
    Earlier(EarlierSubmission),
}

/// The commit `submission` landed as, where the merge queue landed it on
/// `base`.
fn landed_on(submission: &Submission, base: &str) -> Option<Revision> {
    match &submission.state {
        SubmissionState::Landed { commit } if submission.target == base => Some(commit.clone()),
        _ => None,
    }
}

/// The merge queue's refusal the place waits on its caller after, in the
/// wait's words; none where it waits on none.
pub(crate) fn refusal(held: &HeldState) -> Option<String> {
    waits_after_refusal(held)
        .then(|| held.submission.waiting.clone())
        .flatten()
}

/// Whether the place waits on its submission alone: live, submitted by
/// flume with nothing due and no verdict taken since, no stage live, and
/// its last stage delivered or finished, a statechart's run over and a
/// base place's always, so a held
/// entry read again after a caller's retry raises no wait.
pub(crate) fn waits_on_its_submission(held: &HeldState) -> bool {
    let ours = &held.submission;
    held.phase == Phase::Live
        && ours.made()
        && !ours.due
        && ours.verdict.is_none()
        && stages_over(held)
}

/// Whether no stage of the live place runs or comes, so that its head may be
/// sent ([`may_send`]); not where the close of its elaboration left it nothing
/// more to do.
pub(crate) fn stages_over(held: &HeldState) -> bool {
    held.phase == Phase::Live
        && held.live_start().is_none()
        && !crate::elaborations::runs_nothing_more(held)
        && may_send(held).is_ok()
}

/// Whether a stage of the place runs or comes still, or the run of its
/// statechart is not over.
fn stages_to_come(held: &HeldState) -> bool {
    let runs = held.chart.as_ref().is_some_and(|chart| !chart.over);
    crate::sending::stage_to_come(held).is_some()
        || (runs && !crate::elaborations::runs_nothing_more(held))
}

/// Whether a stage of the place runs again, or comes, since flume submitted
/// it, so that a landing of that submission ends nothing, also while the stage
/// waits on the caller: its commits are sent when it ends. A retry past a
/// landing that the forge refused is none, since that landing is what its
/// caller asked for: it ends the work once [`Engine::stage_goes_on`] says that
/// nothing goes on
/// (a-held-landing-that-lands-during-a-retry-ends-the-retry).
fn runs_again(held: &HeldState) -> bool {
    let ours = &held.submission;
    let landed = matches!(ours.verdict, Some(Verdict::Landed { .. }));
    (submission_open(held) || landed) && !ours.past_refusal && !stages_over(held)
}

/// The words of the wait of a place whose submission the merge queue holds
/// nothing of, `newest` the newest entry of its branch where the records
/// hold one, its base named where it is not `base`.
fn nothing_held(newest: Option<&Submission>, base: &str) -> String {
    let nothing = "the merge queue holds nothing of its submission";
    let Some(newest) = newest else {
        return nothing.into();
    };
    let state = match &newest.state {
        SubmissionState::Landed { .. } => "landed",
        SubmissionState::Failed { .. } => "failed",
        SubmissionState::Conflict { .. } => "conflicted with its base",
        SubmissionState::Withdrawn => "was withdrawn",
        SubmissionState::Held { .. } => "is held",
        SubmissionState::Waiting | SubmissionState::UnderTest => "is open",
    };
    let onto = match newest.target == base {
        true => String::new(),
        false => format!(" to {}", newest.target),
    };
    format!(
        "{nothing}; the newest entry of its branch, #{}{onto}, {state}",
        newest.id
    )
}

/// Whether an outcome of `submission`, by the merge queue's id, decides
/// the place: the entry flume's submit last made, or, while the place's
/// request is not yet read taken in, any entry but the one before it. An
/// earlier submission's, acted on when it was given first, or an earlier
/// place's of the same name, decides nothing now.
fn decides(ours: &SubmissionHeld, submission: &str) -> bool {
    match &ours.id {
        Some(id) => id == submission,
        None => ours.request.is_some() && ours.before.as_deref() != Some(submission),
    }
}

/// Whether the entry read is the place's submission: the one flume's
/// submit made, or one an intake took in from the request it opened, at the
/// commit that flume sent. The entry before that submit is none, though it
/// came of the same request.
fn is_ours(ours: &SubmissionHeld, submission: &Submission) -> bool {
    ours.id.as_ref() == Some(&submission.id)
        || (of_its_request(ours, submission) && sent_as(ours, submission))
}

/// Whether `submission` is an entry of the request that flume's last submit
/// opened, past the entry before that submit.
fn of_its_request(ours: &SubmissionHeld, submission: &Submission) -> bool {
    ours.request.is_some()
        && submission.request == ours.request
        && ours.before.as_ref() != Some(&submission.id)
}

/// Whether `submission` holds the commit that flume sent, as far as both are
/// known.
pub(crate) fn sent_as(ours: &SubmissionHeld, submission: &Submission) -> bool {
    match (&submission.head, &ours.sent) {
        (Some(head), Some(sent)) => head == sent,
        _ => true,
    }
}

/// Whether `submission` was taken in from the place's request at another
/// commit than the one flume sent, and is no submission of the place.
fn of_another_commit(ours: &SubmissionHeld, submission: &Submission) -> bool {
    ours.id.is_none() && of_its_request(ours, submission) && !sent_as(ours, submission)
}

/// A decided entry's outcome as the merge queue's record gives it; a
/// conflict found before any test names the base's revision where it
/// lives, as the host's copy holds it, and is read at a later settle where
/// that cannot be read
/// (a-host-fetches-only-for-an-act-even-under-load).
fn recorded(
    queue: &dyn MergeQueue,
    place: &PlaceRecord,
    state: &SubmissionState,
) -> Option<SubmissionOutcome> {
    match state {
        SubmissionState::Landed { commit } => Some(SubmissionOutcome::Landed {
            commit: commit.clone(),
        }),
        SubmissionState::Failed { words } => Some(SubmissionOutcome::Failed {
            words: words.clone(),
        }),
        SubmissionState::Conflict {
            files,
            base,
            words,
            with,
        } => {
            let base = match base {
                Some(base) => base.clone(),
                None => match queue.base_held(&place.repository, &place.base) {
                    BaseRevision::At { revision } => revision,
                    BaseRevision::Refused { .. } | BaseRevision::Unlanded => return None,
                },
            };
            Some(SubmissionOutcome::Conflict {
                files: files.clone(),
                base,
                words: words.clone(),
                with: with.clone(),
            })
        }
        SubmissionState::Waiting
        | SubmissionState::UnderTest
        | SubmissionState::Withdrawn
        | SubmissionState::Held { .. } => None,
    }
}

/// The words of a landed place that waits on the entry `id` of `what`.
fn held_still(what: &str, id: &str) -> String {
    format!("the merge queue holds the {what} {id} still: the place is tidied once it is decided, or withdrawn there")
}

/// The end an entry in `state` came to, in the words an outcome of it has:
/// none while it is live, or while a conflict's base cannot be read.
pub(crate) fn ended_as(
    queue: &dyn MergeQueue,
    place: &PlaceRecord,
    state: &SubmissionState,
) -> Option<Verdict> {
    match state {
        SubmissionState::Withdrawn => Some(Verdict::Withdrawn),
        state => recorded(queue, place, state).and_then(verdict_of),
    }
}

/// Whether the stage at `index` ended short having found work that sends
/// the place back: the kind's last stage, its fix round a stage before
/// it, not yet started nor refused past the kind's bound. A found from
/// any other stage, and from a last stage that is its kind's fix round,
/// is no send-back, since no stage before it can do that work again, and
/// is taken as needing an answer. The settle and status read it alike, so
/// status never says a place waits on an answer that the next settle
/// sends back, nor the reverse.
pub(crate) fn sent_back_by(held: &HeldState, index: usize) -> bool {
    let stage = &held.stages[index];
    held.phase == Phase::Live
        && found_goes_back(held, index)
        && stage.state == StageState::EndedShort
        && stage.end.as_ref().and_then(|end| end.needs) == Some(StopKind::FoundWork)
        && held.submission.waiting.is_none()
}

/// Whether found work from the stage at `index` would send the place
/// back: the kind's last stage, its fix round a stage before it. A found
/// from any other stage is taken as needing an answer, and its agent kept
/// open for one as any such stop-short's, so the stop-short and the
/// settle read it alike.
pub(crate) fn found_goes_back(held: &HeldState, index: usize) -> bool {
    index + 1 == held.stages.len() && fix_round_of(held).is_some_and(|round| round < index)
}

/// The kind's fix round, the one reading of it the send-back, the move a
/// place past its bound waits on and a found all take: the position of
/// the stage the kind's last stage names for a failed submission, that
/// last stage where it names none, and none for a kind with no stages.
/// weir refuses a name that is no stage of the kind, so the last stage
/// stands only where it names none.
pub(crate) fn fix_round_of(held: &HeldState) -> Option<usize> {
    let last = held.stages.len().checked_sub(1)?;
    let named = held
        .place
        .kind
        .stages
        .last()
        .and_then(|stage| stage.send_back_to.as_ref());
    Some(
        named
            .and_then(|name| held.stages.iter().position(|stage| &stage.name == name))
            .unwrap_or(last),
    )
}

/// An outcome as the answer reports it: the merge queue removes nothing
/// of a place. A conflict's words name the files contested and the base's
/// revision the merge queue tested against, which the fix round's agent
/// merges into the place's branch and commits before anything else, and
/// each entry it was contested with where the merge queue names one;
/// flume merges nothing itself (flume-never-commits-merges-rebases-or-lands).
/// A held outcome decides nothing, and reaches no verdict, nor does the
/// notice of a hold on the branch.
fn verdict_of(outcome: SubmissionOutcome) -> Option<Verdict> {
    Some(match outcome {
        SubmissionOutcome::Landed { commit } => Verdict::Landed {
            commit,
            place_removed: false,
            branch_removed: false,
        },
        SubmissionOutcome::Failed { words } => Verdict::Failed { words },
        SubmissionOutcome::Held { .. } | SubmissionOutcome::BranchHeld { .. } => return None,
        SubmissionOutcome::Conflict {
            files,
            base,
            words,
            with,
        } => {
            let words = format!(
                "{words}\n\nThe files contested: {}.\nThe base's revision the merge queue tested against: {base}.{}",
                files.join(", "),
                crate::take::entries_line(&with)
            );
            Verdict::Conflict { files, words }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pending::{pending, BaseRead, Pending};
    use crate::telemetry::tests::{World, REPOSITORY};
    use crate::{Answer, Step};
    use flume_seams::Host;

    /// A due submission of a kind with stages, of a base place and of a
    /// statechart kind is made at once: it waits on the merge queue, its
    /// policy or a question, and on nothing a caller put beside them
    /// (each-wait-names-whom-or-what-it-waits-on).
    #[test]
    fn a_due_submission_is_made_with_nothing_to_keep_it_back() {
        let world = World::new();
        let KindsRead::Read { mut kinds, .. } =
            world.kinds.read_kinds(REPOSITORY, &Revision::new("any"))
        else {
            panic!("the world's kinds");
        };
        kinds.push(Kind {
            name: "train".into(),
            branch_prefix: "train".into(),
            stages: vec![],
            ..kinds[0].clone()
        });
        world.kinds.set_kinds(REPOSITORY, kinds);
        let staged = world.launch("one");
        let charted = world.launch("two");
        let answer = world.engine().launch(&Launch {
            repository: REPOSITORY.into(),
            kind: "train".into(),
            name: "spring".into(),
            base: "main".into(),
            ..Launch::default()
        });
        let Answer::Launched { place: train, .. } = answer else {
            panic!("the base place's launch answered {answer:?}");
        };
        let engine = world.engine();
        for (id, chart) in [(staged, false), (charted, true), (train.place, false)] {
            let branch = world.store.held(&id).expect("the place").place.branch;
            world.git.commit(REPOSITORY, &branch, &["mend.rs"]);
            engine.update(&id, |held| {
                for stage in &mut held.stages {
                    crate::telemetry::tests::delivered(stage);
                }
                held.submission.due = true;
                Step::Write(())
            });
            let mut held = world.store.held(&id).expect("the place");
            if chart {
                held.chart = Some(
                    serde_json::from_value(serde_json::json!({
                        "state": { "regions": { "main": "passed" }, "entered_at": { "main": 1 } },
                        "template": "",
                        "over": true,
                    }))
                    .expect("a chart that is over"),
                );
            }
            assert!(engine.due(&held, &*world.queue), "{id} is submitted");
            let submission = world.store.held(&id).expect("the place").submission;
            assert_eq!((submission.submits, submission.due), (1, false), "{id}");
        }
    }

    /// settling's "A submit left at a stop".
    #[test]
    fn the_start_marks_each_ask_its_last_run_left() {
        let world = World::new();
        let KindsRead::Read { mut kinds, .. } =
            world.kinds.read_kinds(REPOSITORY, &Revision::new("any"))
        else {
            panic!("the world's kinds");
        };
        kinds.push(Kind {
            name: "train".into(),
            branch_prefix: "train".into(),
            stages: vec![],
            ..kinds[0].clone()
        });
        world.kinds.set_kinds(REPOSITORY, kinds);
        let fix = world.launch("one");
        let neither = world.launch("two");
        let answer = world.engine().launch(&Launch {
            repository: REPOSITORY.into(),
            kind: "train".into(),
            name: "spring".into(),
            base: "main".into(),
            ..Launch::default()
        });
        let Answer::Launched { place: train, .. } = answer else {
            panic!("the base place's launch answered {answer:?}");
        };
        let train = train.place;
        let engine = world.engine();
        engine.update(&fix, |held| {
            held.submission.submitting = true;
            Step::Write(())
        });
        engine.update(&train, |held| {
            held.take.asking = true;
            Step::Write(())
        });
        let was = world.store.held(&neither).expect("the other fix");
        world.queue.log.clear();
        let reads = world.queue.bounds().len();

        world.engine().end_acts_left();

        let ours = world.store.held(&fix).expect("the fix").submission;
        assert_eq!(
            (ours.cut_off, ours.submitting, ours.due, ours.submits),
            (true, false, true, 0),
            "{ours:?}"
        );
        let take = world.store.held(&train).expect("the base place").take;
        assert_eq!((take.cut_off, take.asking), (true, true), "{take:?}");
        assert_eq!(
            world.store.held(&neither).expect("the other fix"),
            was,
            "a place that asked nothing"
        );
        assert_eq!(
            world.queue.log.calls(),
            Vec::<String>::new(),
            "asked of the merge queue"
        );
        assert_eq!(world.queue.bounds().len(), reads, "read of the merge queue");

        // The fix is pending for its submit alone once its agent ended.
        engine.update(&fix, |held| {
            for stage in &mut held.stages {
                crate::telemetry::tests::delivered(stage);
            }
            // And each of its processes with it.
            for hold in &mut held.start_holds {
                hold.ended_at = Some(1_000_000);
            }
            Step::Write(())
        });
        let owing = engine.owing();
        let now = world.host.now();
        let held = |id: &PlaceId| world.store.held(id).expect("the place");
        assert_eq!(
            pending(&held(&fix), &owing, now, None, true),
            Some(Pending::Submission)
        );
        let quiet = BaseRead {
            on_branch: 1,
            unlaunched: false,
        };
        assert_eq!(
            pending(&held(&train), &owing, now, Some(&quiet), true),
            Some(Pending::Base)
        );
    }
}
