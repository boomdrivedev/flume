//! A landing kind's submission (63, 111 to 113, 124, 125, 133): made at
//! the place's head once its last stage delivered and its agent ended,
//! unless the launch holds it or the work is over, with no wait held on
//! it. Its outcomes are collected through the merge queue's inbox at
//! each settle that follows it while it is open, flume holding no outcome
//! of it, and at no other settle but the one that submits the place anew,
//! since flume makes every submission of a place (core.6), or read from
//! submit's answer where the merge queue decided the submission as it
//! took it in and delivered the outcome with that answer, and acted on
//! once each, then confirmed to the merge queue so no later settle is
//! given it, an outcome a settle could not act on left unconfirmed for
//! the next: a landing makes the
//! work over, a failure or a conflict starts the kind's fix round, as found
//! work from its last stage does where the fix round is a stage before it,
//! every going-back counted together up to the kind's bound. A withdrawal, and a landing before flume
//! submits, are read from the merge queue's record of the branch, never
//! one it held before the place's launch or before flume's submit (3,
//! 99); an open submission's base is driven one round per command, and
//! never submitted anew. Where the merge queue answers a submit with a
//! request it holds and no entry, the submission is open and undecided
//! until an intake takes the request in, its base driven as an open
//! submission's is; the entry taken in from it is followed in the
//! merge queue's record, which gives its outcome where the merge queue
//! delivered it to the request rather than the place, acted on once
//! whichever of the record and the inbox gives it first (124, 133, C.6).
//! An outcome of a submission before the one flume last made decides
//! nothing of the place, and is confirmed with no act (133).
//! A branch the merge queue could not read is passed over, named in
//! status, and decides nothing of the place unless it is the place's
//! base, where its submission is: the record and the inbox of every other
//! branch are read and acted on still (15, 68, 99, 133).
//!
//! A base place's submission is made only by its caller's retry, its
//! branch submitted by name at the revision where the merge queue says
//! it lives, from the repository with no worktree; its outcomes are read
//! from the merge queue's record of its branch alone, never an inbox, and
//! a failure or a conflict starts nothing: the place waits on its caller
//! with the merge queue's words (47, 111, 112, 117, 133, 203; core.6).
//!
//! A submission whose landing the forge refused, which the merge queue
//! holds, is neither failed nor landed: read held from the inbox or the
//! merge queue's record, it has the place wait on its caller to retry
//! its kind's fix round with the forge's words, while the place waits on
//! that submission alone, and starts no stage, launches no fix, counts no
//! going-back, takes no verdict and steps no round for it; it stays the
//! place's open submission, read again at each settle (99, 112, 130, 133,
//! 203; core.58).

use crate::base::{base_place, submission_open};
use crate::fixes::{plan, Found};
use crate::machine::Outcome;
use crate::start::Starts;
use crate::{Commit, Engine};
use flume_seams::*;

