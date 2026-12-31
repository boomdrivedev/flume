//! The tidy. A place whose work is over and whose agent has stopped is
//! removed through its repository's teardown
//! (flume-removes-a-place-through-its-repositorys-teardown). It is kept
//! when it holds work or its teardown fails
//! (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
//! Its branch goes only through remove-branch's judgement, and is named
//! once when kept (a-branch-goes-only-when-its-base-holds-each-change-of-it).
//! Where the place ended with nothing left to do, remove-branch is given
//! the commit that its end recorded, and removes the branch while its head
//! is that commit, whatever commits it holds. It is given none for a place
//! that ended in any other way.
//! A branch that remove-branch keeps is recorded among the host's own
//! documents, by its repository and branch, with the place's kind and
//! name, the place, the branch's head and the time, so a later launch of
//! the same repository, kind and name takes it up by naming its head. The
//! record is written by compare-and-set at the version read, and the
//! place's held state goes only once it is written: a write that does not
//! land keeps the place, logged, for the next settle's tidy to keep the
//! branch and record it again. A branch that remove-branch removes or
//! reads gone takes its record with it. A branch that may go and that git
//! refuses to delete stays, and the place with it, its worktree gone:
//! its status and one line of flume's log say that the branch stays, in
//! git's words cleaned of secrets, and each later settle tries again and
//! says nothing more for the same words
//! (no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name,
//! no-tool-repeats-a-secret-or-a-private-name). A branch that the merge queue
//! keeps, and a standing role's place, which has none, get no record
//! (one-live-place-for-each-repository-kind-and-name,
//! a-hosts-own-bookkeeping-stays-apart-from-every-drive).
//! The end of a dropped place whose launch the drive offers at a newer lease
//! removes no branch, of whatever kind the place is: the newer lease goes on
//! from it (a-launch-granted-again-starts-from-its-base).
//! While a place is kept for what lies in its folder, flume host settles it once
//! a minute, and that settle ends at its first step, the read of that folder,
//! until the read shows nothing left to keep the place
//! (a-settle-reads-only-the-places-where-something-is-pending).
//! Nothing is removed while the merge queue cannot be read. Every hold
//! of its starts ends before anything of it is removed, and an end that
//! leaves a process keeps it, named with the host's words
//! (every-process-of-a-stages-agent-ends-with-the-agent). What the
//! terminal made for the place is tidied, and kept where what flume did
//! not make holds it
//! (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
//! A landed place whose branch got a commit after the landing, whose change
//! the base lacks, is kept whole, the commit named. The head that landed is
//! the one that the merge queue's record gives, and the branch is read there
//! and then, never from the status that flume host keeps
//! (flume-host-answers-status-from-the-status-it-keeps).
//! A place whose kind holds a conversation is kept while a process runs
//! its last conversation start's session. A place read gone is removed
//! all the same, so its location holds nothing of it. flume host's claim
//! of a place's worktree is released before the place is removed, and a
//! refused release keeps no place, its words given
//! (a-worktree-names-its-one-submitter). Its held state and folder go
//! last. Its document alone is kept apart from a live place's
//! while an end of it stands pending, or while it records a member's
//! move whose answer flume's store does not yet hold
//! (flume-keeps-only-the-live-state-of-its-places). A base place has no
//! worktree to remove and no teardown to run. The merge queue closes its
//! branch into its base, never the place seam, and a branch the merge
//! queue keeps is named once with its words
//! (a-base-places-branch-is-the-merge-queues-to-make-and-close). A
//! standing role's place is tidied by its checkouts, each read through
//! the place seam. A checkout that cannot be read, or that holds anything,
//! keeps the place whole, named with its paths under the checkout's
//! folder. Otherwise every checkout and its location are removed with no
//! teardown, and no branch is removed or kept for it.

use crate::base::base_place;
use crate::machine::asks::requests::{TidyKept, WorktreeGone};
use crate::machine::asks::runs::StartEnds;
use crate::machine::going::Going;
use crate::machine::words::{without_secrets, Known};
use crate::pending::hands_on;
use crate::start::Starts;
use crate::take::being_asked;
use crate::{Answer, BranchKept, Engine, KeptPlace, TerminalTidied, Tidied, WorktreeClaimKept};
use flume_seams::*;

