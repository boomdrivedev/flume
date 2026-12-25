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
//! settle of a live base place reads the newest take of its base into
//! its branch from the merge queue seam's read-taken, never an inbox,
//! whoever made it: its caller's, an entry read before the take was asked
//! never read as it, or one the merge queue made after a landing on its
//! base, a new take, counted. A settle writes nothing of a take while
//! the command that asks it runs. An open take is followed by its own
//! entry, read by its id where a newer one stands, and is refused where
//! the merge queue no longer holds it. It acts on each outcome once
//! (flume-confirms-an-outcome-only-once-it-acted-on-it): a
//! landing is held with its commit and moves nothing else of the place; a
//! conflict or a failure launches the fix its kind names, by
//! compare-and-set in the write that holds it, counting toward the kind's
//! bound, or, where its kind names none, has the base place wait on its
//! caller with the merge queue's words, and launches nothing where the
//! branch already holds the base's revision the conflict was found at; a
//! refusal or a withdrawal is held, and launches nothing; a landing the forge refused keeps the take
//! open with its words. A take that does not land is an end of the place,
//! delivered once to its recipients. So is a hold of the merge queue's on
//! the base place's branch that keeps its open take waiting, told once for
//! the hold; the take stays open, and no fix is launched for it
//! (a-key-the-tree-does-not-bear-out-holds-the-branch).

use crate::base::{base_place, queue_has};
use crate::fixes::{decide, Found};
use crate::{Answer, Engine, Step};
use flume_seams::*;

/// The words of a take that flume host's end cut off, of which the merge
/// queue holds no entry.
const CUT_OFF: &str =
    "flume host ended before the merge queue answered the take, and the merge queue holds no entry of it: ask the take again";

/// The words of an open take whose entry the merge queue no longer holds.
const GONE: &str =
    "the merge queue no longer holds the take's entry, so its outcome is not known: ask the take again";

