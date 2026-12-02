//! The settle, flume's one mover (46, 119 to 122): it reads every fact of
//! a place again and takes each step Part A then allows, collecting its
//! submission's outcomes first, safe to repeat (74, 133). It runs inside
//! a command of flume's, started by an agent going quiet, by a caller
//! keeping watch over the host, or by any other caller, never by a
//! terminal or a plugin of one, and waits on no merge queue (120, 122,
//! 208, core.13). A watch's settle, and the settle an acting command or a
//! wait runs first where none keeps watch, settle only the places where
//! something is pending, read from held state alone; a settle naming no
//! place and stating no bound settles every place (225; core.62). Each end it or an act reads is recorded once as it is
//! written, and the settle delivers each end pending for a recipient,
//! then wakes each role's address one stands pending for with no run;
//! a role's run is done once its last stage delivers, with no caller's
//! word (43, 114, 132, 193; core.25, core.28).

use crate::held::stall_facts;
use crate::hibernate::hibernation_claimed;
use crate::pending::{pending, waits_on_a_wake};
use crate::{Answer, Commit, Engine, Tidied};
use flume_seams::*;
use std::sync::{Arc, Mutex};

/// How many steps one settle of a place takes at most.
const STEPS: usize = 64;

/// How many times a write of the host's watch reads again where its
/// version moved.
const TRIES: usize = 8;

/// A round of settles over the host: the places it settles, each in its own
/// task, the places it reads for a wake alone, and the watch it keeps,
/// where it is a watch's.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Round {
    pub places: Vec<PlaceId>,
    unread: Vec<PlaceId>,
    watched: Option<Watched>,
}

impl Engine {
    /// Settles the place, or, naming none, every place on the host, a
    /// place with nothing pending among them, at a caller's or a person's
    /// asking; a move a hand made outside flume of a place that waits only
    /// on its caller is read here, and never by a watch. No reading of the
    /// host is handed on, which goes at a settle of the watch's alone (63,
    /// 121, 220, 225).
    pub fn settle(&self, place: Option<&PlaceId>) -> Answer {
        if let Some(id) = place {
            let tidy = self.settle_place(id);
            return Answer::Settled {
                places: vec![id.clone()],
                tidy,
            };
        }
        self.round(None)
    }

    /// Settles the places where something is pending as a caller's watch
    /// over the host, whose bound is `bound`: the host's watch written
    /// first, when this settle began, its bound and this command, by
    /// compare-and-set; then the places where something is pending settled
    /// and the stages waiting for room started, and the host's reading
    /// handed on; and when the settle ended written last, only where the
    /// watch held is still this settle's. A caller keeps watch while its
    /// newest such settle runs and until twice its bound after it ended, or
    /// after it began where its command died with no end; the watch is
    /// renewed by that settle alone and decides nothing of what it does.
    pub fn settle_every(&self, bound: Seconds) -> Answer {
        self.round(Some(bound))
    }

    /// A round of settles over the host, as [`Engine::round_begun`],
    /// [`Engine::settle_in_round`] and [`Engine::round_ended`] make it,
    /// in one thread: a watch's where `bound` gives its bound, else a
    /// settle of every place.
    fn round(&self, bound: Option<Seconds>) -> Answer {
        let round = match self.round_begun(bound) {
            Ok(round) => round,
            Err(refused) => return *refused,
        };
        let mut tidy = Tidied::default();
        for id in &round.places {
            tidy.add(self.settle_in_round(id));
        }
        self.round_ended(&round, tidy)
    }

