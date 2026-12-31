//! A place's held state, read with its version and written at that
//! version. Every act reads the state, decides, and writes at the version
//! it read. When the version moved, the store refuses the write, and the
//! act reads and decides again. So two acts on one place leave it as one
//! of them would (flume-host-decides-each-places-events-in-turn).

use crate::answer_takes::answer_take;
use crate::base::base_place;
use crate::joined::{At, Writes};
use crate::machine::decide::{Decides, Told};
use crate::machine::going::Going;
use crate::machine::materials::Material;
use crate::machine::queue::{Asked, Asks, Decided, Standing, Turns};
use crate::machine::state::OpenAct;
use crate::status::waiting_on;
use crate::telemetry::{signals_between, Tracing};
use crate::Engine;
use flume_seams::{
    Act, DriveStores, EndHeld, EndOf, HeldState, Over, Phase, PlaceId, PlaceRecord, Seconds,
    Signal, StageEnd, StageState, StartHeld, StopShortWaited, TraceHeld, Verdict, Versioned,
    Waiting, WaitingOn, Waits, Written,
};
use std::sync::Arc;

pub use crate::machine::decide::Step;

/// How many times an act reads again after a refused write. After that
/// the act gives up.
const TRIES: usize = 32;

impl Engine {
    /// A place's held state and the version that flume read it at.
    pub fn held(&self, place: &PlaceId) -> Option<Versioned> {
        self.store.read(place).map(|read| Versioned {
            version: read.version,
            state: read.state.into_owned(),
        })
    }

    /// Makes the place `state` with its launch, and answers its version: the
    /// launch and all that it names in one write, so a store that refuses it
    /// leaves nothing (an-act-is-done-only-after-its-event-is-committed,
    /// a-launch-makes-one-place-whole-or-leaves-nothing). Refused where a
    /// place stands at its path.
    pub fn create(&self, state: &HeldState) -> Result<u64, String> {
        self.create_under(state, None)
    }

    /// [`Engine::create`] under `lease` where it is given: the lease of the
    /// take that a place from an offer runs under
    /// (each-leased-event-names-its-lease-and-each-act-runs-once).
    pub(crate) fn create_under(
        &self,
        state: &HeldState,
        lease: Option<&flume_seams::LeaseFacts>,
    ) -> Result<u64, String> {
        let first = self.named(state.clone());
        let version = self.store.launch(&first, lease, self.writes(vec![]))?;
        if let Some(turns) = &self.turns {
            if let Some((id, drive)) = self.store.registered_at(&first.place.id)? {
                turns.launched(&drive, &id);
            }
        }
        if let Some(read) = self.store.read(&first.place.id) {
            self.trace(None, &read.state);
        }
        Ok(version)
    }

    /// `state` with the trace that names its place in the stores, where it has
    /// none yet, and with that id as the origin of its claims where its
    /// repository binds a claims profile and its launch names no other
    /// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
    pub(crate) fn named(&self, mut state: HeldState) -> HeldState {
        if state.trace.is_none() {
            let trace = self.id_of_new(&state.place);
            state.trace = Some(TraceHeld {
                span: crate::machine::state::span_id(&trace),
                trace,
                from: self.host.now(),
                ended: None,
            });
        }
        let place = &mut state.place;
        if place.claims_origin.is_none() && place.binding.claims.is_some() {
            place.claims_origin = crate::drive::store_id(state.trace.as_ref());
        }
        state
    }

    /// The id in the stores of a place that is launched now. A base place's
    /// fix has the one that its base's record of it names.
    fn id_of_new(&self, place: &PlaceRecord) -> String {
        let base = place.fix_of.as_ref().and_then(|of| {
            let base = self.store.id_of(&of.place)?;
            Some(crate::machine::turn::fix_place(&base, of.number))
        });
        base.unwrap_or_else(|| self.new_id(32))
    }