/// What the claim of a take found.
enum Claim {
    /// The take is claimed, its merge queue to be called with the place's
    /// priority as the claim read it.
    Claimed(i64),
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
            Some(Err(not_made)) => Answer::refused(not_made.to_string()),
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
            take.cut_off = false;
            if let Some(previous) = take.id.take() {
                take.before = Some(previous);
            }
            take.request = None;
            take.verdict = None;
            take.held = None;
            take.fix_waits = false;
            take.failed_at = None;
            Step::Write(Claim::Claimed(held.priority))
        });
        let priority = match claimed {
            Some(Claim::Claimed(priority)) => priority,
            Some(Claim::Open) => return self.acted(Act::Take, place),
            Some(Claim::Refused(why)) => return Answer::refused(why),
            None => {
                return Answer::refused(format!(
                    "the base place {place}'s take could not be written"
                ))
            }
        };
        let record = &held.place;
        let (repository, branch, base) = (&record.repository, &record.branch, &record.base);
        // The newest take of the base into the branch now is never this
        // take, whose entry is the one the take makes. It is written before
        // the take is asked, so a settle after an end of flume host in the
        // ask tells the take's entry from it.
        let before = match queue.read_taken(repository, branch, base).read {
            SubmissionRead::Found { submission } => Some(submission.id),
            SubmissionRead::None | SubmissionRead::CouldNotRead { .. } => None,
        };
        if before.is_some() {
            self.update(place, |held| {
                if !held.take.asking {
                    return Step::Keep(());
                }
                held.take.before = before.clone();
                Step::Write(())
            });
        }
        let revision = self.revision_of(repository, base, queue.as_ref(), HeadFor::Take);
        let asked = self.host.now();
        let answer = match &revision {
            Ok(revision) => queue.take(&record.place_ref(), revision, priority),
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
                Taken::given(outcome),
            ),
            Submitted::Refused { reason } => (None, None, Some(Taken::Refused(reason))),
        };
        let limit = self.defaults.send_backs;
        let place_of = self.fix_place_of(&held);
        let busy = !self.on_branch(record).is_empty();
        let when = outcome.as_ref().map_or(FixWhen::Now, |outcome| {
            let revision = revision.as_ref().ok();
            self.fix_when(record, queue.as_ref(), outcome, revision, false, busy)
        });
        let fix = self.update(place, |held| {
            let take = &mut held.take;
            if !take.asking {
                return Step::Keep(None);
            }
            take.asking = false;
            take.cut_off = false;
            take.takes += 1;
            take.revision = revision.clone().ok();
            take.asked = Some(asked);
            take.id = id.clone();
            take.request = request.clone();
            if before.is_some() {
                take.before = before.clone();
            }
            let fix = match outcome.clone() {
                Some(outcome) => hold_outcome(held, outcome, limit, asked, &place_of, &when),
                None => None,
            };
            Step::Write(fix)
        });
        if let Some(Some((number, found))) = fix {
            self.launch_fix(place, number, Some(&found));
        }
        self.contested(place);
        self.acted(Act::Take, place)
    }

    /// The settle's read of every take of a live base place's base into
    /// its branch, before its forecast, whoever made it
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask):
    /// read-taken of its branch at each settle. Nothing is read or written
    /// while a command of flume host asks a take, whose answer that command
    /// alone records. An open take of its caller's is the entry the merge queue's id it holds names, or,
    /// where it holds none, no entry read before the take was asked. Where
    /// the newest entry is another than the one it holds, the one it holds
    /// is read by its id and acted on, the newer one a new take from the
    /// next settle on; where the merge queue no longer holds it, which the
    /// seam's read-take says only of records newer than the entry, the take
    /// is held refused, saying so. A newer entry, one the merge queue made after a landing on the base
    /// among them, is a new take: counted, its id and the base's revision
    /// it took held. A held state written before follows the newest take
    /// from its first read, acting on it only where it is still open.
    /// Each outcome is acted on once, in one write by compare-and-set:
    /// landed, failed, in conflict or withdrawn held as its verdict, a
    /// conflict or a failure launching its fix after; a landing the forge
    /// refused keeping the take open with its words. A read that could not
    /// be read acts on nothing, and the next settle reads again. A take
    /// that flume host's end cut off is followed so by its own entry; where
    /// the merge queue holds none, it is held refused, saying so, and its
    /// caller can ask it again.
    pub(crate) fn collect_take(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let place = &held.place;
        if held.phase != Phase::Live || !base_place(&place.kind) {
            return;
        }
        let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
            return;
        };
        // The command that asks the take alone records its answer.
        if being_asked(&held.take) {
            return;
        }
        let now = self.host.now();
        let limit = self.defaults.send_backs;
        let place_of = self.fix_place_of(&held);
        let busy = !self.on_branch(place).is_empty();
        if held.take.fix_waits && !busy {
            self.waited_fix(&held, queue.as_ref(), limit, now, &place_of);
        }
        let newest = match queue
            .read_taken(&place.repository, &place.branch, &place.base)
            .read
        {
            SubmissionRead::Found { submission } => Some(submission),
            SubmissionRead::None => None,
            SubmissionRead::CouldNotRead { .. } => return,
        };
        let own = held.take.id.as_ref().filter(|_| held.take.open());
        let passed = own.filter(|own| newest.as_ref().is_none_or(|newest| newest.id != **own));
        let landed_since = passed.is_some()
            && newest
                .as_ref()
                .is_some_and(|newest| matches!(newest.state, SubmissionState::Landed { .. }));
        let submission = match passed {
            None => newest,
            Some(own) => {
                match queue.read_take(&place.repository, &place.branch, &place.base, own) {
                    SubmissionRead::Found { submission } => Some(submission),
                    SubmissionRead::None => {
                        self.refuse_gone_take(id, own, limit, now, &place_of);
                        return;
                    }
                    SubmissionRead::CouldNotRead { .. } => return,
                }
            }
        };
        let made = submission
            .as_ref()
            .is_some_and(|submission| read_of(&held.take, submission) == Read::Ours);
        if held.take.cut_off && !made {
            self.refuse_cut_off_take(id, limit, now, &place_of);
            return;
        }
        let Some(submission) = submission else {
            return;
        };
        let read = read_of(&held.take, &submission);
        if read == Read::Nothing {
            return;
        }
        let taken = Taken::of(&submission.state);
        let when = match (&taken, read) {
            (Some(taken), Read::Ours | Read::New) => {
                let revision = held.take.revision.as_ref().filter(|_| read == Read::Ours);
                self.fix_when(place, queue.as_ref(), taken, revision, landed_since, busy)
            }
            _ => FixWhen::Now,
        };
        let fix = self.update(id, |held| {
            if held.phase != Phase::Live || being_asked(&held.take) {
                return Step::Keep(None);
            }
            let read = read_of(&held.take, &submission);
            let take = &mut held.take;
            match read {
                Read::Nothing => return Step::Keep(None),
                Read::Followed => {
                    take.follows = true;
                    return Step::Write(None);
                }
                // A take decided before the place followed its branch's
                // takes is never acted on.
                Read::Before if taken.is_some() => {
                    take.follows = true;
                    take.before = Some(submission.id.clone());
                    return Step::Write(None);
                }
                Read::Before | Read::New => {
                    take.takes += 1;
                    take.asked = Some(now);
                    take.request = submission.request.clone();
                    take.revision = taken_at(&submission.state);
                    take.verdict = None;
                    take.held = None;
                    take.fix_waits = false;
                    take.failed_at = None;
                }
                // A take whose asking command ended before it recorded the
                // merge queue's answer is counted once its entry is read.
                Read::Ours if take.asking => {
                    take.asking = false;
                    take.cut_off = false;
                    take.takes += 1;
                    take.asked = take.asked.or(Some(now));
                }
                Read::Ours => {}
            }
            take.follows = true;
            take.id = Some(submission.id.clone());
            let Some(taken) = taken.clone() else {
                return Step::Write(None);
            };
            Step::Write(hold_outcome(held, taken, limit, now, &place_of, &when))
        });
        if let Some(Some((number, found))) = fix {
            self.launch_fix(id, number, Some(&found));
        }
        // The hold on the branch that keeps the place's open take waiting,
        // told once and moving nothing of the take.
        if let Some(hold) = &submission.branch_hold {
            let open = self.store.read(id).is_some_and(|read| {
                let take = &read.state.take;
                take.open() && take.id.as_ref() == Some(&submission.id)
            });
            if open {
                self.branch_held(id, &place.branch, hold);
            }
        }
        self.contested(id);
    }

    /// A take that flume host's end cut off, of which the merge queue holds
    /// no entry, held refused and counted, as a take the merge queue
    /// refuses is, launching nothing: its caller may ask it again, and
    /// flume asks it again itself never, since the base may have moved
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    fn refuse_cut_off_take(
        &self,
        id: &PlaceId,
        limit: u32,
        now: Seconds,
        place_of: &dyn Fn(&str) -> PlaceId,
    ) {
        self.update(id, |held| {
            let take = &mut held.take;
            if held.phase != Phase::Live || !(take.cut_off && take.asking) {
                return Step::Keep(());
            }
            take.asking = false;
            take.cut_off = false;
            take.takes += 1;
            take.asked = take.asked.or(Some(now));
            let refused = Taken::Refused(CUT_OFF.into());
            hold_outcome(held, refused, limit, now, place_of, &FixWhen::Now);
            Step::Write(())
        });
    }

    /// An open take whose entry `own` the merge queue no longer holds, held
    /// refused, saying so, launching nothing: an entry gone is no outcome.
    /// Its caller may ask it again, and a newer entry is a new take at the
    /// next settle
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    fn refuse_gone_take(
        &self,
        id: &PlaceId,
        own: &str,
        limit: u32,
        now: Seconds,
        place_of: &dyn Fn(&str) -> PlaceId,
    ) {
        self.update(id, |held| {
            let take = &mut held.take;
            let ours = take.id.as_deref() == Some(own);
            if held.phase != Phase::Live || being_asked(take) || !(take.open() && ours) {
                return Step::Keep(());
            }
            take.follows = true;
            let refused = Taken::Refused(GONE.into());
            hold_outcome(held, refused, limit, now, place_of, &FixWhen::Now);
            Step::Write(())
        });
    }

    /// When the fix of a take of `place` that came to `outcome` launches,
    /// read before the write that holds it. `revision` is the base's the
    /// take took, where its conflict names none; `landed_since`, whether a
    /// newer take of the base has landed on the branch; `busy`, whether a
    /// place on the branch is being made or live. A conflict is over once
    /// the branch holds the base's revision it was found at; where that
    /// cannot be read, the fix waits and the next settle asks again. A
    /// failure names no revision, so it is over only where the branch has
    /// moved since
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    fn fix_when(
        &self,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
        outcome: &Taken,
        revision: Option<&Revision>,
        landed_since: bool,
        busy: bool,
    ) -> FixWhen {
        match outcome {
            Taken::Decided(Verdict::Failed { .. }, _) if landed_since => FixWhen::Over,
            Taken::Decided(Verdict::Failed { .. }, _) if busy => FixWhen::Waits {
                failed_at: self.base_place_held(place, queue).ok(),
            },
            Taken::Decided(Verdict::Conflict { .. }, _) if busy => {
                FixWhen::Waits { failed_at: None }
            }
            Taken::Decided(Verdict::Conflict { .. }, onto) if place.fixes_as.is_some() => {
                let Some(onto) = onto.as_ref().or(revision) else {
                    return FixWhen::Now;
                };
                match self.branch_holds(place, queue, std::slice::from_ref(onto)) {
                    Some(true) => FixWhen::Over,
                    Some(false) => FixWhen::Now,
                    None => FixWhen::Waits { failed_at: None },
                }
            }
            _ => FixWhen::Now,
        }
    }

    /// The fix of a base place's conflicting or failed take that waited
    /// for the places on its branch, decided from the take's held verdict
    /// at the first settle that finds none, by compare-and-set in the
    /// write that clears its wait, and launched after. `was` is the base
    /// place as this settle read it. A conflict's wait ends with nothing
    /// launched where the branch holds the base's revision it was found at;
    /// a failure's, where the branch has moved since, which its verdict
    /// says nothing of, the base place then waiting on its caller. Where
    /// the branch could not be read, the fix goes on waiting
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    fn waited_fix(
        &self,
        was: &HeldState,
        queue: &dyn MergeQueue,
        limit: u32,
        now: Seconds,
        place_of: &dyn Fn(&str) -> PlaceId,
    ) {
        let (id, place, waits) = (&was.place.id, &was.place, &was.take);
        let over = match (&waits.verdict, &waits.revision, &waits.failed_at) {
            (Some(Verdict::Conflict { .. }), Some(onto), _) => {
                self.branch_holds(place, queue, std::slice::from_ref(onto))
            }
            (Some(Verdict::Failed { .. }), _, Some(at)) => self
                .base_place_launched_on(place, queue)
                .ok()
                .map(|head| head != *at),
            _ => Some(false),
        };
        let Some(over) = over else {
            return;
        };
        let fix = self.update(id, |held| {
            if held.phase != Phase::Live || held.take != *waits {
                return Step::Keep(None);
            }
            held.take.fix_waits = false;
            held.take.failed_at = None;
            let submission = held.take.id.clone().unwrap_or_default();
            let cause = match &held.take.verdict {
                Some(Verdict::Failed { .. }) => FixCause::TakeFailed { submission },
                Some(Verdict::Conflict { .. }) => FixCause::TakeConflicted { submission },
                _ => return Step::Write(None),
            };
            let found = Found::again(held, &cause);
            if over {
                if let FixCause::TakeFailed { .. } = cause {
                    held.submission.waiting = Some(format!(
                        "{}. {} has moved since, so no fix was launched: ask the take again",
                        found.said, held.place.branch
                    ));
                }
                return Step::Write(None);
            }
            Step::Write(decide(held, &found, limit, now, place_of).map(|number| (number, found)))
        });
        if let Some(Some((number, found))) = fix {
            self.launch_fix(id, number, Some(&found));
        }
    }
}