    /// Begins a round of settles over the host: a watch's, whose bound is
    /// `bound`, its watch written first, over the places where something is
    /// pending; else a settle of every place. The places it settles, each
    /// in its own task, and what it does once for the host after them;
    /// refused where the bound is 0.
    pub fn round_begun(&self, bound: Option<Seconds>) -> Result<Round, Box<Answer>> {
        let Some(bound) = bound else {
            return Ok(Round {
                places: self
                    .read_every()
                    .into_iter()
                    .map(|read| read.place.id)
                    .collect(),
                unread: vec![],
                watched: None,
            });
        };
        if bound == 0 {
            return Err(Box::new(Answer::refused(
                "a watch's bound is a positive duration, and 0 seconds is none",
            )));
        }
        let watched = Watched {
            began: self.host.now(),
            bound,
            by: Some(self.host.command()),
            ended: None,
        };
        self.keep_watch(watched.clone());
        let every = self.read_every();
        let owing = self.owing();
        let now = self.host.now();
        let (mut places, mut unread) = (vec![], vec![]);
        for read in every {
            if pending(&read, &owing, now).is_some() {
                places.push(read.place.id);
            } else if waits_on_a_wake(&read, &owing) {
                unread.push(read.place.id);
            }
        }
        Ok(Round {
            places,
            unread,
            watched: Some(watched),
        })
    }

    /// The settle of the place `id` in a round, run in the place's own
    /// task.
    pub fn settle_in_round(&self, id: &PlaceId) -> Tidied {
        self.settle_place(id)
    }

    /// Ends the round `round`, whose places' settles tidied `tidy`: what a
    /// round does once for the host after its places, and, for a watch, the
    /// stages waiting for room started first and then the wake step of each
    /// place it did not read whose end stands pending for a role's address
    /// nothing handed it to, the host's reading handed on and the watch's
    /// end written.
    pub fn round_ended(&self, round: &Round, tidy: Tidied) -> Answer {
        let Some(watched) = &round.watched else {
            self.settle_host();
            return Answer::Settled {
                places: round.places.clone(),
                tidy,
            };
        };
        self.start_waiting();
        self.let_go_of_the_gone();
        self.settle_host();
        self.wake_each(&round.unread);
        self.read_host();
        self.end_watch(watched);
        Answer::Settled {
            places: round.places.clone(),
            tidy,
        }
    }

    /// The repositories a change in their merge queue can move a place
    /// of, each by the repository its places name: those of the live
    /// places whose submission is in flight and of the base places, read
    /// from held state alone, asking no seam (124, 203, 225; core.62). A
    /// watch that hears its merge queue follows these, and no other
    /// (record 0082; core.13).
    pub fn followed(&self) -> std::collections::BTreeSet<String> {
        self.read_every()
            .into_iter()
            .filter(crate::pending::moved_by_its_merge_queue)
            .map(|read| read.place.materials.repository.clone())
            .collect()
    }

    /// Writes the host's watch as `watched`, by compare-and-set, reading
    /// it again where its version moved; a watch that began later and
    /// stands is kept (73, 153, 208).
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
    /// wrote since is that settle's to end (208; core.16).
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
    /// state written before among it (153, 208).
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
    /// whether the command running its settle lives (56, 76, 119, 208).
    pub(crate) fn watch_status(
        &self,
    ) -> (Watch, Option<Seconds>, Option<Seconds>, Option<Seconds>) {
        let Some(watched) = self.watched() else {
            return (Watch::None, None, None, None);
        };
        let alive = |by: &str| self.host.alive(by);
        if watched.kept(self.host.now(), alive) {
            let watch = Watch::Bound {
                seconds: watched.bound,
            };
            (watch, Some(watched.began), watched.ended, None)
        } else {
            let lapsed = watched.lapses(alive);
            (Watch::None, Some(watched.began), watched.ended, lapsed)
        }
    }

    /// Whether flume runs attended: no caller keeps watch over the host,
    /// none being held or the newest lapsed, twice its bound having
    /// passed since its settle ended, or since it began where the command
    /// running it died with no end. No terminal is read (76, 119, 208).
    pub fn attended(&self) -> bool {
        !self
            .watched()
            .is_some_and(|watched| watched.kept(self.host.now(), |by| self.host.alive(by)))
    }