    /// What a write is given beside its state, `with` the events of others
    /// that go with it.
    fn writes(&self, with: Vec<flume_seams::Event>) -> Writes {
        Writes {
            now: self.host.now(),
            cause: self.new_id(32),
            random: self.host.secret().0,
            known: self.known_of_host(),
            with,
        }
    }

    /// Writes the place `held` as it stands, for a test that needs it in a
    /// state that acts would reach ([`crate::joined::Joined::put`]).
    pub fn put(&self, held: &HeldState) -> Result<(), String> {
        self.store.put(held, self.writes(vec![]))
    }

    /// Refuses the launch of `held`, which made no place, and answers its
    /// words: the launch ends as refused, for them, and the place goes
    /// (a-launch-makes-one-place-whole-or-leaves-nothing). It touches no later
    /// place at the same path. Where a settle of the place runs, that one lets
    /// go of it. Where the store refuses the end, the place stands as it was, its
    /// next settle undoes it, and the answer adds the store's words to
    /// `reason`.
    pub(crate) fn refuse_launch(&self, held: &HeldState, reason: String) -> String {
        let place = &held.place.id;
        let Some(id) = crate::drive::store_id(held.trace.as_ref()) else {
            return format!("{reason}; the launch of {place} names no trace");
        };
        let settling = self.settling(place, false);
        let gone = self.end_launch(place, &id, &reason).and_then(|()| {
            let ours = self.store.registered_at(place)?;
            match settling.is_some() && ours.is_some_and(|(at, _)| at == id) {
                true => self.let_go_of(place),
                false => Ok(()),
            }
        });
        match gone {
            Ok(()) => reason,
            Err(why) => {
                self.store.keep_unmade(&id);
                self.store.let_go_making(place);
                format!("{reason}; {why}")
            }
        }
    }

    /// Ends each act that an earlier run of flume host began and did not see
    /// end ([`Standing::left`]), as the queues of flume host's places do where
    /// they open, for an engine that has none. A submit is then due again,
    /// and the place's next settle goes on from the merge queue's records, as
    /// a take's does
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub fn end_acts_left(&self) {
        for read in self.store.read_every() {
            let place = &read.state.place.id;
            let acts = match self.stands_now(place) {
                Ok(Some(standing)) => standing.at.state().acts.clone(),
                Ok(None) | Err(_) => continue,
            };
            for act in acts {
                let ended = self.stands_now(place).and_then(|standing| {
                    let Some(standing) = standing else {
                        return Ok(());
                    };
                    let words = "flume host ended before it did";
                    match standing.left(&act, &self.new_id(32), words) {
                        Some(changed) => self.store.write(&standing.at, changed, vec![]).map(drop),
                        None => Ok(()),
                    }
                });
                if let Err(why) = ended {
                    self.log(&format!(
                        "the act {} of {place} was not ended: {why}",
                        act.kind
                    ));
                }
            }
        }
    }

    /// Lets go of what a cut left between the stores of the places of `drive`
    /// ([`crate::joined::Joined::let_go_left`]), before their queues open.
    pub fn let_go_left(&self, drive: &str) {
        if let Err(why) = self.store.let_go_left(drive, &self.writes(vec![])) {
            self.log(&format!(
                "what a cut left of places was not let go of: {why}"
            ));
        }
    }

    /// Ends the launch of the place `id` at `place`, which was never made
    /// whole, for `why`, once.
    pub(crate) fn end_launch(&self, place: &PlaceId, id: &str, why: &str) -> Result<(), String> {
        let head = self.head_kept(place);
        let (id, why) = (id.to_string(), why.to_string());
        self.go(place, Going::Refused { id, why, head })
    }

    /// Takes the step `going` of the place, in its queue. Or why the place
    /// does not take it, and nothing is written. A place that does not stand
    /// has gone.
    pub(crate) fn go(&self, place: &PlaceId, going: Going) -> Result<(), String> {
        self.told(place, Asks::Going(going)).map(drop)
    }