impl Engine {
    /// The submission's step for a live place; true when it changed
    /// something. Its inbox is asked only while its submission is open:
    /// a place flume has not submitted, or whose outcome it holds, has
    /// nothing pending in the merge queue for a settle to collect, and
    /// its withdrawal and its landing by hand are read from the record
    /// (99, 111, 133; record 0012). Collecting the place's outcomes counts
    /// as a change only where it moved the place's held state: an outcome
    /// the merge queue hands again, one flume acted on before, changes
    /// nothing, so the step goes on, and the settle reads the place's
    /// stage, its prompt's receipt and its end, rather than spending its
    /// steps on the inbox (40, 46, 74, 133).
    pub(crate) fn submission(&self, held: &HeldState) -> bool {
        let place = &held.place;
        if !place.materials.kind.lands {
            return false;
        }
        let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
            return false;
        };
        let id = &place.id;
        let ours = &held.submission;
        let base = base_place(&place.materials.kind);
        if !base && submission_open(held) {
            let version = || self.held(id);
            let before = version();
            if self.collect(id, queue.as_ref(), &place.place_ref()) && version() != before {
                return true;
            }
        }
        match own_read(
            held,
            queue.read_submission(&place.materials.repository, &place.branch),
        ) {
            SubmissionRead::CouldNotRead { .. } => false,
            SubmissionRead::Found { submission } => match &submission.state {
                SubmissionState::Landed { commit } if submission.target == place.base => {
                    self.over(
                        id,
                        Over::Landed {
                            commit: commit.clone(),
                        },
                    );
                    true
                }
                // A landing the forge refused, which the merge queue holds:
                // the place waits on its caller, or, once a retry of its
                // caller's has delivered its stages again, its submission
                // is made, withdrawing the held one (112, 133; core.58).
                SubmissionState::Held { words } if is_ours(&held.submission, &submission) => {
                    self.landing_held(id, words) || self.due(held, queue.as_ref())
                }
                // A held landing's withdrawal is taken though `waiting`
                // holds its words (112).
                SubmissionState::Withdrawn
                    if is_ours(&held.submission, &submission)
                        && (ours.waiting.is_none() || ours.landing_refused) =>
                {
                    self.verdict(id, Verdict::Withdrawn);
                    true
                }
                // A base place's failure or conflict is read from the
                // record, since no inbox gives an outcome of a submission
                // by name (133, 203).
                SubmissionState::Failed { .. } | SubmissionState::Conflict { .. }
                    if base && is_ours(&held.submission, &submission) && ours.verdict.is_none() =>
                {
                    match recorded(queue.as_ref(), place, &submission.state) {
                        Some(outcome) => {
                            self.outcome(id, outcome, || false);
                            true
                        }
                        None => false,
                    }
                }
                SubmissionState::Failed { .. } | SubmissionState::Conflict { .. }
                    if submission.request.is_some()
                        && is_ours(&held.submission, &submission)
                        && ours.verdict.is_none() =>
                {
                    self.taken_in(id, &submission);
                    match recorded(queue.as_ref(), place, &submission.state) {
                        Some(outcome) => {
                            self.outcome(id, outcome, || false);
                            true
                        }
                        None => false,
                    }
                }
                state if state.open() => {
                    let taken = self.taken_in(id, &submission);
                    // A held landing back in the queue, once another
                    // submission it carried left, ends the place's wait
                    // (112, 124).
                    let back = is_ours(&held.submission, &submission) && self.back_in_queue(id);
                    let stepped = self.step_base(
                        queue.as_ref(),
                        &place.materials.repository,
                        &submission.target,
                    );
                    taken || back || stepped
                }
                _ => self.due(held, queue.as_ref()),
            },
            SubmissionRead::None => self.due(held, queue.as_ref()),
        }
    }

    /// Collects the place's pending outcomes and acts on each once, in
    /// the order given, confirming each to the merge queue once the
    /// place's state holds what it decided and before the stage it sends
    /// the place back to starts, so a later settle is given
    /// only what is new; an outcome of a submission before the one flume
    /// last made decides nothing and is confirmed with no act, and one
    /// whose act was not written is left unconfirmed for the next settle
    /// (133). An inbox that cannot be read is named in status and acts on
    /// nothing, and a branch it passed over is named in status and decides
    /// nothing of the outcomes it gave (133, 68). The outcome of a
    /// request's entry, which the merge queue's record gives as well, is
    /// acted on only where neither gave it since flume's submit (124,
    /// C.6). A confirm the merge queue could not take leaves the outcome
    /// pending, given again by the next inbox and acted on there no more
    /// than once (74). True when it changed something.
    fn collect(&self, id: &PlaceId, queue: &dyn MergeQueue, place: &PlaceRef) -> bool {
        match queue.inbox(place) {
            Inbox::CouldNotRead { reason } => {
                self.act_on(id, |held| {
                    let read = held.submission.unread.as_ref() == Some(&reason);
                    let facts = if read {
                        vec![]
                    } else {
                        vec![Commit::of("v1.SubmissionUnread").with("words", &reason)]
                    };
                    ((), facts)
                });
                false
            }
            Inbox::Outcomes {
                outcomes,
                passed_over,
            } => {
                let mut changed = self
                    .act_on(id, |held| {
                        let ours = &held.submission;
                        let read = ours.unread.is_some() || ours.passed_over != passed_over;
                        let facts = if read {
                            vec![Commit::of("v1.SubmissionRead").with("passed_over", &passed_over)]
                        } else {
                            vec![]
                        };
                        (read, facts)
                    })
                    .unwrap_or(false);
                for handed in outcomes {
                    let Some(read) = self.held(id) else {
                        break;
                    };
                    let ours = &read.submission;
                    let acted = ours.request.is_some() && ours.verdict.is_some();
                    let confirm = || {
                        handed
                            .key
                            .as_ref()
                            .is_some_and(|key| self.confirm_outcome(id, key).is_ok())
                    };
                    if !decides(ours, &handed.submission) || acted {
                        confirm();
                    } else {
                        self.outcome(id, handed.outcome, confirm);
                    }
                    changed = true;
                }
                changed
            }
        }
    }

    /// The place's submission read held, its landing refused by the forge
    /// with `words`: the place waits on its caller to retry its kind's fix
    /// round with them, committed once, in the place's task, while the place
    /// waits on that submission alone, its words and since standing as
    /// first written; nothing is started, launched, counted or decided
    /// for it (112, 130, 133; core.16, core.58). True when it was written
    /// now.
    pub(crate) fn landing_held(&self, id: &PlaceId, words: &str) -> bool {
        self.hold_landing(id, words).unwrap_or(false)
    }

    /// [`Engine::landing_held`]'s write: whether it was written now, or
    /// none where the place is gone or its state could not be written.
    fn hold_landing(&self, id: &PlaceId, words: &str) -> Option<bool> {
        self.act_on(id, |held| {
            if held.submission.landing_refused || !waits_on_its_submission(held) {
                return (false, vec![]);
            }
            (
                true,
                vec![Commit::of("v1.LandingRefused").with(
                    "waiting",
                    format!("the forge refused the submission's landing: {words}"),
                )],
            )
        })
    }

    /// The wait on a held landing ended by its submission's return to the
    /// queue; true when it was ended now (112, 124; core.58).
    fn back_in_queue(&self, id: &PlaceId) -> bool {
        self.act_on(id, |held| {
            if !held.submission.landing_refused {
                return (false, vec![]);
            }
            (true, vec![Commit::of("v1.LandingRetaken")])
        })
        .unwrap_or(false)
    }

    /// The entry an intake took the place's request in as, recorded as
    /// the place's submission once read; true when it was recorded now
    /// (124).
    fn taken_in(&self, id: &PlaceId, submission: &Submission) -> bool {
        self.act_on(id, |held| {
            let ours = &held.submission;
            if ours.id.is_some() || ours.request.is_none() || submission.request != ours.request {
                return (false, vec![]);
            }
            (
                true,
                vec![Commit::of("v1.SubmissionTaken").with("id", &submission.id)],
            )
        })
        .unwrap_or(false)
    }

    /// Drives `base`'s queue one round, once per repository and base in
    /// this command however many places wait on it, and never in a reaction
    /// to a change. True when the round ran, so the place is read again.
    fn step_base(&self, queue: &dyn MergeQueue, repository: &str, base: &str) -> bool {
        if self.reacting.load(std::sync::atomic::Ordering::SeqCst) {
            return false;
        }
        let first = crate::lock(&self.stepped).insert((repository.to_string(), base.to_string()));
        if !first {
            return false;
        }
        matches!(queue.step(repository, base), Stepped::Stepped)
    }

    /// A due submission is made unless held, with no agent of the place
    /// live (47, 111). A request the merge queue holds for the place, not
    /// yet taken in, is open and undecided, its base driven one round as
    /// an open submission's is, so an intake there takes it in (124, 125).
    fn due(&self, held: &HeldState, queue: &dyn MergeQueue) -> bool {
        let ours = &held.submission;
        let place = &held.place;
        if ours.due && held.submission_hold().is_none() && held.live_start().is_none() {
            return self.submit(&place.id, false);
        }
        if ours.request.is_some() && ours.id.is_none() && ours.verdict.is_none() {
            return self.step_base(queue, &place.materials.repository, &place.base);
        }
        false
    }

    /// Submits the place's branch at its head to its base, holding no
    /// wait on the verdict (111, 117): a base place's by its branch's
    /// name, at the revision where the merge queue says the branch
    /// lives, from the repository, and any other's from its worktree's
    /// head (203). A retry naming the submission submits whether or not
    /// one is due (49). The place is marked submitting, with no count,
    /// before the merge queue is called, and the submit is counted in the
    /// one write that records the merge queue's answer, its refusal among
    /// them, so no reader finds it counted without its answer (48).
    pub(crate) fn submit(&self, id: &PlaceId, retried: bool) -> bool {
        self.collect_before(id, retried);
        let claimed = self.act_on(id, |held| {
            if held.phase != Phase::Live || !(retried || held.submission.due) {
                return (None, vec![]);
            }
            // The submit, an effect begun before the merge queue is called
            // and concluded by its answer.
            let begun = Commit::of("v1.EffectBegun")
                .with(
                    "effect",
                    serde_json::json!({"act": "submit", "submit": held.submission.submits + 1}),
                )
                .with_some("before", held.submission.id.as_ref());
            (Some(held.place.clone()), vec![begun])
        });
        let Some(Some(_)) = claimed else {
            return false;
        };
        // The submit runs beside the place's task, and its conclusion
        // records the merge queue's answer.
        true
    }

    /// The submit `key` of the place `held`, run beside its task,
    /// committing nothing: made to its merge queue, a base place's by its
    /// branch's name at the revision where the merge queue says the branch
    /// lives, any other's from its worktree's head; its outcome the merge
    /// queue's answer, with the outcome it decided at once where it decided
    /// one. Run again after a restart, the merge queue's submit by name
    /// gives the submission standing.
    pub(crate) fn run_submit(&self, held: &HeldState, key: &str) -> Outcome {
        let place = &held.place;
        let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) else {
            return Outcome::failed(key, format!("{} binds no merge queue", place.id));
        };
        // The branch's newest entry now is never this submission, whose
        // entry is the one the submit makes, or the one an intake takes
        // its request in as later.
        let before = match on_base(
            &place.base,
            queue.read_submission(&place.materials.repository, &place.branch),
        ) {
            SubmissionRead::Found { submission } => Some(submission.id),
            SubmissionRead::None | SubmissionRead::CouldNotRead { .. } => None,
        };
        let head = if base_place(&place.materials.kind) {
            match self.base_place_head(place, queue.as_ref()) {
                Ok(revision) => SubmitHead::Branch {
                    branch: place.branch.clone(),
                    revision,
                },
                Err(reason) => {
                    let reason =
                        format!("the head of {} could not be read: {reason}", place.branch);
                    return Outcome::of(key, submitted(None, None, before, Some(reason)));
                }
            }
        } else {
            SubmitHead::Worktree {
                head: self
                    .history
                    .head(&place.materials.repository, &place.branch)
                    .unwrap_or_else(|| place.base_revision.clone()),
            }
        };
        match queue.submit(&place.place_ref(), &head) {
            Submitted::Submitted { submission } => {
                Outcome::of(key, submitted(Some(&submission), None, before, None))
            }
            Submitted::Requested { request } => {
                Outcome::of(key, submitted(None, Some(request), before, None))
            }
            // The outcome decided at once rides in the submit's own
            // outcome, which its conclusion, or a settle after a restart,
            // reads from the place's state and acts on.
            Submitted::Decided {
                submission,
                outcome,
                key: confirm,
            } => {
                let commit = submitted(Some(&submission), None, before, None);
                let commit = match outcome {
                    SubmissionOutcome::Held { words } => commit.with("held", words),
                    SubmissionOutcome::Conflict { ref base, .. } => {
                        let onto = base.clone();
                        commit
                            .with_some("decided", verdict_of(outcome))
                            .with("onto", onto)
                    }
                    outcome => commit.with_some("decided", verdict_of(outcome)),
                };
                Outcome::of(key, commit.with_some("confirm", confirm))
            }
            Submitted::Refused { reason } => {
                Outcome::of(key, submitted(None, None, before, Some(reason)))
            }
        }
    }

    /// Collects the place's inbox before flume submits it anew after an
    /// outcome, the one time a settle reads the inbox of a place whose
    /// submission is decided: anything pending for the place then is of a
    /// submission whose verdict flume holds, or of none of the place's,
    /// and is no outcome of the one it makes now, so the settles that
    /// follow collect that submission's alone, and an outcome flume acted
    /// on whose confirm the merge queue could not take is confirmed here,
    /// acted on no more (99, 101, 133).
    fn collect_before(&self, id: &PlaceId, retried: bool) {
        let Some(read) = self.held(id) else {
            return;
        };
        let held = read;
        let place = &held.place;
        let ours = &held.submission;
        if held.phase != Phase::Live
            || !(retried || ours.due)
            || ours.verdict.is_none()
            || base_place(&place.materials.kind)
        {
            return;
        }
        if let Some(queue) = self.bound(place).ok().and_then(|bound| bound.merge_queue) {
            self.collect(id, queue.as_ref(), &place.place_ref());
        }
    }

    /// Acts on an outcome of the place's submission, or its refusal at
    /// submit: a failure or a conflict starts the kind's fix round with
    /// the merge queue's words, or, for a base place, which has no stage
    /// to start, leaves it waiting on its caller with them, whose fix
    /// lands through a place on its branch (36, 112, 113, 131, 203). A failure or a conflict
    /// is acted on once for the submission flume made, decided in the
    /// write itself: two settles that read it at once, or one that
    /// reads it again from the record or the inbox, find the verdict
    /// held and change nothing, so it is counted once toward the kind's
    /// bound and never sends back over the fix round's agent (74, 75).
    pub(crate) fn verdict(&self, id: &PlaceId, verdict: Verdict) {
        self.verdict_at(id, verdict, None, || false);
    }

    /// Acts on the outcome the merge queue decided at once for the place's
    /// last submit, as its `Submitted` holds it in the place's state, and
    /// confirms it once acted on: at the submit's conclusion, or at a
    /// settle after a restart that came between them. True once the
    /// place's state holds what it decided.
    pub(crate) fn decided_outcome(&self, id: &PlaceId) -> bool {
        let Some(decided) = self.held(id).and_then(|held| held.submission.decided) else {
            return false;
        };
        let confirm = || {
            decided
                .confirm
                .as_ref()
                .is_some_and(|key| self.confirm_outcome(id, key).is_ok())
        };
        match (&decided.held, &decided.verdict) {
            (Some(words), _) => {
                let held = self.hold_landing(id, words).is_some();
                if held {
                    confirm();
                }
                held
            }
            (None, Some(verdict)) => {
                self.verdict_at(id, verdict.clone(), decided.onto.clone(), confirm)
            }
            (None, None) => false,
        }
    }

    /// Acts on an outcome of the place's submission as [`Engine::verdict`]
    /// acts on its verdict, a conflict's at the base's revision the merge
    /// queue tested against (112), and takes a held landing as the place's
    /// wait, never as a verdict (133; core.58); true once the place's state
    /// holds what it decided, written now or before, so it may be confirmed
    /// (133). A held landing decides nothing, and the merge queue's record
    /// gives it again at each settle that reads the submission, so it is
    /// confirmed once the place's state is read and written for it.
    /// `confirm` runs once the place's state holds what the outcome
    /// decided, and before anything that write starts: see
    /// [`Engine::verdict_at`].
    pub(crate) fn outcome(
        &self,
        id: &PlaceId,
        outcome: SubmissionOutcome,
        confirm: impl FnOnce() -> bool,
    ) -> bool {
        let onto = match &outcome {
            SubmissionOutcome::Conflict { base, .. } => Some(base.clone()),
            SubmissionOutcome::Held { words } => {
                let held = self.hold_landing(id, words).is_some();
                if held {
                    confirm();
                }
                return held;
            }
            _ => None,
        };
        let Some(verdict) = verdict_of(outcome) else {
            return false;
        };
        self.verdict_at(id, verdict, onto, confirm)
    }

    /// Acts on a verdict, a conflict's at `onto` where it is known; a base
    /// place's failure or conflict, where its kind names a fix, launches
    /// that fix as a conflict with its base does, decided in the write that
    /// holds the verdict, so it is acted on once (112, 203). True once
    /// the place's state holds it, written now or before; false where the
    /// place is gone or its state could not be written.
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
        confirm: impl FnOnce() -> bool,
    ) -> bool {
        let limit = self.defaults.send_backs;
        let now = self.host.now();
        let Some(read) = self.held(id) else {
            return false;
        };
        let place_of = self.fix_place_of(&read);
        let back = self.act_on(id, |held| {
            if matches!(verdict, Verdict::Failed { .. } | Verdict::Conflict { .. })
                && held.submission.verdict.is_some()
            {
                return (None, vec![]);
            }
            // A verdict on a held landing ends its wait, each arm below
            // giving what the place waits on next.
            let waiting = if held.submission.landing_refused {
                None
            } else {
                held.submission.waiting.clone()
            };
            let decided = |waiting: Option<String>| {
                Commit::of("v1.SubmissionDecided")
                    .with("verdict", &verdict)
                    .with_some("waiting", waiting)
            };
            let (cause, words) = match &verdict {
                Verdict::Landed { commit, .. } => {
                    let mut facts = vec![decided(waiting)];
                    if held.phase == Phase::Live {
                        facts.push(Commit::of("v1.WorkOver").with_over(&Over::Landed {
                            commit: commit.clone(),
                        }));
                    }
                    return (None, facts);
                }
                Verdict::Withdrawn => {
                    return (
                        None,
                        vec![decided(Some(
                            "the merge queue withdrew the submission".into(),
                        ))],
                    );
                }
                Verdict::Refused { reason } => {
                    return (
                        None,
                        vec![decided(Some(format!(
                            "the merge queue refused the submission: {reason}"
                        )))],
                    );
                }
                Verdict::Failed { words } => ("the submission failed", words),
                Verdict::Conflict { words, .. } => {
                    ("the submission conflicted with its base", words)
                }
            };
            if held.phase != Phase::Live {
                return (None, vec![decided(waiting)]);
            }
            // A statechart place's outcome is evidence its statechart reads
            // at the next tick: no fix round starts, and its words wait for
            // the stage the run enters next (112, 176).
            if held.chart.is_some() {
                let decided_submission = SubmissionHeld {
                    verdict: Some(verdict.clone()),
                    ..held.submission.clone()
                };
                return (
                    None,
                    vec![
                        decided(waiting),
                        Commit::of("v1.ChartWordsRead")
                            .with("words", crate::chart::failure_words(&decided_submission)),
                    ],
                );
            }
            if base_place(&held.place.materials.kind) {
                let submission = held.submission.id.clone().unwrap_or_default();
                let found = Found::submission(&held.place, &submission, &verdict, onto.as_ref());
                if let (Some(_), Some(found)) = (&held.place.materials.fixes_as, found) {
                    let mut facts = vec![decided(Some(found.said.clone()))];
                    let (number, planned) = plan(held, &found, limit, now, &place_of).facts();
                    facts.extend(planned);
                    return (number.map(After::Fix), facts);
                }
                return (None, vec![decided(Some(format!("{cause}: {words}")))]);
            }
            match fix_round(held, limit, cause, words) {
                Some(Round::Back(_, _, sent)) => (Some(After::Back), vec![decided(waiting), sent]),
                Some(Round::Spent(spent)) => (None, vec![decided(Some(spent))]),
                None => (None, vec![decided(waiting)]),
            }
        });
        let Some(back) = back else {
            return false;
        };
        // The confirm begins once the state holds the verdict; a stage it
        // sent the work back to starts from the state once no confirm is
        // open, so no reader finds it begun again while the merge queue
        // still owes the outcome.
        let confirming = confirm();
        match back {
            Some(After::Back) if !confirming => {
                self.start_sent_back(id);
            }
            Some(After::Fix(number)) => self.launch_fix(id, number),
            _ => {}
        }
        true
    }

    /// The stage the last outcome sent the work back to, started with its
    /// words read from the place's state, once no confirm of an outcome is
    /// open (`flume-confirms-an-outcome-only-once-it-acted-on-it`); true
    /// where it was started.
    pub(crate) fn start_sent_back(&self, id: &PlaceId) -> bool {
        let Some(held) = self.held(id) else {
            return false;
        };
        let Some(back) = held.submission.back.clone() else {
            return false;
        };
        let confirming = held
            .effects
            .values()
            .any(|effect| matches!(effect.act, EffectAct::Confirm { .. }));
        if confirming || held.phase != Phase::Live {
            return false;
        }
        self.start_stage(id, back.index, Some(back.words));
        true
    }

    /// Found work from the kind's last stage starts the kind's fix round
    /// with the findings as its words where the fix round is a stage
    /// before it, once the agent that stopped short is quiet and ended, so
    /// the place never has two agents (131, 30). A found from any other
    /// stage, and from a last stage that is its kind's own fix round, goes
    /// back nowhere: it changes nothing here, its agent kept as any
    /// stop-short's, and is taken as needing an answer, which a caller's
    /// retry gives (42, 49, 131). True when it changed something.
    /// It reads the stage at `at`, else the current stage (131).
    pub(crate) fn found_work(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(read) = self.held(id) else {
            return false;
        };
        let held = read;
        let Some(index) = at
            .or(held.current)
            .filter(|index| sent_back_by(&held, *index))
        else {
            return false;
        };
        if let Some(start) = held.stages[index].start.clone().filter(|start| start.live) {
            let reading = self.read_agent(id, &start);
            if reading.state != AgentState::Stopped {
                if !reading.quiet() {
                    return false;
                }
                return self.close_for(id, &start, CloseFor::SendBack).is_ok();
            }
            self.on_start(id, &start.identity, |held, index| {
                vec![Commit::of("v1.AgentGone").of_start(held, index)]
            });
        }
        self.sent_back(id, at)
    }

    /// Found work from the stage at `at`, its agent closed or gone: the
    /// kind's fix round started with the findings as its words, or the
    /// place waiting on its caller where the fix round is spent.
    /// True when it changed something.
    pub(crate) fn sent_back(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(held) = self.held(id) else {
            return false;
        };
        let Some(index) = at.or(held.current) else {
            return false;
        };
        let limit = self.defaults.send_backs;
        let back = self.act_on(id, |held| {
            if held.live_start().is_some() || at.or(held.current) != Some(index) {
                return (None, vec![]);
            }
            if !sent_back_by(held, index) {
                return (None, vec![]);
            }
            let words = held.stages[index]
                .end
                .as_ref()
                .and_then(|end| end.words.clone())
                .unwrap_or_default();
            let cause = format!("the {} stage found work", held.stages[index].name);
            match fix_round(held, limit, &cause, &words) {
                Some(Round::Back(target, words, sent)) => (Some(Some((target, words))), vec![sent]),
                Some(Round::Spent(spent)) => (
                    Some(None),
                    vec![Commit::of("v1.SubmissionWaits").with("waiting", spent)],
                ),
                None => (Some(None), vec![]),
            }
        });
        match back.flatten() {
            Some(Some((target, words))) => {
                self.start_stage(id, target, Some(words));
                true
            }
            Some(None) => true,
            None => false,
        }
    }

    /// The place's work is over (63).
    pub(crate) fn over(&self, id: &PlaceId, over: Over) {
        self.act_on(id, |held| {
            if !matches!(held.phase, Phase::Live) {
                return ((), vec![]);
            }
            let mut facts = vec![
                Commit::of("v1.WorkOver").with_over(&over),
                Commit::of("v1.SubmissionDue").with("due", false),
            ];
            if held.submission.landing_refused {
                facts.push(Commit::of("v1.LandingRetaken"));
            }
            ((), facts)
        });
    }
}

