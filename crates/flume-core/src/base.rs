//! Base places. A base place is a place whose kind lands and has no
//! stages, told by that shape alone and never by a kind's name, a
//! branch's prefix or a depth
//! (a-base-place-is-a-branch-the-merge-queue-lands-on-and-nothing-more).
//! It has no worktree. It is its branch and its held state, and the merge
//! queue opens its branch at its launch and closes it at its tidy, at
//! flume's asking (a-base-places-branch-is-the-merge-queues-to-make-and-close).
//! Other places name its branch as their base, are cut there and land
//! there, at any depth. It is submitted by name on its caller's ask, a
//! retry or a request to merge, once none of them is live
//! (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live),
//! and its outcome is read from the merge queue's record of its branch.

use crate::fixes::Found;
use crate::joined::SharedState;
use crate::machine::asks::merges::{BaseOpened, ForecastRead};
use crate::start::Starts;
use crate::Engine;
use flume_seams::*;

/// Whether a place of `kind` is a base place: its kind lands and has no
/// stages and no statechart, a statechart kind's stages being its
/// statechart's (a-base-place-is-a-branch-the-merge-queue-lands-on-and-nothing-more).
pub(crate) fn base_place(kind: &Kind) -> bool {
    kind.lands && kind.stages.is_empty() && !kind.is_statechart()
}

/// Whether a place's submission is made and not yet decided: submitted,
/// or a request opened for it, and no outcome read.
pub(crate) fn submission_open(held: &HeldState) -> bool {
    held.submission.submits > 0 && held.submission.verdict.is_none()
}

/// Whether the merge queue has a place's submission, one whose landing the
/// forge refused among them, which it holds while the place waits on its
/// caller
/// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
pub(crate) fn queue_has(held: &HeldState) -> bool {
    held.submission.in_merge_queue() || held.submission.landing_refused
}

/// Whether a place waits on its caller because the merge queue holds
/// nothing of its submission, as a settle read: live and submitted, with
/// no verdict, its wait no held landing's, nothing due, no start live and no
/// amendment owed an agent
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
pub(crate) fn waits_unheld(held: &HeldState) -> bool {
    let ours = &held.submission;
    held.phase == Phase::Live
        && submission_open(held)
        && ours.waiting.is_some()
        && !ours.landing_refused
        && !ours.submitting
        && !ours.due
        && held.live_start().is_none()
        && crate::amendments::owed(held).is_none()
}

/// Whether a place waits on its caller after the merge queue refused its
/// submission: live, its verdict the refusal and its wait standing,
/// nothing due, no start live and no amendment owed an agent. A caller's retry of a stage ends the
/// wait and keeps the verdict, so a place whose stages run again is not
/// read so
/// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
pub(crate) fn waits_after_refusal(held: &HeldState) -> bool {
    let ours = &held.submission;
    held.phase == Phase::Live
        && matches!(ours.verdict, Some(Verdict::Refused { .. }))
        && ours.waiting.is_some()
        && !ours.due
        && held.live_start().is_none()
        && crate::amendments::owed(held).is_none()
}

/// Whether a place's submission is in flight: open, or refused while the
/// base's records may still decide it, the place waiting on its caller
/// (a-settle-reads-only-the-places-where-something-is-pending).
pub(crate) fn submission_in_flight(held: &HeldState) -> bool {
    submission_open(held) || waits_after_refusal(held)
}

/// The places of `every` of `place`'s repository whose base is its branch
/// that are being made or live.
pub(crate) fn on_branch_in<'a>(
    every: impl IntoIterator<Item = &'a SharedState>,
    place: &PlaceRecord,
) -> Vec<PlaceId> {
    every
        .into_iter()
        .filter(|other| {
            matches!(other.phase, Phase::Making { .. } | Phase::Live)
                && other.place.repository == place.repository
                && other.place.base == place.branch
                && other.place.id != place.id
        })
        .map(|other| other.place.id.clone())
        .collect()
}

impl Engine {
    /// The places of `place`'s repository whose base is its branch that
    /// are being made or live, read from the store at each ask, and those
    /// that do not read, whose work their drive says is not over.
    pub(crate) fn on_branch(&self, place: &PlaceRecord) -> Vec<PlaceId> {
        let mut on = on_branch_in(&self.every_held(), place);
        on.extend(self.store.unread_on(&place.repository, &place.branch));
        on
    }

    /// How many places of `every`, one reading of the places, are being
    /// made or live on a base place's branch; none for any other place. A
    /// reader of many places gives each the reading it holds, so no base
    /// place reads the places again.
    pub(crate) fn on_branch_count_in(every: &[SharedState], held: &HeldState) -> Option<usize> {
        base_place(&held.place.kind).then(|| on_branch_in(every, &held.place).len())
    }

    /// How many places are being made or live on a base place's branch;
    /// none for any other place, whose wait reads no other place.
    pub(crate) fn on_branch_count(&self, held: &HeldState) -> Option<usize> {
        base_place(&held.place.kind).then(|| self.on_branch(&held.place).len())
    }