/// The commit that the place's work ended at with nothing left to do; none
/// where it ended in any other way.
fn ended_at(held: &HeldState) -> Option<&Revision> {
    held.ends.iter().find_map(|end| match &end.of {
        EndOf::Nothing { head, .. } => head.as_ref(),
        _ => None,
    })
}

/// Whether the work of a place ended as `over` by a drop.
fn dropped_over(over: &Over) -> bool {
    matches!(over, Over::Dropped)
}

impl Engine {
    /// Tidies the place, or every place on the host: each whose work is
    /// over is removed or kept naming why, and each whose work is not
    /// over is named so.
    pub fn tidy(&self, place: Option<&PlaceId>) -> Answer {
        let mut tidy = self.settle_attended();
        let targets: Vec<PlaceId> = match place {
            Some(id) => {
                if self.store.read(id).is_none() && !tidy.removed.contains(id) {
                    return Answer::refused(self.no_place(id));
                }
                vec![id.clone()]
            }
            None => self
                .store
                .read_every()
                .into_iter()
                .map(|read| read.state.place.id.clone())
                .collect(),
        };
        for id in &targets {
            match self.store.read(id).map(|read| read.state.phase.clone()) {
                Some(Phase::Over { .. } | Phase::Gone { .. } | Phase::Tidied { .. }) => {
                    tidy.add(self.settle_place(id))
                }
                Some(_) => tidy.not_over.push(id.clone()),
                None => {}
            }
        }
        let mut kept: Vec<KeptPlace> = vec![];
        for one in tidy.kept.into_iter().rev() {
            if !kept.iter().any(|other| other.place == one.place) {
                kept.insert(0, one);
            }
        }
        tidy.kept = kept;
        if let Some(id) = place {
            tidy.removed.retain(|removed| removed == id);
            tidy.kept.retain(|kept| &kept.place == id);
            tidy.branches_kept.retain(|kept| &kept.place == id);
            tidy.worktree_claims_kept.retain(|kept| &kept.place == id);
            tidy.taken_back.retain(|taken| &taken.place == id);
        }
        Answer::Tidied { tidy }
    }

    /// The first step of flume host's settle of the place `id`: it reads the
    /// place's folder where the place is over and kept for what lies there, and
    /// nothing else of it is left to do. Gives whether what keeps it changed,
    /// which is recorded, while something keeps it, and the settle ends there.
    /// None for any other place, and where the read shows nothing left to keep
    /// it, so the settle goes on. A folder that cannot be read keeps the place, named so,
    /// and its next settle tries again
    /// (a-settle-reads-only-the-places-where-something-is-pending,
    /// flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
    pub(crate) fn still_kept(&self, id: &PlaceId) -> Option<bool> {
        self.end_left_opens(id);
        self.end_closes_owed(id);
        let held = self.store.read(id)?.state;
        let Phase::Over {
            kept: Some(was @ Kept::Holds { .. }),
            ..
        } = &held.phase
        else {
            return None;
        };
        let taken = held.ends.iter().any(|end| end.claim.is_some());
        if held.live_start().is_some() || taken || hands_on(&held, &self.owing()) {
            return None;
        }
        let place = &held.place;
        let seam = self.bound(place).ok()?.place;
        let why = if place.standing_role() {
            self.checkouts_hold(place, seam.as_ref())?
        } else {
            match seam.read(&place.place_ref()) {
                PlaceRead::Live { holds, .. } if holds.any() => Kept::Holds { holds },
                PlaceRead::CouldNotRead { reason } => Kept::Unreadable { reason },
                PlaceRead::Live { .. } | PlaceRead::Gone => return None,
            }
        };
        let changed = why != *was;
        if changed {
            self.keep(id, why, &mut Tidied::default());
        }
        Some(changed)
    }

