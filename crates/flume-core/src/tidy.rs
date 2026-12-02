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
//! its held state and folder go last, its state alone kept apart from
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
use crate::machine::Outcome;
use crate::start::Starts;
use crate::{Answer, BranchKept, Commit, Engine, KeptPlace, TerminalTidied, Tidied, Tidying};
use flume_seams::*;

impl Engine {
    /// Tidies the place, or every place on the host: each whose work is
    /// over is removed or kept naming why, and each whose work is not
    /// over is named so. A tidy of every place is a round, as flume host
    /// runs it: [`Engine::tidy_begun`] alone on the host, then
    /// [`Engine::tidy_in_round`] for each of its places, each in that
    /// place's task, then [`Engine::tidy_answered`] alone on the host.
    pub fn tidy(&self, place: Option<&PlaceId>) -> Answer {
        let Some(id) = place else {
            let (places, mut tidy) = self.tidy_begun();
            let request = self.asked_id();
            for id in &places {
                tidy.add(self.tidy_in_round(id, request.as_deref()));
            }
            return self.tidy_answered(tidy);
        };
        self.settle_attended();
        let mut tidy = Tidied::default();
        if self.held(id).is_none() {
            return Answer::refused(format!("no place {id} stands on this host"));
        }
        // A tidy of a place whose work is not over takes no transition,
        // and commits nothing.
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
        tidy.add(self.tidy_in_round(id, None));
        tidy.removed.retain(|removed| removed == id);
        tidy.kept.retain(|kept| &kept.place == id);
        tidy.branches_kept.retain(|kept| &kept.place == id);
        tidy.tidying.retain(|tidying| &tidying.place == id);
        tidy.terminal.retain(|terminal| &terminal.place == id);
        self.tidy_answered(tidy)
    }

    /// Begins a tidy of every place on the host, alone on the host: each
    /// place a caller attends sent its settle, and each place on the host,
    /// which the round tidies each in its own task.
    pub fn tidy_begun(&self) -> (Vec<PlaceId>, Tidied) {
        self.settle_attended();
        let tidy = Tidied::default();
        let places = self
            .read_every()
            .into_iter()
            .map(|read| read.place.id)
            .collect();
        (places, tidy)
    }

    /// The place's part of a tidy, in its task: settled where its work is
    /// over, so its tidy begins, and named where its work is not over. A
    /// tidy of every place, asked as `request`, commits its `TidyAsked` on
    /// each place whose work is over before anything acts on it, once.
    pub fn tidy_in_round(&self, id: &PlaceId, request: Option<&str>) -> Tidied {
        match self.held(id) {
            Some(held)
                if matches!(
                    held.phase,
                    Phase::Over { .. } | Phase::Gone { .. } | Phase::Tidied { .. }
                ) =>
            {
                if let Some(request) = request.filter(|request| !held.holds_request(request)) {
                    let asked = Commit::of("v1.TidyAsked").with("request", request);
                    if let Err(why) = self.commit_facts(&held, vec![asked]) {
                        self.log(&format!("the tidy of {id} was not asked: {why}"));
                        return Tidied::default();
                    }
                }
                self.settle_place(id)
            }
            Some(_) => Tidied {
                not_over: vec![id.clone()],
                ..Tidied::default()
            },
            None => Tidied::default(),
        }
    }

    /// Ends a tidy, alone on the host where it tidied every place: each
    /// place kept named once, by its last reason; the tidy's report once
    /// each tidy it began has ended, or its answer awaiting the first that
    /// runs, which flume host reads once each has ended.
    pub fn tidy_answered(&self, mut tidy: Tidied) -> Answer {
        let mut kept: Vec<KeptPlace> = vec![];
        for one in tidy.kept.into_iter().rev() {
            if !kept.iter().any(|other| other.place == one.place) {
                kept.insert(0, one);
            }
        }
        tidy.kept = kept;
        // A tidy running beside its place's task gives the answer its
        // report once it has ended; flume host reads it then.
        match self.awaited_tidy(&tidy) {
            Some(answer) => answer,
            None => {
                let first = tidy.tidying[0].clone();
                Answer::Awaiting {
                    place: first.place,
                    effect: first.effect,
                    act: Act::Tidy,
                    until: self.host.now() + crate::READY_BOUND,
                    trace: first.trace,
                    tidy: Some(tidy),
                }
            }
        }
    }