    /// The head of the branch that flume would keep of the place at `place`.
    fn head_kept(&self, place: &PlaceId) -> Option<flume_seams::Revision> {
        self.kept_head(&self.store.read(place)?.state.place)
    }

    /// Lets go of a place whose launch was refused or whose worktree went, in
    /// this order: its removal ends; its folder goes; this computer registers
    /// it no more; and its materials go, by which its events read until then.
    /// So a cut between two of them leaves a place that is let go of again, and
    /// no folder that the next place of its name would take over. It holds the place's settle, so what goes is what it read:
    /// no other goes, and no new place stands at the path, meanwhile.
    pub(crate) fn let_go_of(&self, place: &PlaceId) -> Result<(), String> {
        let _settling = self.settling(place, true);
        let Some((id, _)) = self.store.registered_at(place)? else {
            return self.store.forget(place);
        };
        match self.stands_now(place)? {
            Some(standing) => standing.may_go()?,
            None => return self.store.let_go_unlaunched(place, &self.writes(vec![])),
        }
        self.go(place, Going::Ended)?;
        self.store.remove_folder(place);
        self.go(place, Going::LetGo)?;
        self.store.forget_place(&id);
        Ok(())
    }

    /// Asks `ask` of the place: one turn of the place, which decides it on
    /// the place's state and writes the events of what it decided, or
    /// nothing. Where the place moved on since its state was read, it is
    /// decided again. It answers what the asker is told, or none where no
    /// such place stands, or where a store refused the events or could not
    /// be read for them. Then nothing is written, and the next read finds
    /// again what the ask was for
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it,
    /// an-ends-delivery-is-committed-with-the-write-that-records-the-end).
    pub(crate) fn ask<A: Decides>(&self, place: &PlaceId, ask: A) -> Option<A::Told> {
        self.ask_or_why(place, ask).unwrap_or_else(|why| {
            self.log(&why);
            None
        })
    }

    /// [`Engine::ask`], which answers the store's words where a store refused
    /// the events, and nothing is written.
    pub(crate) fn ask_or_why<A: Decides>(
        &self,
        place: &PlaceId,
        ask: A,
    ) -> Result<Option<A::Told>, String> {
        self.ask_caused(place, &self.new_id(32), ask)
    }

    /// [`Engine::ask_or_why`], whose events name `cause` as what caused them.
    pub(crate) fn ask_caused<A: Decides>(
        &self,
        place: &PlaceId,
        cause: &str,
        ask: A,
    ) -> Result<Option<A::Told>, String> {
        let told = self.told_of(place, cause, Asks::Of(ask.into()))?;
        Ok(told.map(|told| *told.downcast().expect("an ask tells what it says it tells")))
    }

    /// What `ask` of the place tells its asker, in one turn of the place.
    pub(crate) fn told(&self, place: &PlaceId, ask: Asks) -> Result<Option<Told>, String> {
        self.told_of(place, &self.new_id(32), ask)
    }

    /// [`Engine::told`], whose events name `cause` as what caused them. Where
    /// nothing could be decided or written, the place is settled again, since
    /// whatever asked is not served.
    fn told_of(&self, place: &PlaceId, cause: &str, ask: Asks) -> Result<Option<Told>, String> {
        let told = match &self.turns {
            Some(turns) => self.queued(&**turns, place, cause, ask),
            None => self.turn(place, |standing| standing.asked(cause, &ask)),
        };
        if !matches!(told, Ok(Some(_))) {
            self.settles_again(place);
        }
        told
    }

    /// Changes the place by a closure, for a test that needs it in a state
    /// of its own.
    #[cfg(test)]
    pub(crate) fn update<T>(
        &self,
        place: &PlaceId,
        mut change: impl FnMut(&mut HeldState) -> Step<T>,
    ) -> Option<T> {
        let cause = self.new_id(32);
        let turned = self.turn(place, |standing| {
            standing.decided(&cause, |held, _| change(held))
        });
        turned.unwrap_or_else(|why| {
            self.log(&why);
            None
        })
    }