    /// Tidies the place if its work is over; true when it changed
    /// something.
    pub(crate) fn tidy_place(&self, id: &PlaceId, tidied: &mut Tidied) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let place = &held.place;
        let over = match &held.phase {
            Phase::Over { over, .. } | Phase::Gone { over, .. } => over.clone(),
            _ => {
                tidied.not_over.push(id.clone());
                return false;
            }
        };
        // What the merge queue still holds of a dropped place is withdrawn
        // before anything else, and the place kept while that is owed
        // (a-drop-or-a-done-makes-the-work-over).
        let dropped = matches!(
            held.phase,
            Phase::Over {
                over: Over::Dropped,
                ..
            }
        );
        // So is what the place proposed and nobody answered, whatever the
        // merge queue still owes. A place kept since its folder holds
        // something had it withdrawn before that, and one whose agent can
        // still propose has it withdrawn once that agent is closed
        // (a-waiting-proposal-is-a-card-on-the-rail).
        let holds = matches!(
            held.phase,
            Phase::Over {
                kept: Some(Kept::Holds { .. }),
                ..
            }
        );
        let agent_left = held.live_start().is_some();
        // An elaboration that was closed owes the same, however its place
        // ended (an-elaboration-stays-open-until-it-is-closed).
        let withdraws =
            dropped || matches!(held.phase, Phase::Over { .. }) && held.closed.is_some();
        let mut drafts = match withdraws && !holds && !agent_left {
            true => self.drafts_owed(&held, tidied),
            false => None,
        };
        if dropped {
            if let Some(words) = self.withdrawal_owed(&held) {
                let step = WITHDRAWAL.into();
                let why = Kept::Teardown { step, words };
                // While the act that asks the merge queue runs, no removal
                // begins, so none is recorded as one that failed: the act's
                // end comes first.
                let ours = &held.submission;
                if being_asked(&held.take) || (ours.submitting && !ours.cut_off) {
                    let place = id.clone();
                    tidied.kept.push(KeptPlace { place, why });
                    return false;
                }
                return self.keep(id, why, tidied);
            }
        }
        // A base place's fix writes how it ended onto its base place before
        // anything of it is removed, so its end is never lost.
        if !self.fix_ended(&held, &over) {
            return false;
        }
        let Ok(bound) = self.bound(place) else {
            return false;
        };
        let at = place.place_ref();
        let base = base_place(&place.kind);
        if let (Phase::Over { .. }, Over::Landed { .. }) = (&held.phase, &over) {
            if let Some(words) = self.still_queued(&held) {
                let step = STILL_QUEUED.into();
                return self.keep(id, Kept::Teardown { step, words }, tidied);
            }
        }
        if let Phase::Over { kept, .. } = &held.phase {
            // A place kept since its folder holds something is removed only
            // once that is gone, so while it holds it, its merge queue is
            // asked nothing.
            if let (Some(Kept::Holds { .. }), None) = (kept, held.live_start()) {
                if let PlaceRead::Live { holds, .. } = bound.place.read(&at) {
                    if holds.any() {
                        return self.keep(id, Kept::Holds { holds }, tidied);
                    }
                }
            }
            let mut newest = None;
            if let (true, Some(queue)) = (place.kind.lands, &bound.merge_queue) {
                match self.read_over(&held, queue.as_ref()) {
                    SubmissionRead::CouldNotRead { reason } => {
                        return self.keep(id, Kept::Unreadable { reason }, tidied);
                    }
                    read if dropped => {
                        let owed = self
                            .store
                            .read(id)
                            .and_then(|now| self.withdraw_newest(&now.state, queue.as_ref(), read));
                        if let Some(words) = owed {
                            let step = WITHDRAWAL.into();
                            return self.keep(id, Kept::Teardown { step, words }, tidied);
                        }
                    }
                    SubmissionRead::Found { submission } => newest = Some(submission),
                    SubmissionRead::None => {}
                }
            }
            if let Some((_, start)) = held.live_start() {
                let identity = start.identity.clone();
                let reading = self.read_agent(id, start);
                if reading.state != AgentState::Stopped {
                    if !reading.quiet() {
                        return self.keep(
                            id,
                            Kept::AgentLive {
                                identity: identity.to_string(),
                            },
                            tidied,
                        );
                    }
                    if self.close_agent(id, start).is_err() {
                        return self.keep(
                            id,
                            Kept::AgentLive {
                                identity: identity.to_string(),
                            },
                            tidied,
                        );
                    }
                }
                self.record_of(id, Some(&identity));
            }
            if withdraws && agent_left {
                drafts = self.drafts_owed(&held, tidied);
            }
            // No stage of a place whose work is over goes on, so its log
            // leaves no run open.
            for stage in &held.stages {
                let open = stage.state.running() || stage.state == StageState::Hibernating;
                if let Some(start) = stage.start.as_ref().filter(|_| open) {
                    self.end_start(id, &start.identity, StartEnds::PlaceOver, None);
                }
            }
            if let Some(words) = drafts {
                let step = DRAFTS.into();
                return self.keep(id, Kept::Teardown { step, words }, tidied);
            }
            // A place whose kind holds a conversation is kept while a
            // process runs its last conversation start's session, or flume
            // cannot read whether one does: a person may be at it, in a
            // pane flume did not make among them
            // (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
            if let Some(start) = last_conversation(&held) {
                let queue = self.queue();
                if let Some(read) = self.live_session(id, &start.program, &start.identity, &queue) {
                    return self.keep(
                        id,
                        Kept::SessionRuns {
                            processes: read.processes,
                            unread: read.unread,
                        },
                        tidied,
                    );
                }
            }
            // A standing role's place is tidied by its checkouts, each read
            // through the place seam, and removed with no teardown.
            if place.standing_role() {
                if let Some(why) = self.checkouts_hold(place, bound.place.as_ref()) {
                    return self.keep(id, why, tidied);
                }
            }
            if let (Over::Landed { .. }, false, Some(newest)) = (&over, base, &newest) {
                if let Some(words) = self.made_since_landing(place, newest) {
                    let step = AFTER_LANDING.into();
                    return self.keep(id, Kept::Teardown { step, words }, tidied);
                }
            }
            // Every hold of the place ends before anything of it is
            // removed, and one that leaves a process keeps the place, so no
            // process of its agents runs on in a place flume removed
            // (every-process-of-a-stages-agent-ends-with-the-agent).
            let left = self.end_holds(id);
            if !left.is_empty() {
                return self.keep(
                    id,
                    Kept::Teardown {
                        step: PROCESSES_LEFT.into(),
                        words: left.join("; "),
                    },
                    tidied,
                );
            }
            // A place read gone, its worktree gone to its repository, is
            // still removed through the place seam, so nothing of it stands
            // at its location. A base place has none.
            let stands = if base || place.standing_role() {
                None
            } else {
                Some(bound.place.read(&at))
            };
            // The merge queue gives a place's outcomes by its worktree, so
            // what it still gives the landed place is confirmed while that
            // stands.
            if let (Over::Landed { .. }, Some(PlaceRead::Live { .. })) = (&over, &stands) {
                if let Some(words) = self.unconfirmed(&held) {
                    let step = STILL_QUEUED.into();
                    return self.keep(id, Kept::Teardown { step, words }, tidied);
                }
            }
            match stands {
                None => {
                    if !self.removal_begins(id, tidied) {
                        return false;
                    }
                    if place.standing_role() {
                        let checkouts = crate::standing_role::checkouts(place);
                        if let Removed::Refused { step, words } =
                            bound.place.remove_checkouts(&place.location, &checkouts)
                        {
                            return self.kept_for(id, Kept::Teardown { step, words }, true, tidied);
                        }
                    }
                }
                Some(PlaceRead::CouldNotRead { reason }) => {
                    return self.keep(id, Kept::Unreadable { reason }, tidied)
                }
                Some(PlaceRead::Live { holds, .. }) if holds.any() => {
                    return self.keep(id, Kept::Holds { holds }, tidied)
                }
                Some(PlaceRead::Live { .. } | PlaceRead::Gone) => {
                    // flume host releases its claim of the worktree before
                    // the place is removed; a refused release keeps no
                    // place, and the answer gives its words
                    // (a-worktree-names-its-one-submitter). What the
                    // place's runs left up and its ports are released by
                    // the teardown that the remove runs, and a failed
                    // release of them keeps the place
                    // (flume-releases-what-the-merge-queue-holds-for-a-place-before-it-removes-it).
                    if !self.removal_begins(id, tidied) {
                        return false;
                    }
                    let release = self.release_worktree(id);
                    let removed = crate::set_up::removed(bound.place.as_ref(), place);
                    if let Removed::Refused { step, words } = removed {
                        return self.kept_for(id, Kept::Teardown { step, words }, true, tidied);
                    }
                    if let Some(words) = release {
                        tidied.worktree_claims_kept.push(WorktreeClaimKept {
                            place: id.clone(),
                            words,
                        });
                    }
                }
            }
            let gone = WorktreeGone { over: over.clone() };
            match self.ask_or_why(id, gone) {
                Ok(Some(())) => {}
                Ok(None) => return false,
                Err(why) => return self.not_removed(id, why, tidied),
            }
        } else if !self.removal_begins(id, tidied) {
            // An earlier removal of it was cut off.
            return false;
        }
        // The place tidied, no watch of its starts is kept
        // (an-agent-lives-until-its-machine-sends-its-exit).
        for start in held.stages.iter().filter_map(|stage| stage.start.as_ref()) {
            self.forget_watch(&start.identity);
        }
        // A standing role's place has no branch: none is removed or kept
        // for it. That of a place that has its tidied name went already, and
        // a later place can stand on one of its name.
        let renamed = id.0 != place.location;
        let goes_on = match dropped_over(&over) && !place.standing_role() && !renamed {
            true => self.launch_goes_on(place),
            false => Ok(false),
        };
        let removed = match (base, &bound.merge_queue) {
            _ if place.standing_role() || renamed => BranchRemoved::Gone,
            // An engine that reads no offers cannot say whose a base place's
            // branch is now, and closing it would take it from its launch.
            (true, _) if goes_on != Ok(false) => BranchRemoved::Refused {
                reason: goes_on
                    .err()
                    .unwrap_or_else(|| "its launch goes on from it at a newer lease".into()),
            },
            (false, _) if goes_on == Ok(true) => {
                match self.history.branch_held(&place.repository, &place.branch) {
                    Ok(None) => BranchRemoved::Gone,
                    Ok(Some(_)) => BranchRemoved::Kept { commits: vec![] },
                    Err(reason) => BranchRemoved::Refused { reason },
                }
            }
            (true, Some(queue)) => {
                match queue.close(&place.repository, &place.branch, &place.base) {
                    BranchClosed::Removed => BranchRemoved::Removed,
                    BranchClosed::Gone => BranchRemoved::Gone,
                    BranchClosed::Kept { reason } => BranchRemoved::Refused { reason },
                }
            }
            (true, None) => BranchRemoved::Refused {
                reason: format!("{} binds no merge queue to close it", place.repository),
            },
            (false, _) => bound.place.remove_branch(
                &place.repository,
                &place.branch,
                &place.base,
                ended_at(&held),
            ),
        };
        self.history.anew();
        // remove-branch's answer, and none for a base place or a standing
        // role's place, whose branch it never judged.
        let judged = !base && !place.standing_role() && !renamed;
        let mut stays = None;
        match removed {
            BranchRemoved::Kept { commits } => {
                if let Err(words) = self.record_kept(place) {
                    return self.removal_stopped(
                        id,
                        format!(
                            "the record of its kept branch {} could not be written: {words}",
                            place.branch
                        ),
                        tidied,
                    );
                }
                tidied.branches_kept.push(BranchKept {
                    place: id.clone(),
                    branch: place.branch.clone(),
                    commits,
                    reason: None,
                })
            }
            BranchRemoved::Refused { reason } if judged => {
                stays = Some(self.branch_stays(&held, &reason));
            }
            BranchRemoved::Refused { reason } => tidied.branches_kept.push(BranchKept {
                place: id.clone(),
                branch: place.branch.clone(),
                commits: vec![],
                reason: Some(reason),
            }),
            BranchRemoved::Removed | BranchRemoved::Gone if judged => self.forget_kept(place),
            BranchRemoved::Removed | BranchRemoved::Gone => {}
        }
        // Each terminal its agents opened in tidies what it made for the
        // place, whatever the configuration names by now
        // (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
        // Those of a place that has its tidied name went already, and a later
        // place's tabs can stand at its location.
        // Nor are they asked again at each later try to remove a branch that
        // git does not delete.
        let tried = matches!(
            &held.phase,
            Phase::Gone {
                stopped: Some(_),
                ..
            }
        );
        let (terminals, unreached) = match renamed || (tried && stays.is_some()) {
            true => (vec![], vec![]),
            false => self.tidy_terminals(&held),
        };
        let answers: Vec<(Option<String>, TerminalTidy)> = terminals
            .iter()
            .map(|(profile, terminal)| (profile.clone(), terminal.tidy(&at)))
            .collect();
        for reason in unreached {
            self.log(&format!(
                "the place {id} was not tidied in a terminal: {reason}"
            ));
        }
        self.hand_batches(Some(id));
        if let Some(why) = stays {
            terminals_tidied(id, answers, tidied);
            return self.stopped_at_branch(id, &held, why, tidied);
        }
        let read = self.store.read(id);
        // A place whose ends stand pending, or that records a member's move
        // whose answer the store does not yet hold, is removed only once
        // the document kept for them stands, so no pending end and no
        // record is left with no document to read it from; the next settle
        // tidies it again (flume-keeps-only-the-live-state-of-its-places,
        // flume-host-does-a-members-move-once-while-its-question-takes-it).
        let kept = read
            .as_ref()
            .map(|read| self.keep_for_ends(&read.state, &over));
        let gone = match kept {
            Some(Err(why)) => return self.removal_stopped(id, why, tidied),
            // The place is kept under the name that it already has.
            Some(Ok(Some(kept))) if kept == *id => true,
            _ => self.let_go_or_say(id, tidied),
        };
        if gone {
            self.forget_worktree(id);
            tidied.removed.push(id.clone());
            terminals_tidied(id, answers, tidied);
        }
        gone
    }

    /// Begins the removal of the place, by its event. False where it does not
    /// begin, as while another act of the place runs: the asker of the tidy
    /// gets the words, and a later settle tries again
    /// (an-act-is-done-only-after-its-event-is-committed).
    fn removal_begins(&self, id: &PlaceId, tidied: &mut Tidied) -> bool {
        match self.go(id, Going::Begins) {
            Ok(()) => true,
            Err(why) => self.not_removed(id, why, tidied),
        }
    }

    /// The removal of the place went no further, for `why`, which its asker
    /// gets.
    fn removal_stopped(&self, id: &PlaceId, why: String, tidied: &mut Tidied) -> bool {
        self.not_removed(id, why.clone(), tidied);
        if let Err(why) = self.go(id, Going::Stopped { why }) {
            self.log(&why);
        }
        false
    }

    /// That the branch of the place stays, for git's words `reason`, cleaned
    /// of secrets (no-tool-repeats-a-secret-or-a-private-name). The paths in
    /// them stay: they name what holds the branch.
    fn branch_stays(&self, held: &HeldState, reason: &str) -> String {
        let known = crate::joined::known(held, &Known::default());
        let lines: Vec<&str> = reason.lines().map(str::trim).collect();
        let reason = without_secrets(&lines.join(" "), &known);
        format!("the branch {} stays: {reason}", held.place.branch)
    }

    /// The removal of the place `held` stopped at its branch, for `why`,
    /// which its status gives until a later settle removes the branch. The
    /// log says it once for each cause.
    fn stopped_at_branch(
        &self,
        id: &PlaceId,
        held: &HeldState,
        why: String,
        tidied: &mut Tidied,
    ) -> bool {
        let said =
            matches!(&held.phase, Phase::Gone { stopped: Some(stopped), .. } if *stopped == why);
        if !said {
            self.log(&format!("the place {id} was not removed: {why}"));
        }
        tidied.kept.push(KeptPlace {
            place: id.clone(),
            why: Kept::Teardown {
                step: ITS_BRANCH.into(),
                words: why.clone(),
            },
        });
        if let Err(why) = self.go(id, Going::Stopped { why }) {
            self.log(&why);
        }
        false
    }

    /// Why the standing role's place `place` is kept, its checkouts read
    /// through the place seam `seam`: one that cannot be read, named; or any
    /// holding a change not committed, a file neither committed nor
    /// ignored, or a lock, its paths given under its checkout's folder. None
    /// where nothing holds them
    /// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
    fn checkouts_hold(&self, place: &PlaceRecord, seam: &dyn Place) -> Option<Kept> {
        let mut held = Holds::default();
        for checkout in &place.checkouts {
            let under = |path: &String| format!("{}/{path}", checkout.folder);
            match seam.read(&checkout.place_ref(&place.location)) {
                PlaceRead::CouldNotRead { reason } => {
                    return Some(Kept::Unreadable {
                        reason: format!("the checkout {}: {reason}", checkout.folder),
                    })
                }
                PlaceRead::Live { holds, .. } => {
                    held.uncommitted.extend(holds.uncommitted.iter().map(under));
                    held.untracked.extend(holds.untracked.iter().map(under));
                    if let Some(lock) = holds.lock {
                        held.lock
                            .get_or_insert(format!("{}: {lock}", checkout.folder));
                    }
                }
                PlaceRead::Gone => {}
            }
        }
        held.any().then_some(Kept::Holds { holds: held })
    }

    /// The words that say what a commit made after the landing holds of the
    /// landed `place`, whose branch's newest submission is `newest`: its branch
    /// stands past the head that landed, and its base lacks a change of it.
    /// None where the branch holds nothing more, and where the merge queue's
    /// record gives no head, since the branch alone is kept then.
    fn made_since_landing(&self, place: &PlaceRecord, newest: &Submission) -> Option<String> {
        let landed = matches!(newest.state, SubmissionState::Landed { .. });
        let offered = newest.head.as_ref()?;
        let head = self.kept_head(place)?;
        (!landed || head != *offered).then(|| {
            format!(
                "the branch {} stands at {head}, made after its landing, and {} lacks its change",
                place.branch, place.base
            )
        })
    }

    /// The head of the branch that flume would keep of the place now, since
    /// it holds a change that its base lacks, as the place seam judges it:
    /// a base place's too, which the merge queue keeps for work that has not
    /// landed. None for a place with no branch of its own, and where its
    /// seams do not bind
    /// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
    pub(crate) fn kept_head(&self, place: &PlaceRecord) -> Option<Revision> {
        let own = !place.standing_role() && !place.branch.is_empty();
        let bound = own.then(|| self.bound(place).ok()).flatten()?;
        bound
            .place
            .unmerged_head(&place.repository, &place.branch, &place.base)
    }

    /// Whether the drive offers the launch of `place` at a newer lease than
    /// the place's own, one that does not read among them, which goes on from
    /// its branch; or why the drive's
    /// offers cannot be read, as a command's engine cannot
    /// (a-launch-granted-again-starts-from-its-base).
    pub(crate) fn launch_goes_on(&self, place: &PlaceRecord) -> Result<bool, String> {
        let state = self.store.place_state(&place.id);
        let Some(lease) = state.and_then(|state| state.lease.clone()) else {
            return Ok(false);
        };
        let drive = self.drive_of(place);
        let unread = drive.unread_offers()?;
        let mut newer = unread.iter();
        if newer.any(|of| of.offers_past(&lease.launch, lease.number)) {
            return Ok(true);
        }
        let Some(offer) = drive.offer_of(&lease.launch)? else {
            return Ok(false);
        };
        self.replaced(drive.as_ref(), &offer, lease.number)
    }

    /// The head of the branch of `place` that a newer lease of its launch, or
    /// a later try of its work, goes on from, as the host's copy holds it.
    pub(crate) fn goes_on_from(&self, place: &PlaceRecord) -> Option<Revision> {
        if !self.launch_goes_on(place).unwrap_or(false) {
            return None;
        }
        if !base_place(&place.kind) {
            return self.history.head(&place.repository, &place.branch);
        }
        let queue = self.bound(place).ok()?.merge_queue?;
        self.base_place_held(place, queue.as_ref()).ok()
    }

    /// The record of the place's branch, kept by remove-branch, written
    /// under its repository and branch at the version read, with the
    /// place's kind and name, the branch's head and the time; or
    /// why it was not written
    /// (one-live-place-for-each-repository-kind-and-name).
    fn record_kept(&self, place: &PlaceRecord) -> Result<(), String> {
        let key = HostKey::Kept {
            repository: place.repository.clone(),
            branch: place.branch.clone(),
        };
        let head = self
            .history
            .head(&place.repository, &place.branch)
            .ok_or_else(|| format!("the head of {} could not be read", place.branch))?;
        let record = HostDocument::Kept(KeptBranch {
            kind: crate::drive::kind_identity(place),
            name: place.name.clone(),
            head,
            kept_at: self.host.now(),
        });
        let at = self.store.read_host_or_why(&key)?;
        let at = at.map(|read| read.version);
        match self.store.write_host_or_why(&key, at, Some(&record))? {
            Written::Written { .. } => Ok(()),
            Written::Moved => Err(format!("{key} moved while it was written")),
        }
    }

    /// The record of the place's branch removed, where one stands, once
    /// remove-branch removed the branch or read it gone. A removal that
    /// does not land is logged and keeps nothing: a launch that names a
    /// head over a branch that does not stand is refused all the same
    /// (one-live-place-for-each-repository-kind-and-name).
    pub(crate) fn forget_kept(&self, place: &PlaceRecord) {
        let key = HostKey::Kept {
            repository: place.repository.clone(),
            branch: place.branch.clone(),
        };
        let removed = self.store.read_host_or_why(&key).and_then(|read| {
            let Some(at) = read.map(|read| read.version) else {
                return Ok(());
            };
            match self.store.write_host_or_why(&key, Some(at), None)? {
                Written::Written { .. } => Ok(()),
                Written::Moved => Err("it moved while it was removed".to_string()),
            }
        });
        if let Err(why) = removed {
            self.log(&format!("{key} was not removed with its branch: {why}"));
        }
    }

    /// Keeps a place whose work is over, naming why
    /// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
    fn keep(&self, id: &PlaceId, why: Kept, tidied: &mut Tidied) -> bool {
        self.kept_for(id, why, false, tidied)
    }

    /// Lets go of the place; false where a store refused it, whose words the
    /// asker of the tidy gets.
    pub(crate) fn let_go_or_say(&self, id: &PlaceId, tidied: &mut Tidied) -> bool {
        match self.let_go_of(id) {
            Ok(()) => true,
            Err(why) => self.not_removed(id, why, tidied),
        }
    }

    /// The place stays because a step of its removal was not recorded, for
    /// `why`, a store's refusal or an act of the place that still runs:
    /// flume's log and the asker of the tidy get the words, and the next
    /// settle goes on from there.
    fn not_removed(&self, id: &PlaceId, why: String, tidied: &mut Tidied) -> bool {
        self.log(&format!("the place {id} was not removed: {why}"));
        tidied.kept.push(KeptPlace {
            place: id.clone(),
            why: Kept::Teardown {
                step: NOT_RECORDED.into(),
                words: why,
            },
        });
        false
    }

    /// The place kept for `why`, `tried` where its remove ran and was
    /// refused for it.
    fn kept_for(&self, id: &PlaceId, why: Kept, tried: bool, tidied: &mut Tidied) -> bool {
        self.ask(
            id,
            TidyKept {
                why: why.clone(),
                tried,
            },
        );
        tidied.kept.push(KeptPlace {
            place: id.clone(),
            why,
        });
        false
    }
}