    /// Tidies the place if its work is over: its agent closed first for
    /// the tidy, where it is live and quiet, and kept while it is live and
    /// not; then its tidy begun and handed to the engine's effects, which
    /// run it beside the place's task, its conclusion ending it there. A
    /// tidy that runs is the place's tidy, and no second is begun; a place
    /// is tidied only once no other side effect of it is open, so none is
    /// left with no outcome. Each tidy that has ended adds its report to
    /// `tidied`, and each that runs is named there; true when it changed
    /// something.
    pub(crate) fn tidy_place(&self, id: &PlaceId, tidied: &mut Tidied) -> bool {
        let Some(held) = self.held(id) else {
            return false;
        };
        let over = match &held.phase {
            Phase::Over { over, .. } | Phase::Gone { over, .. } => over.clone(),
            _ => {
                tidied.not_over.push(id.clone());
                return false;
            }
        };
        let trace = held.store_id().map(String::from);
        let running = held.effects.iter().find(|(_, effect)| {
            effect.act == EffectAct::Tidy
                || matches!(
                    &effect.act,
                    EffectAct::Close {
                        serves: CloseFor::Tidy,
                        ..
                    }
                )
        });
        if let Some((key, _)) = running {
            self.tidy_awaited(id, key, trace, tidied);
            return false;
        }
        if !held.effects.is_empty() {
            return false;
        }
        // A base place's fix writes how it ended onto its base place before
        // anything of it is removed, so its end is never lost (203).
        if !self.fix_ended(&held, &over) {
            return false;
        }
        if let (Phase::Over { .. }, Some((_, start))) = (&held.phase, held.live_start()) {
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
                return match self.close_for(id, start, CloseFor::Tidy) {
                    Ok(key) => self.tidy_awaited(id, &key, trace, tidied),
                    Err(_) => {
                        tidied.kept.push(KeptPlace {
                            place: id.clone(),
                            why: Kept::AgentLive {
                                identity: identity.to_string(),
                            },
                        });
                        false
                    }
                };
            }
            self.on_start(id, &identity, |held, index| {
                vec![Commit::of("v1.AgentGone").of_start(held, index)]
            });
        }
        let Some(key) = self.begin(id, EffectAct::Tidy, vec![]) else {
            return false;
        };
        self.tidy_awaited(id, &key, trace, tidied)
    }

    /// Adds to `tidied` the report of the place's tidy that the effect `key`
    /// began, the place's id in flume's store `trace`, where it has ended,
    /// or names it as running; true unless the tidy ended keeping the
    /// place.
    fn tidy_awaited(
        &self,
        id: &PlaceId,
        key: &str,
        trace: Option<String>,
        tidied: &mut Tidied,
    ) -> bool {
        match self.awaited_in(id, key, Act::Tidy, trace.as_deref()) {
            // A tidy changed something where the place left the tables or
            // reads tidied; one that kept it, or whose last step was
            // refused, waits for the next settle.
            Some(Answer::Tidied { tidy }) => {
                tidied.add(tidy);
                self.held(id)
                    .is_none_or(|held| matches!(held.phase, Phase::Tidied { .. }))
            }
            Some(_) => false,
            None => {
                let named = tidied
                    .tidying
                    .iter()
                    .any(|tidying| &tidying.place == id && tidying.effect == key);
                if !named {
                    tidied.tidying.push(Tidying {
                        place: id.clone(),
                        effect: key.to_string(),
                        trace,
                    });
                }
                !named
            }
        }
    }

    /// Runs the tidy `key` of the place `held`, beside its task, committing
    /// nothing: `TidyEnded`, its report. The place is kept, naming why,
    /// while the merge queue cannot be read, an agent of it is live, a
    /// process runs its last conversation's session, its checkouts or its
    /// worktree hold anything or cannot be read, or its teardown fails.
    /// Otherwise its worktree goes through the place seam, or a standing
    /// role's checkouts, its branch through remove-branch's judgement or,
    /// for a base place, the merge queue's close, and each terminal its
    /// agents opened in tidies what it made for it; each step finds what
    /// is already gone.
    pub(crate) fn run_tidy(&self, held: &HeldState, key: &str) -> Outcome {
        let place = &held.place;
        let id = &place.id;
        let kept = |why: Kept| {
            Outcome::of(
                key,
                Commit::of("v1.TidyEnded")
                    .with("removed", false)
                    .with("kept", &why)
                    .with("branches_kept", Vec::<serde_json::Value>::new())
                    .with("terminals_tidied", Vec::<serde_json::Value>::new()),
            )
        };
        let bound = match self.bound(place) {
            Ok(bound) => bound,
            Err(why) => return Outcome::failed(key, why),
        };
        let at = place.place_ref();
        let base = base_place(&place.materials.kind);
        if let Phase::Over { .. } = held.phase {
            if let (true, Some(queue)) = (place.materials.kind.lands, &bound.merge_queue) {
                if let SubmissionRead::CouldNotRead { reason } = crate::submit::on_base(
                    &place.base,
                    queue.read_submission(&place.materials.repository, &place.branch),
                ) {
                    return kept(Kept::Unreadable { reason });
                }
            }
            if let Some((_, start)) = held.live_start() {
                return kept(Kept::AgentLive {
                    identity: start.identity.to_string(),
                });
            }
            // A place whose kind holds a conversation is kept while a
            // process runs its last conversation start's session, or flume
            // cannot read whether one does: a person may be at it, in a
            // pane flume did not make among them (64, 207; core.18).
            if let Some(start) = last_conversation(held) {
                let queue = self.queue();
                if let Some(read) = self.live_session(id, &start.program, &start.identity, &queue) {
                    return kept(Kept::SessionRuns {
                        processes: read.processes,
                        unread: read.unread,
                    });
                }
            }
            // A standing role's place is tidied by its checkouts, each read
            // through the place seam, and removed with no teardown (65,
            // 193; core.18).
            if place.standing_role() {
                if let Some(why) = checkouts_held(place, bound.place.as_ref()) {
                    return kept(why);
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
                    return kept(Kept::Unreadable { reason })
                }
                Some(PlaceRead::Live { holds, .. }) if holds.any() => {
                    return kept(Kept::Holds {
                        holds: holds.into(),
                    })
                }
                _ => {}
            }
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
                return kept(Kept::Teardown { step, words });
            }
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
        let branch = |commits: Vec<Revision>, reason: Option<String>| {
            serde_json::json!({
                "branch": place.branch,
                "commits": commits,
                "reason": reason,
            })
        };
        let branches_kept = match removed {
            BranchRemoved::Kept { commits } => vec![branch(commits, None)],
            BranchRemoved::Refused { reason } => vec![branch(vec![], Some(reason))],
            BranchRemoved::Removed | BranchRemoved::Gone => vec![],
        };
        // Each terminal its agents opened in tidies what it made for the
        // place, whatever the configuration names by now (137, 190).
        let (terminals, unreached) = self.tidy_terminals(held);
        let terminals_tidied: Vec<serde_json::Value> = terminals
            .iter()
            .map(|(profile, terminal)| (profile.clone(), terminal.tidy(&at)))
            .filter(|(_, tidy)| !tidy.closed.is_empty() || !tidy.kept.is_empty())
            .map(|(profile, tidy)| {
                serde_json::json!({
                    "profile": profile,
                    "closed": tidy.closed,
                    "kept": tidy.kept,
                })
            })
            .collect();
        for reason in unreached {
            self.log(&format!(
                "the place {id} was not tidied in a terminal: {reason}"
            ));
        }
        Outcome::of(
            key,
            Commit::of("v1.TidyEnded")
                .with("removed", true)
                .with("branches_kept", branches_kept)
                .with("terminals_tidied", terminals_tidied),
        )
    }

    /// What follows the place's tidy once `TidyEnded` is committed, read
    /// from the place's state: where the tidy removed its worktree and
    /// branch, the place reads gone, leaves its intent, its batches are
    /// handed on, and it is removed from flume's tables, every delivery of
    /// its ends let go of, or kept there tidied while an end of it stands
    /// pending.
    pub(crate) fn tidy_ended(&self, id: &PlaceId, removed: bool) {
        if !removed {
            return;
        }
        let Some(held) = self.held(id) else {
            return;
        };
        let over = match &held.phase {
            Phase::Over { over, .. } | Phase::Gone { over, .. } => over.clone(),
            _ => return,
        };
        // Its worktree and branch gone, the place reads gone until its
        // last step, so a step refused finds it gone at the next settle.
        if let Phase::Over { .. } = held.phase {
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
        self.intent_left(&held.place.intent, id);
        self.hand_batches(Some(id));
        let Some(read) = self.held(id) else {
            return;
        };
        match self.keep_for_ends(&read, &over) {
            Err(why) => self.log(&format!("the place {id} was not removed: {why}")),
            Ok(Some(_)) => {}
            Ok(None) => {
                self.remove_place(id);
            }
        }
    }

    /// Keeps a place whose work is over, naming why (64 to 66, 68, 207).
    pub(crate) fn keep(&self, id: &PlaceId, why: Kept, tidied: &mut Tidied) -> bool {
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

/// The report of the tidy of the place `place` that the `TidyEnded` fact
/// `ended` gives: the place removed, or kept and why; its branch kept; what
/// each terminal closed and kept of what it made for it.
pub(crate) fn report_of(place: &PlaceId, ended: &serde_json::Value) -> Tidied {
    let mut tidied = Tidied::default();
    if ended["removed"] == true {
        tidied.removed.push(place.clone());
    }
    if let Some(why) = ended
        .get("kept")
        .filter(|kept| !kept.is_null())
        .and_then(|kept| {
            let mut kept = serde_json::json!({ "kept": kept });
            flume_seams::forms::event_to_held("v1.TidyEnded", &mut kept);
            serde_json::from_value::<Kept>(kept["kept"].clone()).ok()
        })
    {
        tidied.kept.push(KeptPlace {
            place: place.clone(),
            why,
        });
    }
    for kept in ended["branches_kept"].as_array().into_iter().flatten() {
        tidied.branches_kept.push(BranchKept {
            place: place.clone(),
            branch: kept["branch"].as_str().unwrap_or_default().to_string(),
            commits: serde_json::from_value(kept["commits"].clone()).unwrap_or_default(),
            reason: kept["reason"].as_str().map(String::from),
        });
    }
    for terminal in ended["terminals_tidied"].as_array().into_iter().flatten() {
        tidied.terminal.push(TerminalTidied {
            place: place.clone(),
            profile: terminal["profile"].as_str().map(String::from),
            closed: serde_json::from_value(terminal["closed"].clone()).unwrap_or_default(),
            kept: serde_json::from_value(terminal["kept"].clone()).unwrap_or_default(),
        });
    }
    tidied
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
/// location, with no teardown and no branch.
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
