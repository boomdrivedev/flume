//! The settle, flume's one mover. It reads every fact of a place again
//! and takes each step that flume's rules then allow, collecting its
//! submission's outcomes first. It is safe to repeat
//! (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may). It runs
//! inside a command of flume's, started by an agent going quiet, by a
//! caller keeping watch over the host, or by any other caller. A terminal
//! or a plugin of one never starts it, and it waits on no merge queue
//! (no-terminal-settles-a-place). A watch's settle settles only the
//! places where something is pending, read from held state alone. So does
//! the settle that an acting command or a wait runs first when no one
//! keeps watch. A settle that names no place and states no bound settles
//! every place (a-settle-reads-only-the-places-where-something-is-pending).
//! Each end that a settle or an act reads is recorded once, as it is
//! written. The settle delivers each end pending for a recipient. Then it
//! wakes each role's address that an end is pending for and that has no
//! run. A role's run is done once its last stage delivers, with no
//! caller's word
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).

use crate::held::read_stall;
use crate::hibernate::hibernation_claimed;
use crate::pending::{pending, waits_on_a_wake};
use crate::{Answer, Engine, Step, Tidied};
use flume_seams::*;
use std::collections::BTreeSet;

/// How many steps one settle of a place takes at most.
const STEPS: usize = 64;

/// How many times a write of the host's watch reads again where its
/// version moved.
const TRIES: usize = 8;

impl Engine {
    /// Settles the place, or, naming none, every place on the host, a
    /// place with nothing pending among them, at a caller's or a person's
    /// asking. A move that a hand made outside flume, of a place that
    /// waits only on its caller, is read here and never by a watch. It
    /// hands on no reading of the host: only a settle of the watch's does.
    pub fn settle(&self, place: Option<&PlaceId>) -> Answer {
        self.settle_begins();
        let places: Vec<PlaceId> = match place {
            Some(id) => vec![id.clone()],
            None => self
                .store
                .read_every()
                .into_iter()
                .map(|read| read.state.place.id)
                .collect(),
        };
        let mut tidy = Tidied::default();
        for id in &places {
            tidy.add(self.settle_place(id));
        }
        if place.is_none() {
            self.settle_host();
        }
        Answer::Settled { places, tidy }
    }