/// When the fix of a take that conflicted or failed launches.
#[derive(Clone, Debug, PartialEq, Eq)]
enum FixWhen {
    /// In the write that holds the take's outcome.
    Now,
    /// At the first settle that finds no place on the branch and can read
    /// it, a failed take's holding the branch's head as it began to wait.
    Waits { failed_at: Option<Revision> },
    /// Never: the branch is past what the take met.
    Over,
}

/// Whether a command of flume host asks `take` now, which alone records
/// its answer; one that flume host's end cut off is asked by none.
fn being_asked(take: &TakeHeld) -> bool {
    take.asking && !take.cut_off
}

/// What the newest take read-taken gave is to a base place's take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    /// The open take's own entry.
    Ours,
    /// A take the place does not hold, made after the one it holds.
    New,
    /// A take the place does not hold, read first by a held state written
    /// before it followed its branch's takes.
    Before,
    /// The take it holds, or one it never acts on, read first by a held
    /// state written before: followed from now on.
    Followed,
    /// Nothing to act on: the take it holds, or one never acted on, or
    /// another entry while its caller's take is open.
    Nothing,
}

/// What the newest take read-taken gave, `submission`, is to `take`.
fn read_of(take: &TakeHeld, submission: &Submission) -> Read {
    if take.open() {
        return match ours(take, submission) {
            true => Read::Ours,
            false => Read::Nothing,
        };
    }
    let held =
        take.id.as_ref() == Some(&submission.id) || take.before.as_ref() == Some(&submission.id);
    match (held, take.follows) {
        (true, true) => Read::Nothing,
        (true, false) => Read::Followed,
        (false, true) => Read::New,
        (false, false) => Read::Before,
    }
}

