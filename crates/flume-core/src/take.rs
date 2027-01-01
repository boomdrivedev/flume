//! A base place's take of its base
//! (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask):
//! at its caller's ask, and never at a settle's, the base named by its
//! branch at the revision where the merge queue says it lives is
//! submitted to the base place's own branch through the merge queue
//! seam's take, from the repository, with no wait on the verdict and no
//! agent started. The merge queue forms the merge, runs the branch's
//! checks and lands it or says why not; flume forms no merge
//! (flume-never-commits-merges-rebases-or-lands). The take is a fact of
//! the place's own events: claimed before the merge queue is called
//! and counted in the commit that records its answer, as a submit is.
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

use crate::base::base_place;
use crate::fixes::FixPlaces;
use crate::machine::asks::merges::{
    CutOffTakeRefused, GoneTakeRefused, TakeAnswered, TakeClaim, TakeClaimed, TakeRead, WaitedFix,
};
use crate::{Answer, Engine};
use flume_seams::*;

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
            return Answer::refused(self.no_place(place));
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
        let record = &held.place;
        let (repository, branch, base) = (&record.repository, &record.branch, &record.base);
        let mut was = held.take.id.clone();
        let (before, priority) = loop {
            // The newest take of the base into the branch now is never this
            // take, whose entry is the one the take makes. The claim holds
            // it, so a settle after an end of flume host in the ask tells
            // the take's entry from it.
            let before = match queue.read_taken(repository, branch, base).read {
                SubmissionRead::Found { submission } => Some(submission.id),
                SubmissionRead::None | SubmissionRead::CouldNotRead { .. } => None,
            };
            let claimed = self.ask_or_why(
                place,
                TakeClaimed {
                    was: was.clone(),
                    before: before.clone(),
                },
            );
            let unwritten = format!("the base place {place}'s take could not be written");
            match claimed {
                Ok(Some(TakeClaim::Claimed(priority))) => break (before, priority),
                Ok(Some(TakeClaim::Moved)) => {
                    was = self
                        .store
                        .read(place)
                        .and_then(|read| read.state.take.id.clone());
                }
                Ok(Some(TakeClaim::Open)) => return self.acted(Act::Take, place),
                Ok(Some(TakeClaim::Refused(why))) => return Answer::refused(why),
                Ok(None) => return Answer::refused(unwritten),
                Err(why) => return Answer::refused(format!("{unwritten}: {why}")),
            }
        };
        let revision = self.revision_of(repository, base, queue.as_ref(), HeadFor::Take);
        let asked = self.host.now();
        let answer = match &revision {
            Ok(revision) => queue.take(&record.place_ref(), revision, priority),
            Err(reason) => Submitted::Refused {
                reason: format!("the revision of {base} could not be read: {reason}"),
            },
        };
        let (id, request, outcome) = match answer {
            // A take is asked for by no number, so none is another's.
            Submitted::Submitted { submission } | Submitted::Another { submission } => {
                (Some(submission.id), submission.request, None)
            }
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
            // A take is asked again by its caller alone.
            Submitted::Refused { reason } | Submitted::Unanswered { reason } => {
                (None, None, Some(Taken::Refused(reason)))
            }
        };
        let limit = self.defaults.send_backs;
        let places = self.fix_place_of(&held);
        let busy = !self.on_branch(record).is_empty();
        let when = outcome.as_ref().map_or(FixWhen::Now, |outcome| {
            let revision = revision.as_ref().ok();
            self.fix_when(record, queue.as_ref(), outcome, revision, false, busy)
        });
        let head = outcome
            .as_ref()
            .and_then(|outcome| self.head_of_ended(record, queue.as_ref(), outcome));
        let fix = self.ask_or_why(
            place,
            TakeAnswered {
                head,
                revision: revision.ok(),
                asked,
                id,
                request,
                before,
                outcome,
                when,
                limit,
                places,
            },
        );
        match fix {
            Ok(Some(Some((number, found)))) => self.launch_fix(place, number, Some(&found)),
            Ok(_) => {}
            Err(why) => {
                return Answer::refused(format!(
                    "the merge queue answered the take of the base place {place}, which was not recorded: {why}"
                ))
            }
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
    /// it took held.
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
        // The command that asks the take alone records its answer. What began
        // this settle can be another take, so it is read again after.
        if being_asked(&held.take) {
            self.settles_again(id);
            return;
        }
        let limit = self.defaults.send_backs;
        let places = self.fix_place_of(&held);
        let busy = !self.on_branch(place).is_empty();
        if held.take.fix_waits && !busy {
            self.waited_fix(&held, queue.as_ref(), limit, &places);
        }
        let newest = match queue
            .read_taken(&place.repository, &place.branch, &place.base)
            .read
        {
            SubmissionRead::Found { submission } => Some(submission),
            SubmissionRead::None => None,
            SubmissionRead::CouldNotRead { .. } => return self.queue_unread(id),
        };
        let own = held.take.id.as_ref().filter(|_| held.take.open());
        let passed = own.filter(|own| newest.as_ref().is_none_or(|newest| newest.id != **own));
        // Its change may have been heard with this one's, so none comes.
        if passed.is_some() {
            self.settles_again(id);
        }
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
                        self.refuse_gone_take(id, own, limit, places);
                        return;
                    }
                    SubmissionRead::CouldNotRead { .. } => return self.queue_unread(id),
                }
            }
        };
        let made = submission
            .as_ref()
            .is_some_and(|submission| read_of(&held.take, submission) == Read::Ours);
        if held.take.cut_off && !made {
            self.refuse_cut_off_take(id, limit, places);
            return self.settles_again(id);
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
        let head = taken
            .as_ref()
            .and_then(|taken| self.head_of_ended(place, queue.as_ref(), taken));
        let fix = self.ask(
            id,
            TakeRead {
                head,
                submission: submission.clone(),
                taken,
                when,
                limit,
                places,
            },
        );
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

    /// The head of the branch of `place` as a take that came to `outcome`
    /// ended, as the host's copy holds it; none where the take is open yet or
    /// the head could not be read.
    fn head_of_ended(
        &self,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
        outcome: &Taken,
    ) -> Option<Revision> {
        match outcome {
            Taken::Held(_) | Taken::Refused(_) => None,
            Taken::Decided(..) | Taken::Contested(..) => self.base_place_held(place, queue).ok(),
        }
    }

    /// A take that flume host's end cut off, of which the merge queue holds
    /// no entry, held refused and counted, as a take the merge queue
    /// refuses is, launching nothing: its caller may ask it again, and
    /// flume asks it again itself never, since the base may have moved
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    fn refuse_cut_off_take(&self, id: &PlaceId, limit: u32, places: FixPlaces) {
        self.ask(id, CutOffTakeRefused { limit, places });
    }

    /// An open take whose entry `own` the merge queue no longer holds, held
    /// refused, saying so, launching nothing: an entry gone is no outcome.
    /// Its caller may ask it again, and a newer entry is a new take at the
    /// next settle
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    fn refuse_gone_take(&self, id: &PlaceId, own: &str, limit: u32, places: FixPlaces) {
        self.ask(
            id,
            GoneTakeRefused {
                own: own.to_string(),
                limit,
                places,
            },
        );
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
            Taken::Decided(Verdict::Failed { .. } | Verdict::Conflict { .. }, _) if busy => {
                FixWhen::Waits
            }
            Taken::Decided(Verdict::Conflict { .. }, onto) if place.fixes_as.is_some() => {
                let Some(onto) = onto.as_ref().or(revision) else {
                    return FixWhen::Now;
                };
                match self.branch_holds(place, queue, std::slice::from_ref(onto)) {
                    Some(true) => FixWhen::Over,
                    Some(false) => FixWhen::Now,
                    None => FixWhen::Waits,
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
    fn waited_fix(&self, was: &HeldState, queue: &dyn MergeQueue, limit: u32, places: &FixPlaces) {
        let (id, place, waits) = (&was.place.id, &was.place, &was.take);
        let over = match (&waits.verdict, &waits.revision, &waits.head) {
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
        let fix = self.ask(
            id,
            WaitedFix {
                was: waits.clone(),
                over,
                limit,
                places: places.clone(),
            },
        );
        if let Some(Some((number, found))) = fix {
            self.launch_fix(id, number, Some(&found));
        }
    }
}

/// When the fix of a take that conflicted or failed launches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FixWhen {
    /// In the write that holds the take's outcome.
    Now,
    /// At the first settle that finds no place on the branch and can read
    /// it.
    Waits,
    /// Never: the branch is past what the take met.
    Over,
}

/// Whether a command of flume host asks `take` now, which alone records
/// its answer; one that flume host's end cut off is asked by none.
pub(crate) fn being_asked(take: &TakeHeld) -> bool {
    take.asking && !take.cut_off
}

/// What the newest take read-taken gave is to a base place's take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Read {
    /// The open take's own entry.
    Ours,
    /// A take the place does not hold, made after the one it holds.
    New,
    /// Nothing to act on: the take it holds, or one never acted on, or
    /// another entry while its caller's take is open.
    Nothing,
}

/// What the newest take read-taken gave, `submission`, is to `take`.
pub(crate) fn read_of(take: &TakeHeld, submission: &Submission) -> Read {
    if take.open() {
        return match ours(take, submission) {
            true => Read::Ours,
            false => Read::Nothing,
        };
    }
    let held =
        take.id.as_ref() == Some(&submission.id) || take.before.as_ref() == Some(&submission.id);
    match held {
        true => Read::Nothing,
        false => Read::New,
    }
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
pub(crate) enum Taken {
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