    /// Settles the places where something is pending: every place's state
    /// read once, the host's deliveries once and the clock once, each place
    /// where something is pending settled as [`Engine::settle_place`]
    /// settles it, reading nothing of any other, neither its merge queue,
    /// its terminal nor its agent; then the stages waiting for room the
    /// host now has started, whether or not a place was pending, every
    /// done delivery whose place has no state let go of, and the host's
    /// own steps of [`Engine::settle_host`], which read only the host's
    /// deliveries and the recipients a delivery is pending for; and last
    /// the wake step of each place it did not read whose end stands
    /// pending for a role's address nothing handed it to, which reads the
    /// host's roles and none of the place's seams. Gives the places it
    /// settled and what its tidies did (43, 62, 70, 119, 132, 208, 214,
    /// 225; core.62).
    pub(crate) fn settle_pending(&self) -> (Vec<PlaceId>, Tidied) {
        let every = self.read_every();
        let owing = self.owing();
        let now = self.host.now();
        let (mut places, mut unread) = (vec![], vec![]);
        for read in every {
            if pending(&read, &owing, now).is_some() {
                places.push(read.place.id);
            } else if waits_on_a_wake(&read, &owing) {
                unread.push(read.place.id);
            }
        }
        // Each place settles in its own task, where flume host runs one,
        // and what its tidy did is gathered where it settles here.
        let tidy = Arc::new(Mutex::new(Tidied::default()));
        for id in &places {
            let (at, gathered) = (id.clone(), tidy.clone());
            self.in_its_task(id, move |engine: &Engine| {
                let tidied = engine.settle_place(&at);
                crate::lock(&gathered).add(tidied);
            });
        }
        self.start_waiting();
        self.let_go_of_the_gone();
        self.settle_host();
        // The wake step of each place not read whose end stands pending
        // for a role's address nothing handed it to, after the host's
        // batches were handed, as a place's settle wakes after it hands,
        // each in its own task.
        self.wake_each(&unread);
        let tidy = std::mem::take(&mut *crate::lock(&tidy));
        (places, tidy)
    }

    /// The wake step of each of `places`, in the place's own task.
    fn wake_each(&self, places: &[PlaceId]) {
        for id in places {
            let at = id.clone();
            self.in_its_task(id, move |engine: &Engine| engine.wake_roles(&at));
        }
    }

    /// What a settle of every place, and a settle of the places where
    /// something is pending, does once for the host, after each place's
    /// own steps: each message its reader confirmed let go of, its
    /// known name kept; each role's address a message is pending for,
    /// handed to it by nothing, woken where its source gives it a run and
    /// none stands; and the batch of every recipient a delivery is pending
    /// for handed at its wait, so a message to a standing agent or a
    /// session no place's settle reaches is handed (43, 132, 214; weir
    /// 107).
    fn settle_host(&self) {
        self.let_go_where(crate::message::is_message_key, "its reader confirmed it");
        self.wake_for_messages();
        self.hand_batches(None);
    }

    /// Where no caller keeps watch over the host, every command of
    /// flume's that acts on places settles the places where something is
    /// pending first, whatever terminals it binds, handing on no reading
    /// of the host (119, 190, 208, 220, 225, I8); where one keeps watch
    /// its settles settle them.
    pub(crate) fn settle_attended(&self) -> Tidied {
        if self.attended() {
            return self.aside(|| self.settle_pending().1);
        }
        Tidied::default()
    }

    /// Settles one place, a base place forecast once its steps are taken,
    /// then starts what waits for room on the host (46, 70, 203), and
    /// gives what its tidy did.
    pub(crate) fn settle_place(&self, id: &PlaceId) -> Tidied {
        let mut tidied = Tidied::default();
        // A statechart place's statechart ticks at most once a settle
        // (176).
        let mut ticked = false;
        self.hand_batches(Some(id));
        for _ in 0..STEPS {
            if !self.step(id, &mut tidied, &mut ticked) {
                break;
            }
        }
        self.forecast_base(id);
        self.stall(id);
        self.hand_batches(Some(id));
        self.wake_roles(id);
        self.show(id);
        self.start_waiting_from(Some(id), true);
        tidied
    }