/// read-submission's answer as a place on `base` takes it: a branch
/// passed over decides that branch alone, so the read stands past every
/// other one, and where the branch passed over is the base, the one
/// branch flume submits the place to, the place's own submission could
/// not be read, whatever the other branches gave (15, 68, 99).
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
/// its base (15): a submission it held before the place was launched, an
/// earlier place's of the same name, reads as none (3, 99, 132).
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

/// Whether the place waits on its submission alone: live, submitted by
/// flume with nothing due and no verdict taken since, no stage live, and
/// its last stage delivered or finished, a base place's always, so a held
/// entry read again after a caller's retry raises no wait (112, 203;
/// core.58).
fn waits_on_its_submission(held: &HeldState) -> bool {
    let ours = &held.submission;
    held.phase == Phase::Live
        && ours.made()
        && !ours.due
        && ours.verdict.is_none()
        && held.live_start().is_none()
        && held
            .stages
            .last()
            .is_none_or(|last| matches!(last.state, StageState::Delivered | StageState::Finished))
}

/// Whether an outcome of `submission`, by the merge queue's id, decides
/// the place: the entry flume's submit last made, or, while the place's
/// request is not yet read taken in, any entry but the one before it. An
/// earlier submission's, acted on when it was given first, or an earlier
/// place's of the same name, decides nothing now (99, 124, 133).
fn decides(ours: &SubmissionHeld, submission: &str) -> bool {
    match &ours.id {
        Some(id) => id == submission,
        None => ours.request.is_some() && ours.before.as_deref() != Some(submission),
    }
}