    /// [`Engine::turn`] by the queue of the place, which flume host keeps.
    fn queued(
        &self,
        turns: &dyn Turns,
        place: &PlaceId,
        cause: &str,
        ask: Asks,
    ) -> Result<Option<Told>, String> {
        let Some((id, drive)) = self.store.registered_at(place)? else {
            return Ok(None);
        };
        let asked = Asked::new(ask);
        turns.turn(&drive, &id, cause, asked.clone())?;
        let Some(answered) = asked.answered() else {
            return Ok(None);
        };
        for refused in &answered.refused {
            self.log(refused);
        }
        if let Some(keys) = &answered.wrote {
            self.log_recorded(&drive, &format!("of {place}"), keys);
            if let Some(written) = self.store.read(place) {
                self.trace(Some(&answered.was), &written.state);
            }
        }
        Ok(Some(answered.told))
    }

    /// What the queue of the place `id` decides a message on now, or none
    /// where the stores hold no such place. Or why a store cannot be read.
    pub fn standing_of(&self, id: &str) -> Result<Option<Standing>, String> {
        match self.store.at_id(id)? {
            Some(at) => self.around(at).map(Some),
            None => Ok(None),
        }
    }

    /// Why an act of the place at `place`, which was not found, is refused:
    /// it does not stand here, or it does and cannot be read.
    pub(crate) fn no_place(&self, place: &PlaceId) -> String {
        match self.store.read_or_why(place) {
            Err(why) => format!("the place {place} cannot be read: {why}"),
            Ok(_) => format!("no place {place} stands on this host"),
        }
    }

    /// The stores that the engine reads.
    pub fn drives_given(&self) -> Arc<dyn DriveStores> {
        self.drives.clone()
    }

    /// The id in the stores of each place of this computer whose events the
    /// store of `drive` holds.
    pub fn places_of_drive(&self, drive: &str) -> Result<Vec<String>, String> {
        self.store.places_of_drive(drive)
    }

    /// Writes the texts that events of the place `id` name, before those
    /// events (an-act-is-done-only-after-its-event-is-committed).
    pub fn write_materials(&self, id: &str, materials: &[Material]) -> Result<(), String> {
        self.store.write_materials(id, materials)
    }

    /// The acts of the place `id` that have no recorded end.
    pub fn open_acts(&self, id: &str) -> Result<Vec<OpenAct>, String> {
        let at = self.store.at_id(id)?;
        Ok(at.map(|at| at.state().acts.clone()).unwrap_or_default())
    }

    /// One turn of the place: `decide` decides on it as it stands, and the
    /// events of what it decided are written. Where the place moved on
    /// since, it is read and decided again.
    fn turn<T>(
        &self,
        place: &PlaceId,
        mut decide: impl FnMut(&Standing) -> Result<Decided<T>, String>,
    ) -> Result<Option<T>, String> {
        for _ in 0..TRIES {
            let Some(standing) = self.stands_now(place)? else {
                return Ok(None);
            };
            let decided = decide(&standing)?;
            let Some(change) = decided.change else {
                return Ok(Some(decided.told));
            };
            for refused in &change.refused {
                self.log(refused);
            }
            match self
                .store
                .write(&standing.at, change.changed, change.with)?
            {
                Written::Written { .. } => {
                    self.log_recorded(&standing.at.drive, &format!("of {place}"), &change.keys);
                    if let Some(written) = self.store.read(place) {
                        self.trace(Some(standing.at.held()), &written.state);
                    }
                    return Ok(Some(decided.told));
                }
                Written::Moved => continue,
            }
        }
        Ok(None)
    }

    /// What a turn of the place is decided on now, or none where no such
    /// place stands. Or why a store cannot be read.
    pub(crate) fn stands_now(&self, place: &PlaceId) -> Result<Option<Standing>, String> {
        match self.store.at(place)? {
            Some(at) => self.around(at).map(Some),
            None => Ok(None),
        }
    }