    /// Settles the places where something is pending, as a caller's watch
    /// over the host whose bound is `bound`. First it writes the host's
    /// watch by compare-and-set: when this settle began, its bound and
    /// this command. Then it settles the places where something is
    /// pending, starts the stages waiting for room, reads the person's
    /// sends of notes on what the host's places proposed and launches each
    /// place they owe
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work),
    /// and hands on the host's reading. Last it writes when the settle ended, only when the
    /// watch held is still this settle's
    /// (a-settle-reads-only-the-places-where-something-is-pending). A
    /// caller keeps watch while its newest such settle runs, and until
    /// twice its bound after it ended, or after it began when its command
    /// died with no end. Only that settle renews the watch, and the watch
    /// decides nothing of what the settle does.
    pub fn settle_every(&self, bound: Seconds) -> Answer {
        if bound == 0 {
            return Answer::refused(
                "a watch's bound is a positive duration, and 0 seconds is none",
            );
        }
        self.settle_begins();
        let watched = Watched {
            began: self.host.now(),
            bound,
            by: Some(self.host.command()),
            ended: None,
        };
        self.keep_watch(watched.clone());
        let (places, tidy) = self.settle_pending();
        self.read_sends();
        self.read_host();
        self.end_watch(&watched);
        Answer::Settled { places, tidy }
    }

    /// The repositories where a change in their merge queue can move a
    /// place, each by the repository its places name: those of the live
    /// places whose submission is in flight, and those of the base places.
    /// It reads held state alone and asks no seam. A watch that hears its
    /// merge queue follows these, and no others
    /// (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
    pub fn followed(&self) -> std::collections::BTreeSet<String> {
        self.store
            .read_every()
            .into_iter()
            .filter(|read| crate::pending::moved_by_its_merge_queue(&read.state))
            .map(|read| read.state.place.repository)
            .collect()
    }

    /// Writes the host's watch as `watched`, by compare-and-set, and reads
    /// it again when its version moved. It keeps a watch that began later
    /// and still stands.
    fn keep_watch(&self, watched: Watched) {
        for _ in 0..TRIES {
            let read = self.store.read_host(&HostKey::Watch);
            if let Some(HostVersioned {
                document: HostDocument::Watch(standing),
                ..
            }) = &read
            {
                if standing.began > watched.began {
                    return;
                }
            }
            let at = read.map(|read| read.version);
            if let Written::Written { .. } = self.store.write_host(
                &HostKey::Watch,
                at,
                Some(&HostDocument::Watch(watched.clone())),
            ) {
                return;
            }
        }
        self.log(&format!(
            "the host's watch was not written: its version moved {TRIES} times"
        ));
    }

    /// Writes when the watch's settle `watched` ended, by compare-and-set,
    /// reading it again where its version moved, only where the watch held
    /// still names its `began` and its command: a watch another settle
    /// wrote since is that settle's to end.
    fn end_watch(&self, watched: &Watched) {
        for _ in 0..TRIES {
            let Some(read) = self.store.read_host(&HostKey::Watch) else {
                return;
            };
            let HostDocument::Watch(standing) = read.document else {
                return;
            };
            if standing.began != watched.began || standing.by != watched.by {
                return;
            }
            let ended = Watched {
                ended: Some(self.host.now()),
                ..standing
            };
            if let Written::Written { .. } = self.store.write_host(
                &HostKey::Watch,
                Some(read.version),
                Some(&HostDocument::Watch(ended)),
            ) {
                return;
            }
        }
        self.log(&format!(
            "the end of the host's watch was not written: its version moved {TRIES} times"
        ));
    }

    /// The host's watch as it is held, none where none is held, a host's
    /// state written before among it.
    pub(crate) fn watched(&self) -> Option<Watched> {
        match self.store.read_host(&HostKey::Watch)?.document {
            HostDocument::Watch(watched) => Some(watched),
            _ => None,
        }
    }

    /// The host's watch as status gives it: the bound a caller keeping
    /// watch stated, or none; when its newest settle began; when that
    /// settle ended, none while it runs; and, while flume runs attended
    /// after a watch lapsed, when it lapsed, read from the watch held and
    /// whether the command running its settle lives.
    pub(crate) fn watch_status(
        &self,
    ) -> (HostWatch, Option<Seconds>, Option<Seconds>, Option<Seconds>) {
        let Some(watched) = self.watched() else {
            return (HostWatch::None, None, None, None);
        };
        let alive = |by: &str| self.host.alive(by);
        if watched.kept(self.host.now(), alive) {
            let watch = HostWatch::Bound {
                seconds: watched.bound,
            };
            (watch, Some(watched.began), watched.ended, None)
        } else {
            let lapsed = watched.lapses(alive);
            (HostWatch::None, Some(watched.began), watched.ended, lapsed)
        }
    }

    /// Whether flume runs attended: no caller keeps watch over the host,
    /// none being held or the newest lapsed, twice its bound having
    /// passed since its settle ended, or since it began where the command
    /// running it died with no end. No terminal is read.
    pub fn attended(&self) -> bool {
        !self
            .watched()
            .is_some_and(|watched| watched.kept(self.host.now(), |by| self.host.alive(by)))
    }

    /// Settles the places where something is pending: every document read
    /// once, the host's deliveries once and the clock once, each place
    /// where something is pending settled as [`Engine::settle_place`]
    /// settles it, reading nothing of any other, neither its merge queue,
    /// its terminal nor its agent; then the stages waiting for room the
    /// host now has started, whether or not a place was pending, every
    /// done delivery whose place has no document let go of, and the host's
    /// own steps of [`Engine::settle_host`], which read only the host's
    /// deliveries and the recipients a delivery is pending for; and last
    /// the wake step of each place it did not read whose end stands
    /// pending for a role's address nothing handed it to, which reads the
    /// host's roles and none of the place's seams. Gives the places it
    /// settled and what its tidies did
    /// (a-settle-reads-only-the-places-where-something-is-pending).
    pub(crate) fn settle_pending(&self) -> (Vec<PlaceId>, Tidied) {
        let documents = self.store.read_every();
        let owing = self.owing();
        let now = self.host.now();
        let (mut places, mut unread) = (vec![], vec![]);
        for read in documents {
            if pending(&read.state, &owing, now).is_some() {
                places.push(read.state.place.id);
            } else if waits_on_a_wake(&read.state, &owing) {
                unread.push(read.state.place.id);
            }
        }
        let mut tidy = Tidied::default();
        for id in &places {
            tidy.add(self.settle_place(id));
        }
        self.start_waiting();
        self.settle_host();
        // The wake step of each place not read whose end stands pending
        // for a role's address nothing handed it to, after the host's
        // batches were handed, as a place's settle wakes after it hands.
        for id in &unread {
            self.wake_roles(id);
        }
        (places, tidy)
    }

    /// What a settle of every place, and a settle of the places where
    /// something is pending, does once for the host, after each place's
    /// own steps: each role's address a message is pending for,
    /// handed to it by nothing, woken where its source gives it a run and
    /// none stands; and the batch of every recipient a delivery is pending
    /// for handed at its wait, so a message to a standing agent or a
    /// session no place's settle reaches is handed
    /// (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
    fn settle_host(&self) {
        self.wake_for_messages();
        self.hand_batches(None);
    }

    /// Where no caller keeps watch over the host, every command of
    /// flume's that acts on places settles the places where something is
    /// pending first, whatever terminals it binds, and hands on no reading
    /// of the host. When a caller keeps watch, its settles settle them.
    pub(crate) fn settle_attended(&self) -> Tidied {
        if self.attended() {
            return self.settle_pending().1;
        }
        Tidied::default()
    }

    /// Settles one place, a base place forecast once its steps are taken,
    /// then starts what waits for room on the host, and gives what its
    /// tidy did.
    pub(crate) fn settle_place(&self, id: &PlaceId) -> Tidied {
        let mut tidied = Tidied::default();
        // A statechart place's statechart ticks at most once a settle.
        let mut ticked = false;
        self.hand_batches(Some(id));
        // The record follows what each live start's watch heard, each exit
        // no step still reads among it, before any step reads the record
        // (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
        self.record(id);
        // Where a live start's profile does not build own work, when this
        // settle read its agent waiting, before any step reads its own
        // work.
        self.read_waiting(id);
        // The hold of each start no longer live ends before any step can
        // start a stage, so a start replaced in this settle was ended
        // first, and each hold's end is asked once in the settle
        // (every-process-of-a-stages-agent-ends-with-the-agent).
        let mut asked = BTreeSet::new();
        self.end_live_holds(id, &mut asked);
        // A take on a stop-short's answer whose command ended on this
        // host, or that lapsed, is settled before any step, so an answer
        // it recorded carries its stage on in this settle.
        self.settle_takes(id);
        for _ in 0..STEPS {
            if !self.step(id, &mut tidied, &mut ticked) {
                break;
            }
            // Each step's closes are recorded with the exits they read,
            // and the hold of each start whose exit is written ends at once
            // (every-process-of-a-stages-agent-ends-with-the-agent).
            self.record(id);
            self.end_live_holds(id, &mut asked);
        }
        self.record(id);
        self.end_live_holds(id, &mut asked);
        self.collect_take(id);
        self.forecast_base(id);
        self.stall(id);
        self.hand_batches(Some(id));
        self.wake_roles(id);
        self.show(id);
        self.start_waiting();
        tidied
    }

    /// Reads the move that a live place waits on its caller for, and
    /// records it stalled once its bound has passed under no hold's words
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    /// A base place's wait is read now, from the live places on its branch.
    fn stall(&self, id: &PlaceId) {
        let now = self.host.now();
        let Some(read) = self.store.read(id) else {
            return;
        };
        let on_branch = self.on_branch_count(&read.state);
        self.update(id, |held| {
            if held.phase != Phase::Live {
                return Step::Keep(());
            }
            read_stall(held, now, on_branch, &|held| self.stall_answerer(held));
            Step::Write(())
        });
    }

    /// Whom a stall of the place reaches besides its recipients and the
    /// role its stop-short named, read from the sources as the stall is
    /// recorded: the answerer behind the place's own stream, never a role's
    /// run's own address, so the door's own run's stall reaches no one;
    /// none where no role, or two, stand behind it
    /// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
    fn stall_answerer(&self, held: &HeldState) -> Option<String> {
        match self.host.answerer(&held.place.stream.name)? {
            StreamAnswerer::Stands(by) if held.role.as_ref() != Some(&by.address) => {
                Some(by.address)
            }
            _ => None,
        }
    }

    /// Shows the place's clues where they changed since last shown: its
    /// current stage, a repeating one with its group's place, and that
    /// stage's state, the short form of the place's line, read from its
    /// held state, the change at its head and its agent's asking mark as
    /// `flume status --line` reads them, and the count of the places of
    /// its repository on its base, in the place's terminal. A clue is
    /// display only: one that fails is logged and fails nothing, and
    /// nothing reads one back.
    fn show(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let group = self.current_group(&held);
        let Some(mut clues) = self.clues(&held, None, group.as_ref()) else {
            return;
        };
        clues.base = self.base_count(&held.place);
        clues.line = self.line_of(&held, None).short;
        let place = &held.place;
        let key = format!(
            "{} · {}; {}; {}",
            clues.stage, clues.state, clues.line, clues.base
        );
        if held.shown.as_ref() == Some(&key) {
            return;
        }
        let shown = match self.place_terminal(&held) {
            Ok(terminal) => terminal.show(&place.place_ref(), &clues),
            Err(reason) => Shown::Failed { reason },
        };
        match shown {
            Shown::Failed { reason } => {
                self.log(&format!("the clues of {id} did not show: {reason}"));
            }
            Shown::Shown | Shown::ShowsNone => {
                self.update(id, |held| {
                    held.shown = Some(key.clone());
                    Step::Write(())
                });
            }
        }
    }

    /// One step the place allows; true when it changed something. A
    /// statechart place's sessions are stepped by their indices and its
    /// statechart ticked once, where `ticked` says it has not yet been, in
    /// place of a current stage's step.
    fn step(&self, id: &PlaceId, tidied: &mut Tidied, ticked: &mut bool) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        match &held.phase {
            Phase::Making { by } => return !self.host.alive(by) && self.undo(&held),
            Phase::Over { .. } | Phase::Gone { .. } => return self.tidy_place(id, tidied),
            Phase::Tidied { .. } => return self.settle_tidied(id),
            Phase::Live => {}
        }
        if self.submission(&held) {
            return true;
        }
        if held.chart.is_some() {
            return self.chart_step(id, &held, ticked);
        }
        let Some(index) = held.current else {
            return self.first_start(id, &held);
        };
        // A hibernation claimed on the current start, its agent not yet
        // recorded ended, is carried on before anything else reads the
        // agent.
        if hibernation_claimed(&held) {
            return self.carry_hibernation_on(id);
        }
        let current = held.current;
        match held.stages[index].state {
            StageState::Starting | StageState::Started => self.deliver(id, current),
            StageState::NeverBegun => self.begun_after(id, current),
            StageState::Begun | StageState::Stuck | StageState::Lost => self.read_end(id, current),
            StageState::Delivered | StageState::Finished | StageState::Repeating => {
                self.run_over(id) || self.advance(id)
            }
            StageState::EndedShort => {
                self.found_work(id, current) || self.close_session(id, current)
            }
            // A hibernating stage takes no step and no agent of it is read:
            // it is never stuck, lost or past its limit, and waits on a
            // resume, a message or its caller's act; one that hibernates by
            // the person's round has its round read once
            // (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
            StageState::Hibernating => self.read_round(id, index),
            _ => false,
        }
    }

    /// Starts a live place's first stage that never started, as its launch
    /// would have: its launch's start wrote nothing, because flume's store
    /// refused the start's run or its wait for room, so no stage is current
    /// and the first stands not reached. A hold that names it, or its
    /// waiting on its caller, holds it instead. So the settle after the
    /// store takes commits again reads the start, or the wait, again
    /// (a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start,
    /// flume-confirms-an-outcome-only-once-it-acted-on-it,
    /// an-act-is-done-only-after-its-event-is-committed,
    /// a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
    /// It answers whether it changed the place.
    fn first_start(&self, id: &PlaceId, held: &HeldState) -> bool {
        if held
            .stages
            .first()
            .is_none_or(|first| first.state != StageState::NotReached)
        {
            return false;
        }
        let first = self.update(id, |held| {
            let unstarted = held.phase == Phase::Live
                && held.current.is_none()
                && held
                    .stages
                    .first()
                    .is_some_and(|first| first.state == StageState::NotReached);
            if !unstarted {
                return Step::Keep(None);
            }
            let declared = held.declared(0);
            if held.hold_on(&declared.name).is_some() || declared.waits {
                held.stages[0].state = StageState::OnHold;
                return Step::Write(Some(false));
            }
            Step::Keep(Some(true))
        });
        match first.flatten() {
            Some(true) => !matches!(
                self.start_stage(id, 0, None),
                crate::start::Start::NoPlace | crate::start::Start::Lapsed(_)
            ),
            Some(false) => true,
            None => false,
        }
    }

    /// After a stage delivered and its agent ended, starts the next stage,
    /// unless it waits on its caller's word
    /// (a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows).
    /// After a repetition delivered its group with a task still unticked,
    /// starts the same stage again, waiting for room like any start,
    /// unless a hold names it
    /// (a-repeating-stage-works-one-task-group-at-a-time). The update reads
    /// the current stage again, and nothing starts unless it still stands
    /// delivered, finished or repeating there. A settle beside this one may
    /// have moved the place on since this one read it, with its next stage
    /// refused at its start and current, and the stage after that is not
    /// this settle's to start.
    fn advance(&self, id: &PlaceId) -> bool {
        // The ended stage's agent's exit its watch heard is written first:
        // the next stage starts once it is recorded.
        self.record(id);
        let next = self.update(id, |held| {
            let Some(index) = held.current else {
                return Step::Keep(None);
            };
            let ended = &held.stages[index];
            let ends = matches!(
                ended.state,
                StageState::Delivered | StageState::Finished | StageState::Repeating
            );
            if !ends || ended.start.as_ref().is_some_and(|start| !start.exited()) {
                return Step::Keep(None);
            }
            if ended.state == StageState::Repeating {
                if held.hold_on(&ended.name).is_some() {
                    held.stages[index].state = StageState::OnHold;
                    return Step::Write(None);
                }
                return Step::Keep(Some(index));
            }
            let next = index + 1;
            if next >= held.stages.len() || held.stages[next].state != StageState::NotReached {
                return Step::Keep(None);
            }
            let declared = held.declared(next);
            if held.hold_on(&declared.name).is_some() || declared.waits {
                held.stages[next].state = StageState::OnHold;
                return Step::Write(None);
            }
            Step::Keep(Some(next))
        });
        match next.flatten() {
            // A place past its lease's expiry starts nothing, and this
            // settle takes no further step for it.
            Some(next) => !matches!(
                self.start_stage(id, next, None),
                crate::start::Start::Lapsed(_)
            ),
            None => false,
        }
    }

    /// A role's run whose last stage delivered or finished, its agent
    /// ended, declared done with no caller's word, as its caller's done
    /// would declare it, so the steps after tidy it and the next end
    /// pending for its address wakes another run. A role's run whose kind
    /// lands is submitted as any place's. The update reads the place
    /// again, so a settle beside this one that moved it on is not undone.
    fn run_over(&self, id: &PlaceId) -> bool {
        self.record(id);
        self.update(id, |held| {
            let last = held.stages.len().checked_sub(1);
            let delivered = last
                .filter(|last| held.current == Some(*last))
                .is_some_and(|last| {
                    let stage = &held.stages[last];
                    matches!(stage.state, StageState::Delivered | StageState::Finished)
                        && !stage.start.as_ref().is_some_and(|start| !start.exited())
                });
            if held.role.is_none()
                || held.place.kind.lands
                || held.phase != Phase::Live
                || !delivered
            {
                return Step::Keep(false);
            }
            // The run's end is committed before the write that makes it
            // over; where the store refuses it, the run stays live, and the
            // next settle reads it again.
            if self.commit_end(held, "done", None).is_err() {
                return Step::Keep(false);
            }
            held.phase = Phase::Over {
                over: Over::Done,
                kept: None,
            };
            Step::Write(true)
        })
        .unwrap_or(false)
    }

    /// A place whose launching command is gone while it was made: what
    /// was made is removed, so nothing of it is left. A base place's
    /// branch is closed by the merge queue into its base, where its open
    /// made it, and nothing is asked of the place seam. A standing role's
    /// checkouts made so far, and what stands at its location, are removed
    /// by the place seam with no teardown, and no branch is removed. The
    /// launch's end, `refused`, is committed before anything is removed,
    /// so no launch leaves a place the store reads as live. When the store
    /// refuses the end, nothing is removed, and the next settle tries
    /// again (a-launch-makes-one-place-whole-or-leaves-nothing).
    fn undo(&self, held: &HeldState) -> bool {
        let place = &held.place;
        let Ok(bound) = self.bound(place) else {
            return false;
        };
        if let Err(why) = self.commit_end(held, "refused", None) {
            self.log(&format!(
                "the launch of {}, whose command died, was not undone: {why}",
                place.id
            ));
            return false;
        }
        if place.standing_role() {
            let checkouts = crate::standing_role::checkouts(place);
            if let Removed::Refused { step, words } =
                bound.place.remove_checkouts(&place.location, &checkouts)
            {
                self.log(&format!(
                    "the checkouts of {}, whose wake died, were kept at {step}: {words}",
                    place.id
                ));
                return false;
            }
            return self.remove_held(&place.id);
        }
        if crate::base::base_place(&place.kind) {
            if let Some(queue) = &bound.merge_queue {
                if let BranchClosed::Kept { reason } =
                    queue.close(&place.repository, &place.branch, &place.base)
                {
                    self.log(&format!(
                        "the branch {} of {}, whose launch died, was kept: {reason}",
                        place.branch, place.id
                    ));
                }
            }
            return self.remove_held(&place.id);
        }
        let at = place.place_ref();
        if let PlaceRead::Live { .. } = bound.place.read(&at) {
            // The claim flume host may have taken of the worktree is
            // released before it is removed (a-worktree-names-its-one-submitter).
            if let Some(words) = self.release_worktree(&place.id) {
                self.log(&format!(
                    "the claim of {}, whose launch died, was not released: {words}",
                    place.id
                ));
            }
            if let Removed::Refused { .. } = bound.place.remove(&at) {
                return false;
            }
        }
        self.forget_worktree(&place.id);
        bound
            .place
            .remove_branch(&place.repository, &place.branch, &place.base);
        self.remove_held(&place.id)
    }
}