    /// Refuses a launch on `base` where it is the branch of a place of
    /// `repository` that stands: one that is no base place, whose
    /// worktree checks its branch out, so a landing there would move
    /// under its agent; or a base place being made, whose submission is
    /// open, or whose work is over, since a place landing there would
    /// land after what was submitted and the branch's close would keep
    /// it. A base no place holds is launched on as before
    /// (no-place-checks-out-its-base-and-no-two-live-places-share-a-branch).
    pub(crate) fn on_a_places_branch(&self, repository: &str, base: &str) -> Result<(), String> {
        for read in self.store.read_every() {
            let other = read.state;
            if matches!(other.phase, Phase::Tidied { .. })
                || other.place.repository != repository
                || other.place.branch != base
            {
                continue;
            }
            let id = &other.place.id;
            if !base_place(&other.place.kind) {
                return Err(format!(
                    "the base {base} is the branch of the place {id}, which is no base place: its worktree checks the branch out, and a landing there would move under its agent (10, 204)"
                ));
            }
            let why = match other.phase {
                Phase::Live if queue_has(&other) => {
                    "whose submission is open, so a place landing there would land after what was submitted"
                }
                Phase::Live => continue,
                Phase::Making { .. } => "which is being made",
                _ => "whose work is over",
            };
            return Err(format!(
                "the base {base} is the branch of the base place {id}, {why} (204)"
            ));
        }
        Ok(())
    }

    /// A base place's launch past its held state's writing: its branch
    /// opened by the merge queue at its base, the revision it was made
    /// at kept as its base's, and the place live with no stage, no
    /// worktree, no readiness and no start; or, where the merge queue
    /// refuses, the launch refused with its words and the held state
    /// removed, nothing else made
    /// (a-launch-makes-one-place-whole-or-leaves-nothing). A branch that the
    /// launch takes up stands with what landed on it, so nothing is asked of
    /// the merge queue for it
    /// (a-launch-granted-again-starts-from-its-base).
    pub(crate) fn open_base_place(
        &self,
        held: &HeldState,
        queue: &dyn MergeQueue,
    ) -> Result<HeldState, String> {
        let place = &held.place;
        let id = &place.id;
        let opened = match &place.take_up {
            Some(_) => BranchOpened::Made {
                revision: place.base_revision.clone(),
            },
            None => queue.open(&place.repository, &place.branch, &place.base),
        };
        let revision = match opened {
            BranchOpened::Made { revision } => revision,
            BranchOpened::Refused { reason } => {
                return Err(self.refuse_launch(
                    held,
                    format!(
                        "the merge queue would not open the branch {} from {}: {reason}",
                        place.branch, place.base
                    ),
                ));
            }
        };
        self.stands_made(id)?;
        self.making_written(id, BaseOpened { revision })?;
        self.store
            .read(id)
            .map(|read| read.state.into_owned())
            .ok_or_else(|| format!("the place {id} was removed while it was launched"))
    }

