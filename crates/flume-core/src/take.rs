//! A base place's take of its base
//! (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask):
//! at its caller's ask, and never at a settle's, the base named by its
//! branch at the revision where the merge queue says it lives is
//! submitted to the base place's own branch through the merge queue
//! seam's take, from the repository, with no wait on the verdict and no
//! agent started. The merge queue forms the merge, runs the branch's
//! checks and lands it or says why not; flume forms no merge
//! (flume-never-commits-merges-rebases-or-lands). The take is a fact of
//! the place's document alone: claimed before the merge queue is called
//! and counted in the write that records its answer, as a submit is.
//!
//! An ask is refused, naming why, for a place that is no base place, a
//! base place whose submission is open, one whose work is over and one
//! with a fix live; an ask while a take is open answers that take. Each
//! settle of a live base place whose take is open reads the take from the
//! merge queue seam's read-taken of its branch, never an inbox, an entry
//! read before the take was asked never read as it, and acts on each
//! outcome once (flume-confirms-an-outcome-only-once-it-acted-on-it): a
//! landing is held with its commit and moves nothing else of the place; a
//! conflict or a failure launches the fix its kind names, by
//! compare-and-set in the write that holds it, counting toward the kind's
//! bound, or, where its kind names none, has the base place wait on its
//! caller with the merge queue's words; a refusal or a withdrawal is
//! held, and launches nothing; a landing the forge refused keeps the take
//! open with its words. A take that does not land is an end of the place,
//! delivered once to its recipients.

use crate::base::{base_place, submission_open};
use crate::fixes::{decide, Found};
use crate::{Answer, Engine, Step};
use flume_seams::*;

/// What the claim of a take found.
enum Claim {
    /// The take is claimed, its merge queue to be called.
    Claimed,
    /// A take is open, which the ask answers.
    Open,
    /// The ask is refused, with why.
    Refused(String),
}

impl Engine {
    /// The base place `place` takes its base in through the merge queue,
    /// at its caller's ask, by flume host: asked of the engine's submitter
    /// where it holds one, the place's status then its answer, or its
    /// refusal in flume host's words; else made here
    /// (a-worktree-names-its-one-submitter).
    pub fn take_base(&self, place: &PlaceId) -> Answer {
        match self.ask_submitter(SubmitterAct::Take {
            place: place.clone(),
        }) {
            Some(Ok(())) => self.acted(Act::Take, place),
            Some(Err(words)) => Answer::refused(words),
            None => self.take_here(place),
        }
    }

    /// The base place `place` takes its base in through the merge queue,
    /// at its caller's ask: refused, naming why, for a place that is no
    /// base place, one whose work is over, one whose submission is open
    /// and one with a fix live; an ask while a take is open answers that
    /// take and writes nothing; otherwise the take claimed in one write,
    /// the newest take of the base into its branch and the base's
    /// revision read, the seam's take called, and its answer recorded
    /// with the take counted in one write, a refusal held as its verdict.
    /// It starts no agent, and the answer is the place's status.
    pub(crate) fn take_here(&self, place: &PlaceId) -> Answer {
        self.settle_attended();
        let Some(read) = self.store.read(place) else {
            return Answer::refused(format!("no place {place} stands on this host"));
        };
        let held = read.state;
        if !base_place(&held.place.kind) {
            return Answer::refused(format!(
                "the place {place} is no base place: only a base place takes its base in (212)"
            ));
        }
        let Some(queue) = self
            .bound(&held.place)
            .ok()
            .and_then(|bound| bound.merge_queue)
        else {
            return Answer::refused(format!(
                "the base place {place}'s repository binds no merge queue, so it takes nothing in"
            ));
        };
        let claimed = self.update(place, |held| {
            if held.phase == Phase::Live && held.take.open() {
                return Step::Keep(Claim::Open);
            }
            if let Some(why) = refused(held) {
                return Step::Keep(Claim::Refused(why));
            }
            let take = &mut held.take;
            take.asking = true;
            if let Some(previous) = take.id.take() {
                take.before = Some(previous);
            }
            take.request = None;
            take.verdict = None;
            take.held = None;
            Step::Write(Claim::Claimed)
        });
        match claimed {
            Some(Claim::Claimed) => {}
            Some(Claim::Open) => return self.acted(Act::Take, place),
            Some(Claim::Refused(why)) => return Answer::refused(why),
            None => {
                return Answer::refused(format!(
                    "the base place {place}'s take could not be written"
                ))
            }
        }
        let record = &held.place;
        let (repository, branch, base) = (&record.repository, &record.branch, &record.base);
        // The newest take of the base into the branch now is never this
        // take, whose entry is the one the take makes.
        let before = match queue.read_taken(repository, branch, base).read {
            SubmissionRead::Found { submission } => Some(submission.id),
            SubmissionRead::None | SubmissionRead::CouldNotRead { .. } => None,
        };
        let revision = self.revision_of(repository, base, queue.as_ref(), HeadFor::Take);
        let asked = self.host.now();
        let answer = match &revision {
            Ok(revision) => queue.take(&record.place_ref(), revision),
            Err(reason) => Submitted::Refused {
                reason: format!("the revision of {base} could not be read: {reason}"),
            },
        };
        let (id, request, outcome) = match answer {
            Submitted::Submitted { submission } => (Some(submission.id), submission.request, None),
            Submitted::Requested { request } => (None, Some(request), None),
            Submitted::Decided {
                submission,
                outcome,
                ..
            } => (
                Some(submission.id),
                submission.request,
                Some(outcome.into()),
            ),
            Submitted::Refused { reason } => (None, None, Some(Taken::Refused(reason))),
        };
        let limit = self.defaults.send_backs;
        let place_of = self.fix_place_of(&held);
        let fix = self.update(place, |held| {
            let take = &mut held.take;
            if !take.asking {
                return Step::Keep(None);
            }
            take.asking = false;
            take.takes += 1;
            take.revision = revision.clone().ok();
            take.asked = Some(asked);
            take.id = id.clone();
            take.request = request.clone();
            if before.is_some() {
                take.before = before.clone();
            }
            let fix = match outcome.clone() {
                Some(outcome) => hold_outcome(held, outcome, limit, asked, &place_of),
                None => None,
            };
            Step::Write(fix)
        });
        if let Some(Some((number, found))) = fix {
            self.launch_fix(place, number, Some(&found));
        }
        self.acted(Act::Take, place)
    }