/// The base's revision a take took, as its record gives it: the revision
/// its conflict was found at; none where the record says none.
fn taken_at(state: &SubmissionState) -> Option<Revision> {
    match state {
        SubmissionState::Conflict { base, .. } => base.clone(),
        _ => None,
    }
}

/// Why `held` takes nothing in now, none where it may: its work is over,
/// the merge queue has its submission, or a fix of its is live.
fn refused(held: &HeldState) -> Option<String> {
    let place = &held.place.id;
    if held.phase != Phase::Live {
        return Some(format!(
            "the work of the base place {place} is over, so it takes nothing in (63, 212)"
        ));
    }
    if queue_has(held) {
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
    /// In conflict with the entries the merge queue names, still in its
    /// queue or not: its verdict, the base's revision it was found at
    /// where it says, and those entries, which the base place waits on
    /// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
    Contested(Verdict, Option<Revision>, Vec<Contester>),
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
                files,
                base,
                words,
                with,
            } => {
                let verdict = conflict(files, base.as_ref(), words, with);
                match with.is_empty() {
                    true => Taken::Decided(verdict, base.clone()),
                    false => Taken::Contested(verdict, base.clone(), with.clone()),
                }
            }
            SubmissionState::Withdrawn => Taken::Decided(Verdict::Withdrawn, None),
            SubmissionState::Held { words } => Taken::Held(words.clone()),
        })
    }
}