    /// The settle's forecast of a base place whose kind names a fix, once
    /// at each settle of it: asked of the merge queue while it is live, no
    /// fix of its is written live, no place on its branch is being made or
    /// live, its submission is not open, no take of it is open, whoever
    /// made it, and it waits on no entry its conflict named; and held with
    /// when it was read
    /// only where its outcome, its head or its base's revision changed. A
    /// forecast in conflict with the base itself launches its fix, decided
    /// in the write that holds it; one in conflict with entries queued
    /// ahead holds the wait on them in that write, launching nothing, and
    /// the wait is read at once after. A forecast that could not be read fails
    /// nothing and is not held, and the next settle asks again, which comes
    /// later after each refusal in the same words
    /// ([`Engine::forecast_refused`]); a settle of another place
    /// never asks it; and a fix written live whose place does not stand is
    /// launched in its stead
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    pub(crate) fn forecast_base(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let place = &held.place;
        if held.phase != Phase::Live || !base_place(&place.kind) || place.fixes_as.is_none() {
            return;
        }
        // While its take is open the merge queue is moving its branch, so
        // nothing is forecast of it; nor while it waits on the entries its
        // conflict named, which the merge queue decides.
        if self.live_fix(id, &held)
            || !self.on_branch(place).is_empty()
            || queue_has(&held)
            || held.take.open()
            || held.contested.is_some()
        {
            self.forecast_reads(id);
            return;
        }
        let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
            return;
        };
        let forecast = queue.forecast(&place.repository, &place.branch, &place.base);
        match &forecast {
            Forecast::CouldNotRead { reason } => self.forecast_refused(id, reason),
            _ => self.forecast_reads(id),
        }
        let now = self.host.now();
        let (found, contested) = match &forecast {
            Forecast::Conflict {
                head,
                onto,
                files,
                words,
                entries,
                ..
            } if entries.is_empty() => {
                (Some(Found::forecast(place, head, onto, files, words)), None)
            }
            Forecast::Conflict {
                head,
                onto,
                files,
                words,
                entries,
                ..
            } => (
                None,
                Some(ContestedHeld {
                    cause: FixCause::Forecast {
                        head: head.clone(),
                        onto: onto.clone(),
                    },
                    queue: place.base.clone(),
                    with: entries.clone(),
                    onto: Some(onto.clone()),
                    files: files.clone(),
                    words: words.clone(),
                    since: now,
                }),
            ),
            _ => (None, None),
        };
        let limit = self.defaults.send_backs;
        let places = self.fix_place_of(&held);
        let number = self.ask(
            id,
            ForecastRead {
                forecast,
                read_at: now,
                found: found.clone(),
                contested: contested.clone(),
                limit,
                places,
            },
        );
        if let (Some(Some(number)), Some(found)) = (number, &found) {
            self.launch_fix(id, number, Some(found));
        }
        if contested.is_some() {
            self.contested(id);
            // Entries that left the queue already end that wait here, and the
            // branch is then to be forecast without them.
            self.settles_again(id);
        }
    }

    /// The head of a base place's branch where the merge queue says it
    /// lives, where work lands on it, read through the host's fetcher for
    /// a submit; as git gives the branch where the merge queue lands no
    /// such branch: a submit's read. Nothing is read at its location.
    pub(crate) fn base_place_head(
        &self,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
    ) -> Result<Revision, String> {
        self.revision_of(&place.repository, &place.branch, queue, HeadFor::Submit)
    }

    /// The head of a base place's branch where the merge queue says it
    /// lives, as the host's copy holds it, with no call to a remote; as git
    /// gives the branch where the merge queue lands no such branch: what
    /// status reads (a-host-fetches-only-for-an-act-even-under-load).
    pub(crate) fn base_place_held(
        &self,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
    ) -> Result<Revision, String> {
        match queue.base_held(&place.repository, &place.branch) {
            BaseRevision::At { revision } => Ok(revision),
            BaseRevision::Refused { reason } => Err(reason),
            BaseRevision::Unlanded => self
                .history
                .head(&place.repository, &place.branch)
                .ok_or_else(|| format!("{} has no branch {}", place.repository, place.branch)),
        }
    }

    /// Whether the base place `place`'s branch holds every one of
    /// `revisions`, each a revision of its base, asked before a fix that
    /// would take them is launched: read first from the host's copy, and
    /// where that lacks one, at the head where the merge queue says the
    /// branch lives, read once for all of them through the host's fetcher
    /// for the launch, since the copy may lag a landing; none where the
    /// head could not be read. A branch that holds
    /// a revision has its commit in the copy, so one the copy does not
    /// know is one the branch lacks
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time,
    /// a-host-fetches-only-for-an-act-even-under-load).
    pub(crate) fn branch_holds(
        &self,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
        revisions: &[Revision],
    ) -> Option<bool> {
        let shared = |a: &Revision, b: &Revision| self.history.merge_base(&place.repository, a, b);
        let holds = |head: &Revision| {
            revisions
                .iter()
                .all(|revision| shared(revision, head).as_ref() == Some(revision))
        };
        if self
            .base_place_held(place, queue)
            .is_ok_and(|head| holds(&head))
        {
            return Some(true);
        }
        let head = self.base_place_launched_on(place, queue).ok()?;
        // A head whose commit the copy lacks says nothing of what it holds.
        shared(&head, &head)?;
        Some(holds(&head))
    }

    /// The head of a base place's branch where the merge queue says it
    /// lives, read through the host's fetcher for the launch of its fix.
    pub(crate) fn base_place_launched_on(
        &self,
        place: &PlaceRecord,
        queue: &dyn MergeQueue,
    ) -> Result<Revision, String> {
        self.revision_of(&place.repository, &place.branch, queue, HeadFor::Launch)
    }

    /// The revision `branch` of `repository` stands at where the merge
    /// queue says it lives, where work lands on it, read through the
    /// host's fetcher for `act`, a submit, a take or a fix's launch; as git
    /// gives the branch where the merge queue lands no such branch: a base
    /// place's head, or the base a take takes in, each an act's read. An engine
    /// built with no fetcher refuses it
    /// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin,
    /// flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub(crate) fn revision_of(
        &self,
        repository: &str,
        branch: &str,
        queue: &dyn MergeQueue,
        act: HeadFor,
    ) -> Result<Revision, String> {
        let fetcher = self.fetcher()?;
        match self.where_lives(repository, branch, Some(queue), act, fetcher) {
            Some(read) => read
                .map(|(revision, _)| revision)
                .map_err(|unread| unread.words),
            None => self
                .history
                .head(repository, branch)
                .ok_or_else(|| format!("{repository} has no branch {branch}")),
        }
    }
}