/// Whether the entry read is the place's submission: the one flume's
/// submit made, or one an intake took in from the request it opened
/// (99, 124).
fn is_ours(ours: &SubmissionHeld, submission: &Submission) -> bool {
    ours.id.as_ref() == Some(&submission.id)
        || (ours.request.is_some() && submission.request == ours.request)
}

/// A decided entry's outcome as the merge queue's record gives it; a
/// conflict found before any test names the base's revision where it
/// lives now, and is read at a later settle where that cannot be read
/// (112, 126).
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
        SubmissionState::Conflict { files, base, words } => {
            let base = match base {
                Some(base) => base.clone(),
                None => match queue.base_revision(&place.materials.repository, &place.base) {
                    BaseRevision::At { revision } => revision,
                    BaseRevision::Refused { .. } | BaseRevision::Unlanded => return None,
                },
            };
            Some(SubmissionOutcome::Conflict {
                files: files.clone(),
                base,
                words: words.clone(),
            })
        }
        SubmissionState::Waiting
        | SubmissionState::UnderTest
        | SubmissionState::Withdrawn
        | SubmissionState::Held { .. } => None,
    }
}

/// Whether the stage at `index` ended short having found work that sends
/// the place back: the kind's last stage, its fix round a stage before
/// it, not yet started nor refused past the kind's bound. A found from
/// any other stage, and from a last stage that is its kind's fix round,
/// is no send-back, since no stage before it can do that work again, and
/// is taken as needing an answer (42, 131). The settle and status read
/// it alike, so status never says a place waits on an answer that the
/// next settle sends back, nor the reverse.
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
/// settle read it alike (42, 53, 131).
pub(crate) fn found_goes_back(held: &HeldState, index: usize) -> bool {
    index + 1 == held.stages.len() && fix_round_of(held).is_some_and(|round| round < index)
}