    /// What no event names of this computer.
    fn known_of_host(&self) -> crate::machine::words::Known {
        crate::machine::words::Known {
            home: self.host.login("HOME"),
            secrets: self.store.live_secrets().every(),
            ..Default::default()
        }
    }

    /// What this computer knows of the words that an event of the place
    /// `held` holds: its folders, and the secrets that none may hold.
    pub(crate) fn known_words(&self, held: &HeldState) -> crate::machine::words::Known {
        crate::joined::known(held, &self.known_of_host())
    }

    /// The place `at` with what a turn of it is decided on beside it.
    fn around(&self, at: At) -> Result<Standing, String> {
        let deliveries = match self.drives.store(&at.drive).speaks(flume_seams::DELIVERIES) {
            true => Some((self.read_store(&at.drive)?, self.host.ends_expire())),
            false => None,
        };
        Ok(Standing {
            begun: self.store.begun(&at.id),
            on_branch: self.on_branch_count(at.held()),
            now: self.host.now(),
            random: self.host.secret().0,
            known: self.known_of_host(),
            deliveries,
            at,
        })
    }

    /// Hands on the signals that the write from `was` to `next` made, and
    /// keeps the waits that it left open. `was` is none for a launch's write. The agent seam reads a start's conversation in
    /// the place's own folder
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    fn trace(&self, was: Option<&HeldState>, next: &HeldState) {
        let folder = self.store.folder(&next.place.id);
        let conversation = |start: &StartHeld| {
            self.agent(&start.program)
                .and_then(|agent| agent.conversation(&folder, &start.identity))
        };
        let (signals, waits) = signals_between(
            was,
            next,
            Tracing {
                now: self.host.now(),
                conversation: &conversation,
            },
        );
        self.store.keep_waits(&next.place.id, waits);
        self.hand_on(signals);
    }

    /// A new id of `digits` hex digits, made from a secret of the host. So
    /// the fakes give fixed ids.
    pub(crate) fn new_id(&self, digits: usize) -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(self.host.secret().0.as_bytes());
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        hex[..digits.min(hex.len())].to_string()
    }

    /// Hands `signals` to the engine's telemetry, after their write landed
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    pub(crate) fn hand_on(&self, signals: Vec<Signal>) {
        for signal in signals {
            self.telemetry.send(signal);
        }
    }

    /// Lets go of the place, whose work is over: this host registers it no
    /// more, and its folders go
    /// (flume-keeps-only-the-live-state-of-its-places).
    pub fn remove_held(&self, place: &PlaceId) -> bool {
        match self.let_go_of(place) {
            Ok(()) => true,
            Err(why) => {
                self.log(&format!("the place {place} was not let go of: {why}"));
                false
            }
        }
    }
}

/// Marks since when each stage of a place that is making or live waits for
/// room, and marks none that does not wait
/// (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
pub(crate) fn room_waits(next: &mut HeldState, now: Seconds) {
    let open = matches!(next.phase, Phase::Making { .. } | Phase::Live);
    for stage in &mut next.stages {
        let waits = open && stage.state == StageState::WaitingForRoom;
        stage.wait_recorded = waits.then(|| stage.since.unwrap_or(now));
    }
}

/// A stage's end as the place owes it, until when its agent is kept open
/// among it. What becomes of the session after the end is the stage's own, and
/// no part of what is owed.
fn owed(end: &StageEnd) -> StageEnd {
    StageEnd {
        screen: None,
        closed: None,
        ..end.clone()
    }
}

