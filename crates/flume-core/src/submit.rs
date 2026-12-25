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
//! the work over. A failure or a conflict starts the kind's fix round, as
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
//! A base place's submission is made only by its caller's retry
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

use crate::base::{base_place, submission_open, waits_after_refusal, waits_unheld};
use crate::fixes::{decide, Found};
use crate::start::Starts;
use crate::{Engine, Step};
use flume_seams::*;

/// How long a settle leaves a request that the merge queue has not taken
/// in, from its submit or its last read, before it reads it again
/// (a-host-fetches-only-for-an-act-even-under-load).
const REQUEST_AGAIN: Seconds = 5 * 60;

/// The end of a landing place that holds no change against its base.
struct NothingLeft {
    /// The commit at the branch's head whose files were compared.
    head: Revision,
    /// flume's words of it, naming the base, its revision and the head.
    words: String,
}

impl Engine {
    /// The submission's step for a live place; true when it changed
    /// something. Its inbox is asked only while its submission is open: a
    /// place flume has not submitted, or whose outcome it holds, has
    /// nothing pending in the merge queue for a settle to collect, and
    /// its withdrawal and its landing by hand are read from the record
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
        let across = queue.read_submission(&place.repository, &place.branch);
        let newest = match on_base(&place.base, across.clone()) {
            SubmissionRead::Found { submission } => Some(submission),
            SubmissionRead::None | SubmissionRead::CouldNotRead { .. } => None,
        };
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
                SubmissionState::Landed { commit } if submission.target == place.base => self.over(
                    id,
                    Over::Landed {
                        commit: commit.clone(),
                    },
                ),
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
    /// number passes to the live one. An own entry landed ends the work.
    /// True when it wrote something
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    fn follow_newer(&self, held: &HeldState, queue: &dyn MergeQueue, newest: &Submission) -> bool {
        let (ours, place) = (&held.submission, &held.place);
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
                SubmissionRead::CouldNotRead { .. } => return false,
                SubmissionRead::None => None,
                SubmissionRead::Found { submission } => {
                    if let Some(commit) = landed_on(&submission, &place.base) {
                        return self.over(&place.id, Over::Landed { commit });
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
        let was = ours.id.clone();
        self.update(&place.id, |held| {
            if !waits_on_its_submission(held) || held.submission.id != was {
                return Step::Keep(false);
            }
            let ours = &mut held.submission;
            if let Some((id, verdict)) = &end {
                ours.earlier.push(EarlierSubmission {
                    submit: ours.submits,
                    id: id.clone(),
                    replaced: false,
                    verdict: Some(verdict.clone()),
                });
                ours.submits += 1;
            }
            ours.id = Some(newest.id.clone());
            ours.request = newest.request.clone();
            ours.request_read = None;
            ours.waiting = None;
            ours.landing_refused = false;
            Step::Write(true)
        })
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
                SubmissionRead::CouldNotRead { .. } => return false,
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
        self.update(&place.id, |held| {
            if !waits_on_its_submission(held) || held.submission.waiting.is_some() {
                return Step::Keep(false);
            }
            held.submission.waiting = Some(words.clone());
            Step::Write(true)
        })
        .unwrap_or(false)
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
        self.update(&place.id, |held| {
            if !waits_on_its_submission(held) || held.submission.request.as_deref() != Some(request)
            {
                return Step::Keep(false);
            }
            let ours = &mut held.submission;
            ours.request_read = Some(now);
            match &read {
                RequestRead::Held => ours.waiting = None,
                RequestRead::NotHeld { words } => {
                    ours.waiting = Some(format!(
                        "the merge queue does not hold its submission: {words}"
                    ));
                }
                RequestRead::CouldNotRead { .. } => {}
            }
            Step::Write(true)
        })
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
        let now = self.host.now();
        let of = EndOf::BranchHeld {
            branch: branch.into(),
            check: hold.check.clone(),
            file: hold.file.clone(),
            since: hold.since,
        };
        self.update(id, |held| {
            if held.phase != Phase::Live {
                return Step::Keep(None);
            }
            if held.ends.iter().any(|end| end.same(&of)) {
                return Step::Keep(Some(false));
            }
            held.ends.push(EndHeld {
                of: of.clone(),
                read_at: now,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
            Step::Write(Some(true))
        })
        .flatten()
    }

    /// The wait of a place whose submission the merge queue held nothing of
    /// ended, its entry read live again; true when it was ended now.
    fn end_unheld(&self, id: &PlaceId) -> bool {
        self.update(id, |held| {
            if !waits_unheld(held) {
                return Step::Keep(false);
            }
            held.submission.waiting = None;
            Step::Write(true)
        })
        .unwrap_or(false)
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
                self.update(id, |held| {
                    held.submission.unread = Some(reason.clone());
                    Step::Write(())
                });
                Collected::default()
            }
            Inbox::Outcomes {
                outcomes,
                passed_over,
            } => {
                let mut changed = self
                    .update(id, |held| {
                        let ours = &mut held.submission;
                        let was = ours.unread.take();
                        let moved = ours.passed_over != passed_over;
                        ours.passed_over = passed_over.clone();
                        Step::Write(was.is_some() || moved)
                    })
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
                                self.end_earlier(id, &handed.submission, Some(verdict))
                            }
                            // A landing the forge refused ends nothing.
                            None => true,
                        };
                        whole &= told;
                        if told {
                            confirm();
                        }
                    } else if !decides(ours, &handed.submission)
                        || acted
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
        match on_base(
            &place.base,
            queue.read_submission(&place.repository, &place.branch),
        ) {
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
                SubmissionRead::CouldNotRead { .. } => continue,
                SubmissionRead::None => None,
                SubmissionRead::Found { submission } => {
                    match ended_as(queue, place, &submission.state) {
                        Some(Verdict::Withdrawn) if one.replaced => None,
                        Some(verdict) => Some(verdict),
                        None => continue,
                    }
                }
            };
            changed |= self.end_earlier(&place.id, &one.id, end);
        }
        changed
    }