impl Taken {
    /// The outcome the merge queue's answer to a take gave; none for the
    /// notice of a hold, which decides nothing.
    fn given(outcome: SubmissionOutcome) -> Option<Taken> {
        Some(match outcome {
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
                files,
                base,
                words,
                with,
            } => {
                let verdict = conflict(&files, Some(&base), &words, &with);
                match with.is_empty() {
                    true => Taken::Decided(verdict, Some(base)),
                    false => Taken::Contested(verdict, Some(base), with),
                }
            }
            SubmissionOutcome::Held { words } => Taken::Held(words),
            SubmissionOutcome::BranchHeld { .. } => return None,
        })
    }
}

/// A take in conflict as its verdict holds it: the merge queue's words,
/// then the files contested and the base's revision it was found at where
/// it says, which the fix merges into the branch, and each entry it was
/// contested with where the merge queue names one.
fn conflict(files: &[String], base: Option<&Revision>, words: &str, with: &[Contester]) -> Verdict {
    let at = base
        .map(|base| format!("\nThe base's revision the merge queue took: {base}."))
        .unwrap_or_default();
    Verdict::Conflict {
        files: files.to_vec(),
        words: format!(
            "{words}\n\nThe files contested: {}.{at}{}",
            files.join(", "),
            entries_line(with)
        ),
    }
}