    /// The settle's read of a live base place's open take, before its
    /// forecast: read-taken of its branch, the entry taken as the take's
    /// by the merge queue's id it holds, or, where it holds none, by
    /// being no entry read before the take was asked; and its outcome
    /// acted on once, in one write by compare-and-set: landed, failed, in
    /// conflict or withdrawn held as its verdict, a conflict or a failure
    /// launching its fix after; a landing the forge refused keeping the
    /// take open with its words. A read that could not be read acts on
    /// nothing, and the next settle reads again.
    pub(crate) fn collect_take(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let place = &held.place;
        if held.phase != Phase::Live || !base_place(&place.kind) || !held.take.open() {
            return;
        }
        let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
            return;
        };
        let SubmissionRead::Found { submission } = queue
            .read_taken(&place.repository, &place.branch, &place.base)
            .read
        else {
            return;
        };
        if !ours(&held.take, &submission) {
            return;
        }
        let taken = Taken::of(&submission.state);
        let now = self.host.now();
        let limit = self.defaults.send_backs;
        let place_of = self.fix_place_of(&held);
        let fix = self.update(id, |held| {
            if held.phase != Phase::Live || !held.take.open() || !ours(&held.take, &submission) {
                return Step::Keep(None);
            }
            let take = &mut held.take;
            // A take whose asking command ended before it recorded the
            // merge queue's answer is counted once its entry is read.
            if take.asking {
                take.asking = false;
                take.takes += 1;
                take.asked = take.asked.or(Some(now));
            }
            take.id = Some(submission.id.clone());
            let Some(taken) = taken.clone() else {
                return Step::Write(None);
            };
            Step::Write(hold_outcome(held, taken, limit, now, &place_of))
        });
        if let Some(Some((number, found))) = fix {
            self.launch_fix(id, number, Some(&found));
        }
    }
}

/// Why `held` takes nothing in now, none where it may: its work is over,
/// its submission is open, or a fix of its is live.
fn refused(held: &HeldState) -> Option<String> {
    let place = &held.place.id;
    if held.phase != Phase::Live {
        return Some(format!(
            "the work of the base place {place} is over, so it takes nothing in (63, 212)"
        ));
    }
    if submission_open(held) || held.submission.submitting {
        let id = held
            .submission
            .id
            .as_ref()
            .map(|id| format!(" #{id}"))
            .unwrap_or_default();
        return Some(format!(
            "the base place {place}'s submission{id} is open, so it takes nothing in until the merge queue decides it (111, 212)"
        ));
    }
    if let Some(fix) = held.fixes.iter().find(|fix| fix.ended == FixEnded::Live) {
        return Some(format!(
            "the base place {place}'s fix {} is live, so it takes nothing in until the fix ends (203, 212)",
            fix.place
        ));
    }
    None
}