/// Records in `ends` each end that the held state shows at `now` and has not
/// recorded yet. It records each end once, by its key. The ends are:
///
/// - A stage's start that delivered, ended short, finished, was lost or
///   never began. A command stage's run can also fail.
/// - A stage's start that is stuck, once what flume read of it is written.
///   The end holds what flume read.
/// - Each outcome of a submission that the merge queue gave, and a landing
///   read from the place's record.
/// - The end of each earlier submission, once read. The write that records
///   it lets go of that submission, so no later write tells it again
///   (flume-confirms-an-outcome-only-once-it-acted-on-it).
/// - A base place's take that failed, conflicted, was refused or was
///   withdrawn.
/// - A drop or a done, as the end of the place's work
///   (a-drop-or-a-done-makes-the-work-over). A place over with nothing left
///   to do has an end of its own already, which stands in place of a
///   done's.
///
/// A stage's end carries the answers that its start took in its session. So
/// a stop-short after an answer is an end of its own
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
/// The end is recorded in the same write that makes it. So any act or
/// settle that reads an end records it, and a repeat records nothing
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
/// every-act-of-flume-is-safe-to-repeat). It answers the range of `ends`
/// that it recorded.
pub(crate) fn record_ends(next: &mut HeldState, now: Seconds) -> std::ops::Range<usize> {
    let from = next.ends.len();
    if matches!(next.phase, Phase::Tidied { .. }) {
        return from..from;
    }
    let mut read: Vec<EndOf> = vec![];
    for stage in &next.stages {
        let Some(start) = &stage.start else {
            continue;
        };
        let ended = match stage.state {
            // The stop-short of a hibernated agent that has its answer waits
            // for the resume, and is no end again.
            StageState::EndedShort => start.hibernated.is_none() || stage.untaken.is_none(),
            StageState::Delivered
            | StageState::Finished
            | StageState::Lost
            | StageState::NeverBegun
            | StageState::Failed
            | StageState::Exited => true,
            StageState::Stuck => stage.end.is_some(),
            _ => false,
        };
        if !ended {
            continue;
        }
        read.push(EndOf::Stage {
            stage: stage.name.clone(),
            start: start.n,
            state: stage.state,
            quiet_from: if stage.state == StageState::Stuck {
                start.first_quiet
            } else {
                None
            },
            answered: start.answered,
            end: Box::new(stage.end.as_ref().map(owed).unwrap_or_default()),
        });
    }
    let asks = &mut next.asks;
    next.submission.earlier.retain(|earlier| {
        let Some(verdict) = &earlier.verdict else {
            return true;
        };
        asks.extend(
            earlier
                .sent
                .clone()
                .map(|sent| flume_seams::CallerAsk::EarlierSent {
                    submit: earlier.submit,
                    sent,
                }),
        );
        read.push(EndOf::Submission {
            submit: earlier.submit,
            verdict: verdict.clone(),
            earlier: true,
        });
        false
    });
    let submit = next.submission.submits;
    // What a drop withdrew is told by the drop's own end.
    let dropped = matches!(
        &next.phase,
        Phase::Over {
            over: Over::Dropped,
            ..
        } | Phase::Gone {
            over: Over::Dropped,
            ..
        }
    );
    match &next.submission.verdict {
        Some(Verdict::Refused { .. }) | None => {}
        Some(Verdict::Withdrawn) if dropped => {}
        Some(verdict) => read.push(EndOf::Submission {
            submit,
            verdict: verdict.clone(),
            earlier: false,
        }),
    }
    if let Phase::Over {
        over: Over::Landed { commit },
        ..
    }
    | Phase::Gone {
        over: Over::Landed { commit },
        ..
    } = &next.phase
    {
        if !matches!(next.submission.verdict, Some(Verdict::Landed { .. })) {
            read.push(EndOf::Submission {
                submit,
                verdict: Verdict::Landed {
                    commit: commit.clone(),
                    place_removed: false,
                    branch_removed: false,
                },
                earlier: false,
            });
        }
    }
    // A base place's take of its base that did not land is an end of its
    // own, by its number. A take that landed is no end
    // (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    match &next.take.verdict {
        Some(Verdict::Landed { .. }) | None => {}
        Some(Verdict::Withdrawn) if dropped => {}
        Some(verdict) => read.push(EndOf::Take {
            take: next.take.takes,
            verdict: verdict.clone(),
        }),
    }
    if let Phase::Over {
        over: over @ (Over::Dropped | Over::Done),
        ..
    }
    | Phase::Gone {
        over: over @ (Over::Dropped | Over::Done),
        ..
    } = &next.phase
    {
        let nothing = |end: &EndHeld| matches!(end.of, EndOf::Nothing { .. });
        if !next.ends.iter().any(nothing) {
            read.push(EndOf::Over {
                over: over.clone(),
                words: None,
                head: None,
            });
        }
    }
    for of in read {
        if !next.ends.iter().any(|end| end.same(&of)) {
            next.ends.push(EndHeld {
                of,
                read_at: now,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
        }
    }
    from..next.ends.len()
}

/// Reads the move that the place waits on its caller for
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
/// It reads the held state alone. For a base place, `on_branch` gives the
/// count of the live places on its branch. A move read for the first time
/// keeps since when it began. The same move keeps its since and whether it
/// stalled. When the place waits on no move, the wait clears.
pub(crate) fn refresh_waiting(next: &mut HeldState, now: Seconds, on_branch: Option<usize>) {
    next.waiting = waiting_read(next, on_branch, Some(now));
}

/// Whether the wait that the base place `held` holds is not the one that
/// `on_branch` places on its branch give at `now`.
pub(crate) fn wait_moved(held: &HeldState, on_branch: usize, now: Seconds) -> bool {
    waiting_read(held, Some(on_branch), Some(now)) != held.waiting
}

/// The move that the place waits on its caller for, as status, the place's
/// line and the list give it: none while a take on the answer to the
/// stop-short it waits on holds, as the last settle or act left it. It is
/// the move that the last settle or act wrote. For a base place, it reads the move again from `on_branch`, the
/// live places on its branch now
/// (status-reads-each-fact-where-it-lives-and-changes-nothing). When that
/// move is the one written, it keeps since when and whether it stalled.
pub(crate) fn waiting_now(held: &HeldState, on_branch: Option<usize>) -> Option<Waiting> {
    if answer_take(held).is_some() {
        return None;
    }
    if base_place(&held.place.kind) {
        waiting_read(held, on_branch, None)
    } else {
        held.waiting.clone()
    }
}

/// Reads again the move that `held` waits on its caller for. The same move
/// keeps its since and whether it stalled. A move read for the first time
/// takes `now` as its since, when `now` is given.
fn waiting_read(
    held: &HeldState,
    on_branch: Option<usize>,
    now: Option<Seconds>,
) -> Option<Waiting> {
    waiting_on(held, on_branch).map(|mut on| match &held.waiting {
        Some(was) if was.on.same_move(&on) => {
            on.since = was.on.since;
            Waiting {
                on,
                stalled: was.stalled,
            }
        }
        _ => {
            on.since = on.since.or(now);
            Waiting { on, stalled: false }
        }
    })
}

/// Reads whether the place is stalled. A place stalls when it waited on
/// its caller for its bound
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
/// It records the stall as an end once, with the stop-short that the
/// place waits on. The stall goes to each recipient, to the role that the
/// stop-short named, and to the answerer. `answerer` reads the answerer of
/// the place when the stall is recorded
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
///
/// A place does not stall while a take on the answer to its stop-short
/// holds. A stage that waits for room is no move of its caller
/// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
/// A base place's wait on the places on its branch is also no move of its
/// caller. A place whose agent its caller stopped waits for that caller to
/// start it again, who knows of it, and does not stall.
pub(crate) fn read_stall(
    next: &mut HeldState,
    now: Seconds,
    on_branch: Option<usize>,
    answerer: &dyn Fn(&HeldState) -> Option<String>,
) {
    refresh_waiting(next, now, on_branch);
    // A place whose stop-short's answer is being taken waits on no move of
    // its caller's while the take holds, and its wait keeps its since.
    if answer_take(next).is_some() {
        return;
    }
    let Some(waiting) = &next.waiting else {
        return;
    };
    let since = waiting.on.since.unwrap_or(now);
    let stopped = waiting.on.why == Waits::Stopped;
    if stopped || waiting.stalled || now.saturating_sub(since) < next.stall_after {
        return;
    }
    let words = waiting.on.move_words();
    let stop_short = stop_short_waited(next, &waiting.on);
    let answerer = answerer(next);
    if let Some(waiting) = &mut next.waiting {
        waiting.stalled = true;
    }
    let of = EndOf::Stall {
        since,
        waiting: words,
        answerer,
        stop_short: stop_short.map(Box::new),
        answerer_read: true,
    };
    if !next.ends.iter().any(|end| end.same(&of)) {
        next.ends.push(EndHeld {
            of,
            read_at: now,
            delivery_recorded: false,
            answer: None,
            claim: None,
        });
    }
}

/// When the place `held` stalls, as [`read_stall`] would record it, where it
/// stays as it stands at `now`; none where it does not stall.
pub(crate) fn stalls_at(
    held: &HeldState,
    now: Seconds,
    on_branch: Option<usize>,
) -> Option<Seconds> {
    if held.phase != Phase::Live {
        return None;
    }
    let since = waiting_read(held, on_branch, Some(now))?.on.since?;
    let at = since + held.stall_after;
    let mut next = held.clone();
    read_stall(&mut next, at.max(now), on_branch, &|_| None);
    let stalled = |held: &HeldState| held.waiting.as_ref().is_some_and(|waiting| waiting.stalled);
    (stalled(&next) && !stalled(held)).then_some(at)
}

/// The stop-short that the move `waiting` answers. It is the end of the
/// start of the place's current stage that ended short, when the move is a
/// retry that answers it. It gives the stop-short's words, whether it needs
/// an answer or found work, its key and the role that it named
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret). It is
/// none for any other move.
pub(crate) fn stop_short_waited(held: &HeldState, waiting: &WaitingOn) -> Option<StopShortWaited> {
    if waiting.act != Act::Retry || !matches!(waiting.why, Waits::Answer | Waits::PastBound) {
        return None;
    }
    let stage = &held.stages[held.current?];
    if stage.state != StageState::EndedShort {
        return None;
    }
    // Use the current start's own number. The stage's count of runs comes
    // from the store, and a run that was committed but never written makes
    // that count larger.
    let current = stage.start.as_ref()?.n;
    held.ends.iter().rev().find_map(|end| match &end.of {
        EndOf::Stage {
            stage: name,
            start,
            state: StageState::EndedShort,
            end: read,
            ..
        } if *name == stage.name && *start == current => Some(StopShortWaited {
            words: read.words.clone(),
            needs: read.needs,
            key: end.of.end_key(),
            addressee: read.addressee.clone(),
        }),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::EarlierSubmission;

    /// end-delivery's "Recorded once".
    #[test]
    fn an_earlier_submissions_end_is_recorded_once() {
        let mut held = crate::telemetry::tests::held();
        held.submission.submits = 2;
        let withdrawn = EarlierSubmission {
            submit: 1,
            id: "5".into(),
            replaced: false,
            verdict: Some(Verdict::Withdrawn),
            sent: None,
        };
        let open = EarlierSubmission {
            submit: 2,
            id: "6".into(),
            verdict: None,
            ..withdrawn.clone()
        };
        held.submission.earlier = vec![withdrawn.clone(), open.clone()];
        assert_eq!(record_ends(&mut held, 100).len(), 1);
        assert_eq!(
            held.submission.earlier,
            vec![open.clone()],
            "the one told goes, and the one with no end stays"
        );
        held.submission.earlier = vec![withdrawn, open];
        assert_eq!(record_ends(&mut held, 200).len(), 0, "told again");
        let ends: Vec<EndOf> = held.ends.iter().map(|end| end.of.clone()).collect();
        assert_eq!(
            ends,
            vec![EndOf::Submission {
                submit: 1,
                verdict: Verdict::Withdrawn,
                earlier: true,
            }]
        );
    }
}
