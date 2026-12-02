//! The tidy (16, 62 to 68): a place whose work is over and whose agent
//! has stopped is removed through its repository's teardown, kept when
//! it holds work or its teardown fails; its branch goes only through
//! remove-branch's judgement, named once when kept; nothing is removed
//! while the merge queue cannot be read; what the terminal made for it
//! is tidied, kept where what flume did not make holds it (137, 138);
//! a place whose kind holds a conversation is kept while a process runs
//! its last conversation start's session (207; core.18); a place read
//! gone is removed all the same, so its location holds nothing of it
//! (62; record 0057);
//! its held state and folder go last, its document alone kept apart from
//! a live place's while an end of it stands pending (43, 62). A base
//! place has no worktree to remove and no teardown to run: its branch is
//! closed into its base by the merge queue, never by the place seam, and
//! one the merge queue keeps is named once with its words (3, 64 to 67,
//! 204, 206; core.18). A standing role's place is tidied by its
//! checkouts: each read through the place seam, one that cannot be read
//! or that holds anything keeping the place whole, named with its paths
//! under the checkout's folder; otherwise every checkout and its location
//! removed with no teardown, and no branch removed or kept for it (62,
//! 65, 193; core.18).

use crate::base::base_place;
use crate::start::Starts;
use crate::{Answer, BranchKept, Commit, Engine, KeptPlace, TerminalTidied, Tidied};
use flume_seams::*;