    /// Reads the move a live place waits on its caller for, and records
    /// it stalled once its bound has passed under no hold's words (130);
    /// a base place's from the live places on its branch, read now (203).
    fn stall(&self, id: &PlaceId) {
        let now = self.host.now();
        let Some(read) = self.held(id) else {
            return;
        };
        let on_branch = self.on_branch_count(&read);
        self.act_on(id, |held| {
            if held.phase != Phase::Live {
                return ((), vec![]);
            }
            let facts = stall_facts(held, now, on_branch, &|held| self.stall_answerer(held));
            ((), facts)
        });
    }

    /// Whom a stall of the place reaches besides its recipients and the
    /// role its stop-short named, read from the sources as the stall is
    /// recorded: the answerer behind the place's own stream, never a role's
    /// run's own address, so the door's own run's stall reaches no one;
    /// none where no role, or two, stand behind it (130, 132, 193; design
    /// 2, 6).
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
    /// `flume status --line` reads them (57, 142), and the count of the
    /// places of its repository on its base, in the place's terminal
    /// (190). A clue is display only: one that fails is logged and fails
    /// nothing, and nothing reads one back (139).
    fn show(&self, id: &PlaceId) {
        let Some(held) = self.held(id) else {
            return;
        };
        let Some((_, key)) = self.clues_now(&held) else {
            return;
        };
        // A show open runs on, and the settle after its conclusion reads
        // what it showed.
        let open = held
            .effects
            .values()
            .any(|effect| effect.act == EffectAct::Show);
        if open || held.shown.as_ref() == Some(&key) {
            return;
        }
        let shown = self.effect(id, EffectAct::Show);
        if let Err(reason) = shown {
            self.log(&format!("the clues of {id} did not show: {reason}"));
        }
    }

    /// The place's clues as they stand now, and the key that names them.
    fn clues_now(&self, held: &HeldState) -> Option<(Clues, String)> {
        let group = self.current_group(held);
        let mut clues = self.clues(held, None, group.as_ref())?;
        clues.base = self.base_count(&held.place);
        clues.line = self.line_of(held, None).short;
        let key = format!(
            "{} · {}; {}; {}",
            clues.stage, clues.state, clues.line, clues.base
        );
        Some((clues, key))
    }

    /// The effect `effect`, the place's clues shown in its terminal as
    /// they stand now: its outcome, the clues' key shown, the terminal's
    /// failure logged. Run again after a restart, it shows the clues
    /// again.
    pub(crate) fn run_show(&self, held: &HeldState, effect: &str) -> crate::machine::Outcome {
        let Some((clues, key)) = self.clues_now(held) else {
            return crate::machine::Outcome::failed(
                effect,
                format!("the place {} has no clues to show", held.place.id),
            );
        };
        let shown = match self.place_terminal(held) {
            Ok(terminal) => terminal.show(&held.place.place_ref(), &clues),
            Err(reason) => Shown::Failed { reason },
        };
        // A clue is display only: one that fails is logged, fails nothing,
        // and is shown again once the clues change, never at once.
        if let Shown::Failed { reason } = shown {
            self.log(&format!(
                "the clues of {} did not show: {reason}",
                held.place.id
            ));
        }
        crate::machine::Outcome::of(effect, Commit::of("v1.CluesShown").with("key", &key))
    }