#[cfg(test)]
mod tests {
    use crate::telemetry::tests::{World, REPOSITORY};
    use crate::Step;
    use flume_seams::*;

    /// The place `fix--<name>` launched and settled until its stage began,
    /// its id and its start as held.
    fn begun(world: &World, name: &str) -> (PlaceId, StartHeld) {
        let id = world.launch(name);
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).expect("the place");
        assert_eq!(held.stages[0].state, StageState::Begun, "{held:?}");
        (id, held.stages[0].start.clone().expect("its start"))
    }

    fn start_of(world: &World, id: &PlaceId) -> (StageState, StartHeld) {
        let held = world.store.held(id).expect("the place");
        (
            held.stages[0].state,
            held.stages[0].start.clone().expect("its start"),
        )
    }

    fn running(world: &World) -> u32 {
        world.engine().queue().running
    }

    #[test]
    fn settle_writes_a_living_agents_observation_once() {
        let world = World::new();
        let (id, _) = begun(&world, "one");
        let (_, start) = start_of(&world, &id);
        let written = start.observed.clone().expect("an observation written");
        assert_eq!(written.observation, Observation::lives());
        world.host.advance(60);
        world.engine().settle(Some(&id));
        assert_eq!(
            start_of(&world, &id).1.observed,
            Some(written),
            "no write where only its time would differ"
        );
    }

    #[test]
    fn settle_reads_a_begun_start_lost_at_its_exit_and_frees_its_room() {
        let world = World::new();
        let (id, start) = begun(&world, "one");
        assert_eq!(running(&world), 1);
        world.terminal.kill(&start.identity);
        world.engine().settle(Some(&id));
        let (state, start) = start_of(&world, &id);
        assert_eq!(state, StageState::Lost);
        assert!(start.exited(), "{:?}", start.observed);
        assert_eq!(running(&world), 0, "its room free");
    }

    #[test]
    fn settle_closes_a_coming_up_start_whose_opening_ended_never_begun() {
        let world = World::new();
        let (id, begun_start) = begun(&world, "one");
        world.agent.set_started(&begun_start.identity, Reading::No);
        world.engine().update(&id, |held| {
            held.stages[0].state = StageState::Starting;
            if let Some(start) = held.stages[0].start.as_mut() {
                start.named = false;
                start.observed = None;
                start.opening = Some("a command that ended".into());
                start.prompt = Prompt {
                    text: start.prompt.text.clone(),
                    ..Prompt::default()
                };
                start.begun_at = None;
            }
            Step::Write(())
        });
        world.engine().settle(Some(&id));
        let (state, start) = start_of(&world, &id);
        assert_eq!(state, StageState::NeverBegun);
        assert_eq!(
            start.observed.map(|observed| observed.observation),
            Some(Observation::Exited {
                exit: Exit::NeverOpened
            })
        );
        assert_eq!(running(&world), 0);
    }

    #[test]
    fn settle_frees_a_delivered_starts_room_once_its_exit_is_heard() {
        let world = World::new();
        let (id, start) = begun(&world, "one");
        world.terminal.hold_exit(&start.identity);
        world.git.commit(REPOSITORY, "fix/one", &["fix.rs"]);
        world.engine().settle(Some(&id));
        let (state, held) = start_of(&world, &id);
        assert_eq!(state, StageState::Delivered);
        assert!(!held.exited(), "closed while its agent's exit is held back");
        assert_eq!(running(&world), 1, "it holds room until its exit");
        world
            .terminal
            .send_exit(&start.identity, Exit::Code { code: 0 });
        world.engine().settle(Some(&id));
        // Its exit recorded, the place lands and goes with nothing live.
        assert!(
            world
                .store
                .held(&id)
                .is_none_or(|held| held.stages[0].start.as_ref().is_some_and(StartHeld::exited)),
            "its exit recorded"
        );
        assert_eq!(running(&world), 0, "its room free at its exit");
    }

    #[test]
    fn settle_lets_a_kept_open_agent_go_at_its_exit() {
        let world = World::new();
        let (id, start) = begun(&world, "one");
        let answer = world.engine().needs(
            &start.identity.to_string(),
            &start.secret.0,
            "which way?",
            StopKind::NeedsAnswer,
        );
        assert!(answer.refusal().is_none(), "{answer:?}");
        world.engine().settle(Some(&id));
        assert_eq!(start_of(&world, &id).0, StageState::EndedShort);
        world.terminal.kill(&start.identity);
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).expect("the place");
        let closed = held.stages[0]
            .end
            .as_ref()
            .and_then(|end| end.closed)
            .expect("let go");
        assert_eq!(closed.by, ClosedBy::AgentEnded);
        assert!(held.stages[0].start.as_ref().is_some_and(StartHeld::exited));
        assert_eq!(running(&world), 0);
    }
}