impl Engine {
    /// Tidies the place, or every place on the host: each whose work is
    /// over is removed or kept naming why, and each whose work is not
    /// over is named so.
    pub fn tidy(&self, place: Option<&PlaceId>) -> Answer {
        let mut tidy = self.settle_attended();
        let targets: Vec<PlaceId> = match place {
            Some(id) => {
                if self.held(id).is_none() && !tidy.removed.contains(id) {
                    return Answer::refused(format!("no place {id} stands on this host"));
                }
                // A tidy of a place whose work is not over takes no
                // transition, and commits nothing.
                let over = self.held(id).is_some_and(|read| {
                    matches!(
                        read.phase,
                        Phase::Over { .. } | Phase::Gone { .. } | Phase::Tidied { .. }
                    )
                });
                if over {
                    if let Err(why) = self.commit_request(id, Commit::of("v1.TidyAsked")) {
                        return Answer::refused(why);
                    }
                }
                vec![id.clone()]
            }
            None => self
                .read_every()
                .into_iter()
                .map(|read| read.place.id)
                .collect(),
        };
        for id in &targets {
            match self.held(id).map(|read| read.phase) {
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
        }
        Answer::Tidied { tidy }
    }

    /// Tidies the place if its work is over; true when it changed
    /// something.
    pub(crate) fn tidy_place(&self, id: &PlaceId, tidied: &mut Tidied) -> bool {
        let Some(read) = self.held(id) else {
            return false;
        };
        let held = read;
        let place = &held.place;
        let over = match &held.phase {
            Phase::Over { over, .. } | Phase::Gone { over, .. } => over.clone(),
            _ => {
                tidied.not_over.push(id.clone());
                return false;
            }
        };
        // A place is tidied only once no other side effect of it is open,
        // so none is left with no outcome: each runs again first, in the
        // place's reaction.
        if held
            .effects
            .values()
            .any(|effect| effect.act != EffectAct::Tidy)
        {
            return false;
        }
        // A base place's fix writes how it ended onto its base place before
        // anything of it is removed, so its end is never lost (203).
        if !self.fix_ended(&held, &over) {
            return false;
        }
        let Ok(bound) = self.bound(place) else {
            return false;
        };
        let at = place.place_ref();
        let base = base_place(&place.materials.kind);
        if let Phase::Over { .. } = held.phase {
            if let (true, Some(queue)) = (place.materials.kind.lands, &bound.merge_queue) {
                if let SubmissionRead::CouldNotRead { reason } = crate::submit::on_base(
                    &place.base,
                    queue.read_submission(&place.materials.repository, &place.branch),
                ) {
                    return self.keep(id, Kept::Unreadable { reason }, tidied);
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
                    if let Err(reason) = self.close_agent(id, start) {
                        self.failed_end(id, &identity, &reason);
                        return self.keep(
                            id,
                            Kept::AgentLive {
                                identity: identity.to_string(),
                            },
                            tidied,
                        );
                    }
                }
                self.on_start(id, &identity, |held, index| {
                    vec![Commit::of("v1.AgentGone").of_start(held, index)]
                });
            }
            // A place whose kind holds a conversation is kept while a
            // process runs its last conversation start's session, or flume
            // cannot read whether one does: a person may be at it, in a
            // pane flume did not make among them (64, 207; core.18).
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
            // through the place seam, and removed with no teardown (65,
            // 193; core.18).
            if place.standing_role() {
                if let Some(why) = checkouts_held(place, bound.place.as_ref()) {
                    return self.keep(id, why, tidied);
                }
            }
            // A place read gone, its worktree gone to its repository, is
            // still removed through the place seam, so nothing of it stands
            // at its location (62; record 0057); a base place has none.
            let read = if base || place.standing_role() {
                None
            } else {
                Some(bound.place.read(&at))
            };
            match read {
                Some(PlaceRead::CouldNotRead { reason }) => {
                    return self.keep(id, Kept::Unreadable { reason }, tidied)
                }
                Some(PlaceRead::Live { holds, .. }) if holds.any() => {
                    return self.keep(
                        id,
                        Kept::Holds {
                            holds: holds.into(),
                        },
                        tidied,
                    )
                }
                _ => {}
            }
            // The tidy, an effect of the place begun before its first step,
            // each step finding what is already gone.
            let Some(key) = self.tidy_effect(id) else {
                return false;
            };
            let removed = if place.standing_role() {
                bound.place.remove_checkouts(
                    &place.materials.location,
                    &crate::standing_role::checkouts(place),
                )
            } else if read.is_some() {
                bound.place.remove(&at)
            } else {
                Removed::Removed
            };
            if let Removed::Refused { step, words } = removed {
                self.fail(id, &key, &words, vec![]);
                return self.keep(id, Kept::Teardown { step, words }, tidied);
            }
            let now = self.host.now();
            self.act_on(id, |_| {
                (
                    (),
                    vec![Commit::of("v1.PlaceGone")
                        .with_over(&over)
                        .with("gone_at", now)],
                )
            });
        }
        // A place read gone takes its first step at its branch, so its tidy
        // begins here, before that step.
        if self.tidy_effect(id).is_none() {
            return false;
        }
        // A standing role's place has no branch: none is removed or kept
        // for it (193; core.5).
        let removed = match (base, &bound.merge_queue) {
            _ if place.standing_role() => BranchRemoved::Gone,
            (true, Some(queue)) => {
                match queue.close(&place.materials.repository, &place.branch, &place.base) {
                    BranchClosed::Removed => BranchRemoved::Removed,
                    BranchClosed::Gone => BranchRemoved::Gone,
                    BranchClosed::Kept { reason } => BranchRemoved::Refused { reason },
                }
            }
            (true, None) => BranchRemoved::Refused {
                reason: format!(
                    "{} binds no merge queue to close it",
                    place.materials.repository
                ),
            },
            (false, _) => {
                bound
                    .place
                    .remove_branch(&place.materials.repository, &place.branch, &place.base)
            }
        };
        match removed {
            BranchRemoved::Kept { commits } => tidied.branches_kept.push(BranchKept {
                place: id.clone(),
                branch: place.branch.clone(),
                commits,
                reason: None,
            }),
            BranchRemoved::Refused { reason } => tidied.branches_kept.push(BranchKept {
                place: id.clone(),
                branch: place.branch.clone(),
                commits: vec![],
                reason: Some(reason),
            }),
            BranchRemoved::Removed | BranchRemoved::Gone => {}
        }
        // Each terminal its agents opened in tidies what it made for the
        // place, whatever the configuration names by now (137, 190).
        let (terminals, unreached) = self.tidy_terminals(&held);
        let answers: Vec<(Option<String>, TerminalTidy)> = terminals
            .iter()
            .map(|(profile, terminal)| (profile.clone(), terminal.tidy(&at)))
            .collect();
        for reason in unreached {
            self.log(&format!(
                "the place {id} was not tidied in a terminal: {reason}"
            ));
        }
        self.intent_left(&place.intent, id);
        self.hand_batches(Some(id));
        let read = self.held(id);
        let Some(key) = self.tidy_effect(id) else {
            return false;
        };
        // A place whose ends stand pending is tidied and kept in flume's
        // tables, removed only once none stands pending, so no pending end
        // is left with no place to read it from.
        let kept = match read
            .as_ref()
            .map(|read| self.keep_for_ends(read, &over, &key))
        {
            Some(Err(why)) => {
                self.log(&format!("the place {id} was not removed: {why}"));
                return false;
            }
            Some(Ok(kept)) => kept,
            None => None,
        };
        // A place tidied with an end pending is kept in flume's tables
        // until none is; any other is removed now.
        let removed = kept.is_some() || self.remove_place(id);
        if removed {
            // The tidy that keeps no place lets go of its ends' deliveries,
            // every one delivered.
            if let (None, Some(read)) = (kept, &read) {
                self.let_go_of(read);
            }
            tidied.removed.push(id.clone());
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
        true
    }

    /// The key of the place's tidy, begun now where none is open.
    fn tidy_effect(&self, id: &PlaceId) -> Option<String> {
        let held = self.held(id)?;
        let open = held
            .effects
            .iter()
            .find(|(_, effect)| effect.act == EffectAct::Tidy)
            .map(|(key, _)| key.clone());
        open.or_else(|| self.begin(id, EffectAct::Tidy, vec![]))
    }

    /// Keeps a place whose work is over, naming why (64 to 66, 68, 207).
    fn keep(&self, id: &PlaceId, why: Kept, tidied: &mut Tidied) -> bool {
        self.act_on(id, |held| match held.phase {
            Phase::Over { .. } => ((), vec![Commit::of("v1.PlaceKept").with("kept", &why)]),
            _ => ((), vec![]),
        });
        tidied.kept.push(KeptPlace {
            place: id.clone(),
            why,
        });
        false
    }
}

/// The last start of the place's last stage declared a conversation that
/// started, none where its kind holds no conversation or none started
/// (64, 109, 207).
fn last_conversation(held: &HeldState) -> Option<&StartHeld> {
    held.stages
        .iter()
        .enumerate()
        .filter(|(index, _)| held.declared(*index).conversation)
        .filter_map(|(_, stage)| stage.start.as_ref())
        .max_by_key(|start| start.started_at)
}

/// Why the standing role's place `place` is kept, its checkouts read
/// through the place seam `seam`: one that cannot be read, named; any
/// holding a change not committed, a file neither committed nor ignored, or
/// a lock, its paths given under its checkout's folder. None where nothing
/// keeps it, so its tidy removes every checkout and what stands at the
/// location, with no teardown and no branch (62, 65, 81, 193; core.18).
fn checkouts_held(place: &PlaceRecord, seam: &dyn Place) -> Option<Kept> {
    let mut held = Holds::default();
    for checkout in &place.checkouts {
        let under = |path: &String| format!("{}/{path}", checkout.folder);
        match seam.read(&checkout.place_ref(&place.materials.location)) {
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
    held.any().then(|| Kept::Holds { holds: held.into() })
}