    /// One step the place allows; true when it changed something. A
    /// statechart place's sessions are stepped by their indices and its
    /// statechart ticked once, where `ticked` says it has not yet been, in
    /// place of a current stage's step (175, 176).
    fn step(&self, id: &PlaceId, tidied: &mut Tidied, ticked: &mut bool) -> bool {
        let Some(read) = self.held(id) else {
            return false;
        };
        let held = read;
        // A place whose removal is begun takes no step: its removal runs on.
        if held
            .effects
            .values()
            .any(|effect| matches!(effect.act, EffectAct::Remove { .. }))
        {
            return false;
        }
        match &held.phase {
            // A make, a branch's open or an undo's close begun runs again,
            // in the place's reaction, after a restart; only a launch whose
            // command died before any began is undone.
            Phase::Making { .. } if making(&held) => return false,
            Phase::Making { .. }
                if self.reacting.load(std::sync::atomic::Ordering::SeqCst)
                    && self.removal_failed(&held) =>
            {
                return false
            }
            Phase::Making { by } => return !self.host.alive(by) && self.undo(&held),
            // A place its last tidy kept, or left gone where the store
            // refused its last step, is tidied again by a round of settles,
            // never by the reaction to its own tidy's end, which would tidy
            // it again at once.
            Phase::Over { kept: Some(_), .. } | Phase::Gone { .. }
                if self.reacting.load(std::sync::atomic::Ordering::SeqCst) =>
            {
                return false
            }
            Phase::Over { .. } | Phase::Gone { .. } => return self.tidy_place(id, tidied),
            Phase::Tidied { .. } => return self.settle_tidied(id),
            Phase::Live => {}
        }
        // A place whose readiness an act began beside its task takes no
        // step until its conclusion goes on with what follows it.
        if held
            .effects
            .values()
            .any(|effect| matches!(effect.act, EffectAct::Ready { then: Some(_) }))
        {
            return false;
        }
        // A stage an outcome sent the work back to starts once its confirm
        // ended.
        if self.start_sent_back(id) {
            return true;
        }
        // An outcome the merge queue decided at once for the last submit,
        // which a restart left unacted on.
        if held.submission.decided.is_some() && self.decided_outcome(id) {
            return true;
        }
        if self.submission(&held) {
            return true;
        }
        if held.chart.is_some() {
            return self.chart_step(id, &held, ticked);
        }
        let Some(index) = held.current else {
            return false;
        };
        // A hibernation claimed on the current start, its agent not yet
        // recorded ended, is carried on before anything else reads the
        // agent (212).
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
            // resume, a message or its caller's act (44, 45, 118, 212).
            StageState::Hibernating => false,
            _ => false,
        }
    }

    /// After a stage delivered and its agent ended, starts the next stage
    /// unless it waits on its caller's word (40, 47); after a repetition
    /// delivered its group with a task still unticked, starts the same
    /// stage again, waiting for room like any start, unless a hold names
    /// it (70, 140; core.26). The current stage is read again in the
    /// update, and nothing starts unless it still stands delivered,
    /// finished or repeating there: a settle beside this one may have
    /// moved the place on since this one read it, its next stage refused
    /// at its start and current, and the stage after that is not this
    /// settle's to start (75).
    fn advance(&self, id: &PlaceId) -> bool {
        let next = self.act_on(id, |held| {
            let Some(index) = held.current else {
                return (None, vec![]);
            };
            let ended = &held.stages[index];
            let ends = matches!(
                ended.state,
                StageState::Delivered | StageState::Finished | StageState::Repeating
            );
            if !ends || ended.start.as_ref().is_some_and(|start| start.live) {
                return (None, vec![]);
            }
            if ended.state == StageState::Repeating {
                if held.hold_on(&ended.name).is_some() {
                    return (
                        None,
                        vec![Commit::of("v1.StageOnHold").of_stage(held, index)],
                    );
                }
                return (Some(index), vec![]);
            }
            let next = index + 1;
            if next >= held.stages.len() || held.stages[next].state != StageState::NotReached {
                return (None, vec![]);
            }
            let declared = held.declared(next);
            if held.hold_on(&declared.name).is_some() || declared.waits {
                return (
                    None,
                    vec![Commit::of("v1.StageOnHold").of_stage(held, next)],
                );
            }
            (Some(next), vec![])
        });
        match next.flatten() {
            Some(next) => {
                self.start_stage(id, next, None);
                true
            }
            None => false,
        }
    }

    /// A role's run whose last stage delivered or finished, its agent
    /// ended, declared done with no caller's word, as its caller's done
    /// would declare it, so the steps after tidy it and the next end
    /// pending for its address wakes another run; a role's run whose kind
    /// lands is submitted as any place's (114, 132, 193; design 2). The
    /// place is read again in the update, so a settle beside this one
    /// that moved it on is not undone (75).
    fn run_over(&self, id: &PlaceId) -> bool {
        self.act_on(id, |held| {
            let last = held.stages.len().checked_sub(1);
            let delivered = last
                .filter(|last| held.current == Some(*last))
                .is_some_and(|last| {
                    let stage = &held.stages[last];
                    matches!(stage.state, StageState::Delivered | StageState::Finished)
                        && !stage.start.as_ref().is_some_and(|start| start.live)
                });
            if held.role.is_none()
                || held.place.materials.kind.lands
                || held.phase != Phase::Live
                || !delivered
            {
                return (false, vec![]);
            }
            (true, vec![Commit::of("v1.WorkOver").with_over(&Over::Done)])
        })
        .unwrap_or(false)
    }

    /// A place whose launching command is gone while it was made: what
    /// was made is removed, so nothing of it is left; a base place's
    /// branch closed by the merge queue into its base, where its open
    /// made it, and nothing asked of the place seam; a standing role's
    /// checkouts made so far, and what stands at its location, removed by
    /// the place seam with no teardown, and no branch (2, 76, 193, 206).
    /// Each removal runs beside the place's task, begun with its event and
    /// ended with `PlaceRemoved`.
    fn undo(&self, held: &HeldState) -> bool {
        let place = &held.place;
        if crate::base::base_place(&place.materials.kind) && !place.standing_role() {
            let Ok(bound) = self.bound(place) else {
                return false;
            };
            if bound.merge_queue.is_some() {
                let act = EffectAct::CloseBranch {
                    branch: place.branch.clone(),
                };
                let closed = self.effect(&place.id, act);
                if let Err(reason) = closed {
                    self.log(&format!(
                        "the branch {} of {}, whose launch died, was kept: {reason}",
                        place.branch, place.id
                    ));
                }
                // A close whose outcome is not committed stays open, and
                // the place stays for its reaction to run it again.
                if self.held(&place.id).is_some_and(|held| {
                    held.effects
                        .values()
                        .any(|effect| matches!(effect.act, EffectAct::CloseBranch { .. }))
                }) {
                    return false;
                }
            }
            return self.remove_place(&place.id);
        }
        self.remove(&place.id, true)
    }

    /// Whether the place's last event is the failure of its removal, which
    /// a round of settles begins again and the reaction to that failure
    /// does not, so a removal that keeps failing is not begun again at
    /// once.
    fn removal_failed(&self, held: &HeldState) -> bool {
        held.store_id()
            .and_then(|id| self.drive.events(id).ok())
            .and_then(|events| events.last().cloned())
            .is_some_and(|event| {
                matches!(&event, Event::EffectFailed(failed) if failed.effect.starts_with("remove/"))
            })
    }
}

/// Whether the place's make, its branch's open, or an undo's close of its
/// branch is begun and not yet ended, so its reaction runs it again rather
/// than undoing its launch once more.
fn making(held: &HeldState) -> bool {
    held.effects.values().any(|effect| {
        matches!(
            effect.act,
            EffectAct::Make | EffectAct::OpenBranch { .. } | EffectAct::CloseBranch { .. }
        )
    })
}