    /// The earlier submission `entry` ended as `verdict`, which the same
    /// write records as its end and lets go of; or let go of with nothing
    /// told, where none is given. True when that write was made.
    fn end_earlier(&self, id: &PlaceId, entry: &str, verdict: Option<Verdict>) -> bool {
        self.update(id, |held| {
            let earlier = &mut held.submission.earlier;
            let Some(at) = earlier.iter().position(|one| one.id == entry) else {
                return Step::Keep(false);
            };
            match &verdict {
                Some(_) => earlier[at].verdict = verdict.clone(),
                None => {
                    earlier.remove(at);
                }
            }
            Step::Write(true)
        })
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
            return Ok(Previous::Landed(commit));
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
        self.update(id, |held| {
            if held.submission.landing_refused || !waits_on_its_submission(held) {
                return Step::Keep(false);
            }
            held.submission.waiting = Some(format!(
                "the forge refused the submission's landing: {words}"
            ));
            held.submission.landing_refused = true;
            Step::Write(true)
        })
    }

    /// The wait on a held landing ended by its submission's return to the
    /// queue; true when it was ended now.
    fn back_in_queue(&self, id: &PlaceId) -> bool {
        self.update(id, |held| {
            if !end_held_wait(&mut held.submission) {
                return Step::Keep(false);
            }
            Step::Write(true)
        })
        .unwrap_or(false)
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
        self.update(id, |held| {
            if !(waits_after_refusal(held) || waits_unheld(held)) {
                return Step::Keep(false);
            }
            let ours = &mut held.submission;
            ours.id = Some(entry.id.clone());
            ours.request = entry.request.clone();
            ours.request_read = None;
            ours.verdict = None;
            ours.waiting = None;
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// The entry an intake took the place's request in as, recorded as
    /// the place's submission once read; true when it was recorded now.
    fn taken_in(&self, id: &PlaceId, submission: &Submission) -> bool {
        self.update(id, |held| {
            let ours = &mut held.submission;
            if ours.id.is_some() || ours.request.is_none() || submission.request != ours.request {
                return Step::Keep(false);
            }
            ours.id = Some(submission.id.clone());
            Step::Write(true)
        })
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
    /// (each-wait-names-whom-or-what-it-waits-on). A request the merge queue holds for the place, not yet taken
    /// in, is open and undecided, its base driven one round as an open
    /// submission's is, so an intake there takes it in.
    fn due(&self, held: &HeldState, queue: &dyn MergeQueue) -> bool {
        let ours = &held.submission;
        let place = &held.place;
        if ours.due && held.live_start().is_none() {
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
    /// the base, the place's work is over, landed, and nothing is
    /// submitted. So a host that restarted, or a caller's retry carried
    /// again, never submits anew a place whose submission landed while no
    /// settle read it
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
    /// where there is none, the place is submitted again; and where they
    /// cannot be read, nothing is done, and the next settle reads them
    /// again
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    ///
    /// The error is why nothing was submitted. A submit that the merge
    /// queue refused was made, its refusal the place's verdict.
    pub(crate) fn submit_here(&self, id: &PlaceId, retried: bool) -> Result<(), String> {
        let none =
            || format!("the place {id} has no submission to make: it is not live, or none is due");
        let unwritten = || format!("the submission of the place {id} could not be written");
        let unread = |reason: String| {
            format!(
                "nothing of the place {id} is submitted while what became of its last submission cannot be read: {reason}"
            )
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
        if let Some(commit) = own
            .as_ref()
            .and_then(|own| landed_on(own, &held.place.base))
        {
            return self
                .over(id, Over::Landed { commit })
                .then_some(())
                .ok_or_else(unwritten);
        }
        if cut_off {
            if let Some(made) = own.as_ref().filter(|own| own.target == held.place.base) {
                return self
                    .made_before_the_end(id, made)
                    .then_some(())
                    .ok_or_else(unwritten);
            }
            if lapsed {
                return Err(past());
            }
        }
        let earlier = match self
            .previous(&held, queue.as_ref(), newest.as_ref())
            .map_err(unread)?
        {
            Previous::None => None,
            Previous::Landed(commit) => {
                return self
                    .over(id, Over::Landed { commit })
                    .then_some(())
                    .ok_or_else(unwritten);
            }
            Previous::Earlier(earlier) => Some(earlier),
        };
        let was = held.submission.id.clone();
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
                return self
                    .ends_with_nothing(id, retried, nothing)
                    .then_some(())
                    .ok_or_else(unwritten);
            }
        }
        let before = newest.map(|newest| newest.id);
        self.collect_before(id, retried);
        let claimed = self.update(id, |held| {
            if held.phase != Phase::Live || !(retried || held.submission.due) {
                return Step::Keep(None);
            }
            let prior = held.submission.clone();
            // The submission before, where no settle wrote its verdict
            // meanwhile: its end told by this write where it is known.
            if let Some(earlier) = &earlier {
                if submission_open(held)
                    && held.submission.id == was
                    && !prior.earlier.iter().any(|one| one.id == earlier.id)
                {
                    held.submission.earlier.push(earlier.clone());
                }
            }
            held.submission.due = false;
            held.submission.cut_off = false;
            held.submission.submitting = true;
            if let Some(previous) = held.submission.id.take() {
                held.submission.before = Some(previous);
            }
            if before.is_some() {
                held.submission.before = before.clone();
            }
            held.submission.request = None;
            held.submission.request_read = None;
            held.submission.verdict = None;
            held.submission.onto = None;
            held.submission.waiting = None;
            held.submission.landing_refused = false;
            // A caller's retry while a base place waits on the entries its
            // conflict named ends the wait: the new submission's outcome
            // decides anew
            // (a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry).
            held.contested = None;
            Step::Write(Some((held.place.clone(), prior, held.priority)))
        });
        let Some(Some((place, prior, priority))) = claimed else {
            return Err(claimed.map_or_else(unwritten, |_| none()));
        };
        let head = if base_place(&place.kind) {
            match self.base_place_head(&place, queue.as_ref()) {
                Ok(revision) => SubmitHead::Branch {
                    branch: place.branch.clone(),
                    revision,
                },
                Err(reason) => {
                    let reason =
                        format!("the head of {} could not be read: {reason}", place.branch);
                    self.submitted(id, None, None, &prior, before, Some(reason));
                    return Ok(());
                }
            }
        } else {
            SubmitHead::Worktree {
                head: self
                    .history
                    .head(&place.repository, &place.branch)
                    .unwrap_or_else(|| place.base_revision.clone()),
            }
        };
        // The place's own live entry at this head keeps its priority, which
        // its record gives: a merge queue gives an entry back only at the
        // priority it was made at, and otherwise makes a new one behind
        // those already queued (a-submission-carries-its-places-priority,
        // a-submit-at-its-live-entrys-head-gives-that-entry-back).
        let sent = match &head {
            SubmitHead::Worktree { head } => head,
            SubmitHead::Branch { revision, .. } => revision,
        };
        let priority = own
            .as_ref()
            .filter(|own| own.state.open() && own.head.as_ref() == Some(sent))
            .and_then(|own| own.priority)
            .unwrap_or(priority);
        match queue.submit(&place.place_ref(), &head, priority) {
            Submitted::Submitted { submission } => {
                self.submitted(id, Some(&submission), None, &prior, before, None)
            }
            // The request the place's open entry was taken in from, opened
            // again: the entry stands in the queue, and stays the place's.
            Submitted::Requested { request } => {
                match own.filter(|own| own.state.open() && own.request.as_ref() == Some(&request)) {
                    Some(open) => self.stays_open(id, &open, &prior),
                    None => self.submitted(id, None, Some(request), &prior, before, None),
                }
            }
            Submitted::Decided {
                submission,
                outcome,
                key,
            } => {
                self.submitted(id, Some(&submission), None, &prior, before, None);
                self.outcome(id, outcome, || {
                    if let Some(key) = &key {
                        let _ = queue.confirm(&place.place_ref(), key);
                    }
                });
            }
            Submitted::Refused { reason } => {
                self.refused_at_submit(id, queue.as_ref(), &place, &prior, before, reason)
            }
        }
        Ok(())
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
    fn ends_with_nothing(&self, id: &PlaceId, retried: bool, nothing: NothingLeft) -> bool {
        let now = self.host.now();
        self.over_when(id, Over::Done, None, |held| {
            if !(retried || held.submission.due) || held.live_start().is_some() {
                return false;
            }
            held.submission.cut_off = false;
            held.ends.push(EndHeld {
                of: EndOf::Nothing {
                    words: nothing.words.clone(),
                    head: Some(nothing.head.clone()),
                },
                read_at: now,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
            true
        })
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
        place: &PlaceRecord,
        prior: &SubmissionHeld,
        before: Option<String>,
        reason: String,
    ) {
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
        if let Some(commit) = own.as_ref().and_then(|own| landed_on(own, &place.base)) {
            self.over_when(id, Over::Landed { commit }, None, |held| {
                held.submission.submitting = false;
                held.submission.submits += 1;
                true
            });
            return;
        }
        match own.filter(|own| own.state.open()) {
            Some(open) => self.stays_open(id, &open, prior),
            None => self.submitted(id, None, None, prior, before, Some(reason)),
        }
    }

    /// The entry `made`, which the merge queue made of a submit that flume
    /// host's end cut off, taken as the place's submission: counted once,
    /// in the one write that clears the mark, its state read by the settles
    /// after as any submission's. True when it was written now
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    fn made_before_the_end(&self, id: &PlaceId, made: &Submission) -> bool {
        self.update(id, |held| {
            let live = held.phase == Phase::Live;
            let ours = &mut held.submission;
            if !(live && ours.cut_off) {
                return Step::Keep(false);
            }
            ours.cut_off = false;
            ours.due = false;
            ours.submits += 1;
            ours.id = Some(made.id.clone());
            ours.request = made.request.clone();
            replaced_by(ours, Some(&made.id));
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// Marks each submit and each take that a place's held state says is
    /// being asked as cut off: flume host alone asks them
    /// (a-worktree-names-its-one-submitter), so, read as it starts and
    /// before it answers its socket, each is its last run's, which ended
    /// before the merge queue answered. A submit is due again, and the
    /// place's next settle goes on from the merge queue's records, as a
    /// take's does. It reads held state alone and asks the merge queue
    /// nothing, each place marked in one write
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub fn mark_cut_off(&self) {
        let left = |held: &HeldState| {
            held.phase == Phase::Live
                && (held.submission.submitting || (held.take.asking && !held.take.cut_off))
        };
        for read in self.store.read_every() {
            if !left(&read.state) {
                continue;
            }
            self.update(&read.state.place.id, |held| {
                if !left(held) {
                    return Step::Keep(());
                }
                let ours = &mut held.submission;
                if ours.submitting {
                    ours.submitting = false;
                    ours.cut_off = true;
                    ours.due = true;
                }
                if held.take.asking {
                    held.take.cut_off = true;
                }
                Step::Write(())
            });
        }
    }

    /// The submit counted, in one write, with the place's submission kept
    /// as `open`, the entry the base's records hold for its branch, open:
    /// its id, its request or the place's before the submit, and the
    /// place's earlier entry it never reads as its own as it stood before
    /// the submit, so a settle reads `open` again until it is decided.
    fn stays_open(&self, id: &PlaceId, open: &Submission, prior: &SubmissionHeld) {
        self.update(id, |held| {
            let ours = &mut held.submission;
            ours.submitting = false;
            ours.submits += 1;
            ours.id = Some(open.id.clone());
            ours.request = open.request.clone().or_else(|| prior.request.clone());
            ours.before = prior.before.clone();
            ours.earlier.retain(|one| one.id != open.id);
            Step::Write(())
        });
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
    /// `prior`, the submission before the claim, held
    /// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
    fn submitted(
        &self,
        id: &PlaceId,
        submission: Option<&Submission>,
        request: Option<String>,
        prior: &SubmissionHeld,
        before: Option<String>,
        refused: Option<String>,
    ) {
        let now = self.host.now();
        self.update(id, |held| {
            held.submission.submitting = false;
            held.submission.request_read = request.as_ref().map(|_| now);
            held.submission.submits += 1;
            match &refused {
                Some(reason) => refuse(&mut held.submission, reason),
                None => replaced_by(
                    &mut held.submission,
                    submission.map(|submission| submission.id.as_str()),
                ),
            }
            held.submission.id = submission.map(|submission| submission.id.clone());
            held.submission.request = submission
                .and_then(|submission| submission.request.clone())
                .or_else(|| request.clone());
            if before.is_some() {
                held.submission.before = before.clone();
            }
            if held.submission.id.is_some() && held.submission.before == held.submission.id {
                held.submission.before = prior
                    .before
                    .clone()
                    .filter(|earlier| held.submission.id.as_ref() != Some(earlier));
            }
            Step::Write(())
        });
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
            _ => (None, vec![]),
        };
        let Some(verdict) = verdict_of(outcome) else {
            return false;
        };
        self.verdict_at(id, verdict, onto, with, confirm)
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
        let now = self.host.now();
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let place_of = self.fix_place_of(&read.state);
        // A base place's failure counts toward its kind's bound at the
        // base's revision the host's copy holds as it is read
        // (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
        let onto = match (&verdict, onto) {
            (Verdict::Failed { .. }, None) if base_place(&read.state.place.kind) => {
                self.base_as_held(&read.state.place)
            }
            (_, onto) => onto,
        };
        let mut unended = false;
        let back = self.update(id, |held| {
            if matches!(verdict, Verdict::Failed { .. } | Verdict::Conflict { .. })
                && held.submission.verdict.is_some()
            {
                return Step::Keep(None);
            }
            // A verdict on a held landing ends its wait, each arm below
            // writing the place's next.
            end_held_wait(&mut held.submission);
            held.submission.verdict = Some(verdict.clone());
            held.submission.onto = onto
                .clone()
                .filter(|_| matches!(verdict, Verdict::Conflict { .. }));
            let (cause, words) = match &verdict {
                Verdict::Landed { commit, .. } => {
                    // The landing's end is committed before the write that
                    // makes the place over; where the store refuses it, the
                    // place stays live and nothing is confirmed, so the
                    // merge queue gives the outcome again
                    // (flume-confirms-an-outcome-only-once-it-acted-on-it).
                    if held.phase == Phase::Live
                        && self.commit_end(held, "landed", Some(commit)).is_err()
                    {
                        unended = true;
                        return Step::Keep(None);
                    }
                    if held.phase == Phase::Live {
                        held.phase = Phase::Over {
                            over: Over::Landed {
                                commit: commit.clone(),
                            },
                            kept: None,
                        };
                    }
                    held.submission.due = false;
                    return Step::Write(None);
                }
                Verdict::Withdrawn => {
                    held.submission.waiting =
                        Some("the merge queue withdrew the submission".into());
                    return Step::Write(None);
                }
                Verdict::Refused { reason } => {
                    refuse(&mut held.submission, reason);
                    return Step::Write(None);
                }
                Verdict::Failed { words } => ("the submission failed", words),
                Verdict::Conflict { words, .. } => {
                    ("the submission conflicted with its base", words)
                }
            };
            if held.phase != Phase::Live {
                return Step::Write(None);
            }
            // A statechart place's outcome is evidence its statechart
            // reads at the next tick: no fix round starts, and its words
            // wait for the stage the run enters next
            // (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
            if let Some(chart) = held.chart.as_mut() {
                chart.words = crate::chart::failure_words(&held.submission);
                return Step::Write(None);
            }
            if base_place(&held.place.kind) {
                let submission = held.submission.id.clone().unwrap_or_default();
                if let (Verdict::Conflict { files, words }, false) = (&verdict, with.is_empty()) {
                    held.contested = Some(ContestedHeld {
                        cause: FixCause::Conflicted { submission },
                        queue: held.place.base.clone(),
                        with: with.clone(),
                        onto: onto.clone(),
                        files: files.clone(),
                        words: words.clone(),
                        since: now,
                    });
                    held.submission.waiting = None;
                    return Step::Write(Some(After::Contested));
                }
                let found = Found::submission(&held.place, &submission, &verdict, onto.as_ref());
                if let (Some(_), Some(found)) = (&held.place.fixes_as, found) {
                    held.submission.waiting = Some(found.said.clone());
                    let fix = decide(held, &found, limit, now, &place_of);
                    return Step::Write(fix.map(|number| After::Fix(number, found)));
                }
                held.submission.waiting = Some(format!("{cause}: {words}"));
                return Step::Write(None);
            }
            Step::Write(fix_round(held, limit, cause, words).map(After::Back))
        });
        let Some(back) = back.filter(|_| !unended) else {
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
                if let Closed::Refused { reason } = self.agent_on(&start).close() {
                    self.failed_end(id, &start.identity, &reason);
                    return false;
                }
            }
            self.record_of(id, Some(&start.identity));
        }
        let limit = self.defaults.send_backs;
        let back = self.update(id, |held| {
            if held.live_start().is_some() || at.or(held.current) != Some(index) {
                return Step::Keep(None);
            }
            if !sent_back_by(held, index) {
                return Step::Keep(None);
            }
            let words = held.stages[index]
                .end
                .as_ref()
                .and_then(|end| end.words.clone())
                .unwrap_or_default();
            let cause = format!("the {} stage found work", held.stages[index].name);
            Step::Write(Some(fix_round(held, limit, &cause, &words)))
        });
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
        self.over_when(id, over, None, |_| true)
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
    /// hold, as where the place's work is over already.
    pub(crate) fn over_when(
        &self,
        id: &PlaceId,
        over: Over,
        words: Option<String>,
        with: impl Fn(&mut HeldState) -> bool,
    ) -> bool {
        let now = self.host.now();
        self.update(id, |held| {
            if !matches!(held.phase, Phase::Live) {
                return Step::Keep(words.is_none());
            }
            if !with(held) {
                return Step::Keep(false);
            }
            let commit = match &over {
                Over::Landed { commit } => Some(commit),
                Over::Dropped | Over::Done => None,
            };
            if self.commit_end(held, over.word(), commit).is_err() {
                return Step::Keep(false);
            }
            held.phase = Phase::Over {
                over: over.clone(),
                kept: None,
            };
            held.submission.due = false;
            end_held_wait(&mut held.submission);
            if let Some(words) = &words {
                held.ends.push(EndHeld {
                    of: EndOf::Over {
                        over: over.clone(),
                        words: Some(words.clone()),
                    },
                    read_at: now,
                    delivery_recorded: false,
                    answer: None,
                    claim: None,
                });
            }
            Step::Write(true)
        })
        .unwrap_or(false)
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

/// Each earlier submission with no end known replaced by the one the merge
/// queue answered flume's submit with, so its withdrawal is flume's own;
/// the one whose entry `entry` the merge queue gave back is no earlier one,
/// and goes.
fn replaced_by(ours: &mut SubmissionHeld, entry: Option<&str>) {
    ours.earlier.retain(|one| Some(one.id.as_str()) != entry);
    for one in &mut ours.earlier {
        one.replaced = true;
    }
}

/// The commit `submission` landed as, where the merge queue landed it on
/// `base`.
fn landed_on(submission: &Submission, base: &str) -> Option<Revision> {
    match &submission.state {
        SubmissionState::Landed { commit } if submission.target == base => Some(commit.clone()),
        _ => None,
    }
}

/// The merge queue's refusal of the place's submission held as its
/// verdict, the place waiting on its caller with the merge queue's words.
fn refuse(ours: &mut SubmissionHeld, reason: &str) {
    end_held_wait(ours);
    ours.verdict = Some(Verdict::Refused {
        reason: reason.into(),
    });
    ours.waiting = Some(format!("the merge queue refused the submission: {reason}"));
}

/// The merge queue's refusal the place waits on its caller after, in the
/// wait's words; none where it waits on none.
pub(crate) fn refusal(held: &HeldState) -> Option<String> {
    waits_after_refusal(held)
        .then(|| held.submission.waiting.clone())
        .flatten()
}

/// Ends the wait on a held landing, where the place waits on one, its
/// words with it; true where it did.
fn end_held_wait(ours: &mut SubmissionHeld) -> bool {
    if !ours.landing_refused {
        return false;
    }
    ours.landing_refused = false;
    ours.waiting = None;
    true
}

/// Whether the place waits on its submission alone: live, submitted by
/// flume with nothing due and no verdict taken since, no stage live, and
/// its last stage delivered or finished, a statechart's run over and a
/// base place's always, so a held
/// entry read again after a caller's retry raises no wait.
fn waits_on_its_submission(held: &HeldState) -> bool {
    let ours = &held.submission;
    held.phase == Phase::Live
        && ours.made()
        && !ours.due
        && ours.verdict.is_none()
        && held.live_start().is_none()
        && match &held.chart {
            Some(chart) => chart.over,
            None => held.stages.last().is_none_or(|last| {
                matches!(last.state, StageState::Delivered | StageState::Finished)
            }),
        }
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
/// submit made, or one an intake took in from the request it opened. The
/// entry before that submit is none, though it came of the same request.
fn is_ours(ours: &SubmissionHeld, submission: &Submission) -> bool {
    ours.id.as_ref() == Some(&submission.id)
        || (ours.request.is_some()
            && submission.request == ours.request
            && ours.before.as_ref() != Some(&submission.id))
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

/// The end an entry in `state` came to, in the words an outcome of it has:
/// none while it is live, or while a conflict's base cannot be read.
fn ended_as(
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

/// The kind's fix round decided in held state: the stage [`fix_round_of`]
/// reads, and every stage from it not reached again, counted as one
/// going-back against the last stage's bound, flume's default where it
/// sets none; past the bound, the place waits on its caller with `cause`
/// and the words
/// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
/// The fix round lets go of its stage's count, so it counts only what is
/// made after it, and leaves every later stage's as it stands. The stage
/// keeps `words`, which each fresh agent of it gets, past the bound too, so
/// a caller's retry of it has the newest; every later stage's are cleared,
/// and what a retry gave any of them that no agent read. The stage to
/// start; none past the bound.
fn fix_round(held: &mut HeldState, limit: u32, cause: &str, words: &str) -> Option<usize> {
    let allowed = held
        .place
        .kind
        .stages
        .last()?
        .send_back_limit
        .unwrap_or(limit);
    let target = fix_round_of(held)?;
    for stage in held.stages.iter_mut().skip(target) {
        stage.sent_back = None;
        stage.untaken = None;
    }
    held.stages[target].sent_back = Some(words.to_string());
    if held.submission.send_backs >= allowed {
        held.submission.waiting = Some(format!(
            "{cause}: {words}. The place went back {} times, as many as its kind allows",
            held.submission.send_backs
        ));
        return None;
    }
    held.submission.send_backs += 1;
    held.submission.waiting = None;
    held.submission.due = false;
    held.stages[target].counts = None;
    for stage in held.stages.iter_mut().skip(target) {
        stage.state = StageState::NotReached;
        stage.room = None;
        stage.made_from = None;
    }
    held.current = Some(target);
    Some(target)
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

/// What follows a verdict's write: the place's fix round started at a
/// stage, a base place's fix launched by its number for
/// what found it, or a base place's wait on the entries its conflict
/// named read.
enum After {
    Back(usize),
    Fix(u32, Found),
    Contested,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pending::{pending, BaseRead, Pending};
    use crate::telemetry::tests::{World, REPOSITORY};
    use crate::Answer;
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
                    stage.state = StageState::Delivered;
                    stage.start = None;
                }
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
                held.submission.due = true;
                Step::Write(())
            });
            let held = world.store.held(&id).expect("the place");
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

        world.engine().mark_cut_off();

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
                stage.state = StageState::Delivered;
                stage.start = None;
            }
            Step::Write(())
        });
        let owing = engine.owing();
        let now = world.host.now();
        let held = |id: &PlaceId| world.store.held(id).expect("the place");
        assert_eq!(
            pending(&held(&fix), &owing, now, None),
            Some(Pending::Submission)
        );
        let quiet = BaseRead {
            on_branch: 1,
            unlaunched: false,
            due: false,
        };
        assert_eq!(
            pending(&held(&train), &owing, now, Some(&quiet)),
            Some(Pending::Base)
        );
    }
}