/// The kind's fix round, the one reading of it the send-back, the move a
/// place past its bound waits on and a found all take: the position of
/// the stage the kind's last stage names for a failed submission, that
/// last stage where it names none, and none for a kind with no stages.
/// weir refuses a name that is no stage of the kind, so the last stage
/// stands only where it names none (23, 112, 131; core.4).
pub(crate) fn fix_round_of(held: &HeldState) -> Option<usize> {
    let last = held.stages.len().checked_sub(1)?;
    let named = held
        .place
        .materials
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

/// What the kind's fix round comes to, read from the place's state.
pub(crate) enum Round {
    /// Back to the stage at `0` with the words `1`: every stage from it
    /// not reached again, by the fact `2`.
    Back(usize, String, Commit),
    /// Past the bound: the place waits on its caller with these words.
    Spent(String),
}

/// The kind's fix round read from the place's state `held`: the stage
/// [`fix_round_of`] reads, and every stage from it not reached again,
/// counted as one going-back against the last stage's bound, flume's
/// default where it sets none; past the bound, the words the place waits on
/// its caller with, `cause` and the words. The fix round lets go of its
/// stage's count, so it counts only what is made after it, and leaves every
/// later stage's as it stands.
fn fix_round(held: &HeldState, limit: u32, cause: &str, words: &str) -> Option<Round> {
    let allowed = held
        .place
        .materials
        .kind
        .stages
        .last()?
        .send_back_limit
        .unwrap_or(limit);
    let target = fix_round_of(held)?;
    if held.submission.send_backs >= allowed {
        return Some(Round::Spent(format!(
            "{cause}: {words}. The place went back {} times, as many as its kind allows",
            held.submission.send_backs
        )));
    }
    let sent = Commit::of("v1.SentBack")
        .with("index", target)
        .with("indices", (target..held.stages.len()).collect::<Vec<_>>())
        .with("words", words);
    Some(Round::Back(target, words.to_string(), sent))
}

/// An outcome as the answer reports it: the merge queue removes nothing
/// of a place (113). A conflict's words name the files contested and the
/// base's revision the merge queue tested against, which the fix round's
/// agent merges into the place's branch and commits before anything
/// else; flume merges nothing itself (14, 112, core.5). A held outcome
/// decides nothing, and reaches no verdict (112; core.58).
fn verdict_of(outcome: SubmissionOutcome) -> Option<Verdict> {
    Some(match outcome {
        SubmissionOutcome::Landed { commit } => Verdict::Landed {
            commit,
            place_removed: false,
            branch_removed: false,
        },
        SubmissionOutcome::Failed { words } => Verdict::Failed { words },
        SubmissionOutcome::Held { .. } => return None,
        SubmissionOutcome::Conflict { files, base, words } => {
            let words = format!(
                "{words}\n\nThe files contested: {}.\nThe base's revision the merge queue tested against: {base}.",
                files.join(", ")
            );
            Verdict::Conflict {
                files: files.into(),
                words,
            }
        }
    })
}

/// What follows a verdict's write: the place's fix round started at a
/// stage with the words, or a base place's fix launched by its number.
enum After {
    Back,
    Fix(u32),
}

/// The merge queue's answer to flume's submit as the place's own, in the
/// event that records it with the submit's count: the entry it made, or the
/// request it opened, the branch's newest entry before it never read as the
/// place's, or its refusal, the place then waiting on its caller with the
/// merge queue's words.
fn submitted(
    submission: Option<&Submission>,
    request: Option<String>,
    before: Option<String>,
    refused: Option<String>,
) -> Commit {
    Commit::of("v1.Submitted")
        .with_some("id", submission.map(|submission| submission.id.clone()))
        .with_some(
            "submission_request",
            submission
                .and_then(|submission| submission.request.clone())
                .or(request),
        )
        .with_some("before", before.as_ref())
        .with_some("refused", refused.as_ref())
        .with_some(
            "waiting",
            refused
                .as_ref()
                .map(|reason| format!("the merge queue refused the submission: {reason}")),
        )
}