/// Whether the entry read-taken gave is the take's: the entry flume's
/// take made, by the merge queue's id; or, where it holds none, one taken
/// in from the request the merge queue answered with, or while it holds
/// neither, any entry but the one read before the take was asked.
fn ours(take: &TakeHeld, submission: &Submission) -> bool {
    match (&take.id, &take.request) {
        (Some(id), _) => *id == submission.id,
        (None, Some(request)) => submission.request.as_ref() == Some(request),
        (None, None) => take.before.as_ref() != Some(&submission.id),
    }
}

/// What a take came to as flume acts on it.
#[derive(Clone, Debug)]
enum Taken {
    /// Decided: its verdict, a conflict's at the base's revision the
    /// merge queue found it at where it says.
    Decided(Verdict, Option<Revision>),
    /// Its landing refused by the forge, held by the merge queue with its
    /// words: the take stays open
    /// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
    Held(String),
    /// Refused at its submit, with the merge queue's words.
    Refused(String),
}

impl Taken {
    /// What the merge queue's record gives of a take: none while it is
    /// open.
    fn of(state: &SubmissionState) -> Option<Taken> {
        Some(match state {
            SubmissionState::Waiting | SubmissionState::UnderTest => return None,
            SubmissionState::Landed { commit } => Taken::Decided(
                Verdict::Landed {
                    commit: commit.clone(),
                    place_removed: false,
                    branch_removed: false,
                },
                None,
            ),
            SubmissionState::Failed { words } => Taken::Decided(
                Verdict::Failed {
                    words: words.clone(),
                },
                None,
            ),
            SubmissionState::Conflict {
                files, base, words, ..
            } => Taken::Decided(conflict(files, base.as_ref(), words), base.clone()),
            SubmissionState::Withdrawn => Taken::Decided(Verdict::Withdrawn, None),
            SubmissionState::Held { words } => Taken::Held(words.clone()),
        })
    }
}

impl From<SubmissionOutcome> for Taken {
    /// The outcome the merge queue's answer to a take gave.
    fn from(outcome: SubmissionOutcome) -> Taken {
        match outcome {
            SubmissionOutcome::Landed { commit } => Taken::Decided(
                Verdict::Landed {
                    commit,
                    place_removed: false,
                    branch_removed: false,
                },
                None,
            ),
            SubmissionOutcome::Failed { words } => Taken::Decided(Verdict::Failed { words }, None),
            SubmissionOutcome::Conflict {
                files, base, words, ..
            } => Taken::Decided(conflict(&files, Some(&base), &words), Some(base)),
            SubmissionOutcome::Held { words } => Taken::Held(words),
        }
    }
}

/// A take in conflict as its verdict holds it: the merge queue's words,
/// then the files contested and the base's revision it was found at where
/// it says, which the fix merges into the branch.
fn conflict(files: &[String], base: Option<&Revision>, words: &str) -> Verdict {
    let at = base
        .map(|base| format!("\nThe base's revision the merge queue took: {base}."))
        .unwrap_or_default();
    Verdict::Conflict {
        files: files.to_vec(),
        words: format!("{words}\n\nThe files contested: {}.{at}", files.join(", ")),
    }
}

/// Holds what the take came to in the base place's held state, in the
/// write that acts on it: a landing the forge refused keeps the take open
/// with its words; a verdict is held, and a conflict or a failure decides
/// the fix the base place's kind names as a submission's decides it, once
/// for the take and counting toward the kind's bound, or, where its kind
/// names none, has the base place wait on its caller with words naming
/// the take and the merge queue's words. The fix to launch after, by its
/// number, with what found it.
fn hold_outcome(
    held: &mut HeldState,
    outcome: Taken,
    limit: u32,
    now: Seconds,
    place_of: &dyn Fn(&str) -> PlaceId,
) -> Option<(u32, Found)> {
    let (verdict, onto) = match outcome {
        Taken::Held(words) => {
            held.take.held = Some(words);
            return None;
        }
        Taken::Refused(reason) => (Verdict::Refused { reason }, None),
        Taken::Decided(verdict, onto) => (verdict, onto),
    };
    held.take.held = None;
    held.take.verdict = Some(verdict.clone());
    if held.phase != Phase::Live {
        return None;
    }
    let take = &held.take;
    let onto = onto.or_else(|| take.revision.clone());
    let submission = take.id.clone().unwrap_or_default();
    let found = Found::take(
        &held.place,
        take.takes,
        &submission,
        &verdict,
        onto.as_ref(),
    )?;
    if held.place.fixes_as.is_none() {
        held.submission.waiting = Some(found.said);
        return None;
    }
    let number = decide(held, &found, limit, now, place_of)?;
    Some((number, found))
}