/// The line a conflict's words gain naming each entry it was contested
/// with, none where it names none.
pub(crate) fn entries_line(with: &[Contester]) -> String {
    match with.is_empty() {
        true => String::new(),
        false => format!(
            "\nThe entries it was contested with: {}.",
            crate::launch::and_list(with.iter().map(Contester::named).collect())
        ),
    }
}

/// Holds what the take came to in the base place's held state, in the
/// write that acts on it: a landing the forge refused keeps the take open
/// with its words; a verdict is held, and a conflict or a failure decides
/// the fix the base place's kind names as a submission's decides it, once
/// for the take and counting toward the kind's bound, or, as `when` says,
/// marks the fix to wait for the first settle that may launch it, or
/// launches none where what the take met is over; or, where its kind names
/// none, has the base place wait on its caller with words naming the take
/// and the merge queue's words. The fix to launch after, by its number,
/// with what found it.
fn hold_outcome(
    held: &mut HeldState,
    outcome: Taken,
    limit: u32,
    now: Seconds,
    place_of: &dyn Fn(&str) -> PlaceId,
    when: &FixWhen,
) -> Option<(u32, Found)> {
    let (verdict, onto, with) = match outcome {
        Taken::Held(words) => {
            held.take.held = Some(words);
            return None;
        }
        Taken::Refused(reason) => (Verdict::Refused { reason }, None, vec![]),
        Taken::Decided(verdict, onto) => (verdict, onto, vec![]),
        Taken::Contested(verdict, onto, with) => (verdict, onto, with),
    };
    held.take.held = None;
    held.take.verdict = Some(verdict.clone());
    // The revision a conflict was found at is what a fix that waits takes,
    // and what its wait ends by.
    if let (Verdict::Conflict { .. }, Some(onto)) = (&verdict, &onto) {
        held.take.revision = Some(onto.clone());
    }
    if held.phase != Phase::Live {
        return None;
    }
    let take = &held.take;
    let onto = onto.or_else(|| take.revision.clone());
    let submission = take.id.clone().unwrap_or_default();
    // A conflict that names entries in the branch's own queue waits on
    // them, and launches nothing in this write
    // (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    if let (Verdict::Conflict { files, words }, false) = (&verdict, with.is_empty()) {
        held.contested = Some(ContestedHeld {
            cause: FixCause::TakeConflicted { submission },
            queue: held.place.branch.clone(),
            with,
            onto,
            files: files.clone(),
            words: words.clone(),
            since: now,
        });
        return None;
    }
    if *when == FixWhen::Over {
        return None;
    }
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
    // A take conflicts while a change on the branch works, since the merge
    // queue takes each landing on the base: its fix waits for the places
    // on the branch
    // (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    if let FixWhen::Waits { failed_at } = when {
        held.take.fix_waits = true;
        held.take.failed_at = failed_at.clone();
        return None;
    }
    let number = decide(held, &found, limit, now, place_of)?;
    Some((number, found))
}