/// What each terminal closed and kept of the place, told to the asker of the
/// tidy; nothing of one that did neither.
fn terminals_tidied(
    id: &PlaceId,
    answers: Vec<(Option<String>, TerminalTidy)>,
    tidied: &mut Tidied,
) {
    for (profile, terminal) in answers {
        if !terminal.closed.is_empty() || !terminal.kept.is_empty() {
            tidied.terminal.push(TerminalTidied {
                place: id.clone(),
                profile,
                closed: terminal.closed,
                kept: terminal.kept,
            });
        }
    }
}

/// The step of a place's removal that an end of its agents' processes
/// keeps it at, while one left a process.
const PROCESSES_LEFT: &str = "the end of its agents' processes";

/// The step of a landed place's removal that what the merge queue holds of
/// it still keeps it at.
const STILL_QUEUED: &str = "the merge queue's end of it";

/// The step of a landed place's removal that a commit made after its landing
/// keeps it at.
const AFTER_LANDING: &str = "a commit made after its landing";

/// The step of a dropped place's removal that what the merge queue has not
/// withdrawn of it keeps it at.
const WITHDRAWAL: &str = "the withdrawal from the merge queue";

/// The step of a dropped place's removal that a version of its own that
/// still waits in the claim store keeps it at.
const DRAFTS: &str = "the withdrawal of its proposals";

/// The step of a place's removal that git's refusal to delete its branch
/// keeps it at.
const ITS_BRANCH: &str = "the removal of its branch";

/// The step of a place's removal that a store's refusal keeps it at.
const NOT_RECORDED: &str = "flume's record of its removal";

/// The last start of the place's last stage declared a conversation that
/// started, none where its kind holds no conversation or none started.
fn last_conversation(held: &HeldState) -> Option<&StartHeld> {
    held.stages
        .iter()
        .enumerate()
        .filter(|(index, _)| held.declared(*index).talk())
        .filter_map(|(_, stage)| stage.start.as_ref())
        .max_by_key(|start| start.started_at)
}
