//! The one way that the core reads and writes a place. A place is built
//! from its events: those of its drive's store in that store's order, then
//! those of this computer's own store, which says too which places are here
//! and in which drive. A change is written as the events that make it, and
//! no other record of a place stands
//! (each-place-is-a-state-machine-built-from-its-events,
//! a-hosts-own-bookkeeping-stays-apart-from-every-drive).

use crate::again::Again;
use crate::machine::changes;
use crate::machine::closing::Closing;
use crate::machine::computer::{self, Documents};
use crate::machine::materials::{self, Material};
use crate::machine::setup::SETUP;
use crate::machine::state::{OpenAct, PlaceState, Reads, StandingRead};
use crate::machine::turn::{Given, Turn};
use crate::machine::words::{Known, LiveSecrets};
use crate::unread::UnreadPlace;
use crate::wakes::Wakes;
use flume_events::v10;
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// What reads what stands in a statechart ([`Reads::standing`]).
pub type Standing = Arc<dyn Fn(&Kind, &ChartHeld) -> Option<StandingRead> + Send + Sync>;

/// Gives the time now, a new id of what causes a change, and the home folder
/// of the host's user.
pub type Clock = Arc<dyn Fn() -> (Seconds, String, Option<String>) + Send + Sync>;

/// The places of this computer and its own documents, read from the stores
/// of `drives`, with the folders that `store` keeps for them.
pub struct Joined {
    store: Arc<dyn Store>,
    drives: Arc<dyn DriveStores>,
    kept: Arc<HeldStates>,
    standing: Standing,
    /// When and by what each change of the computer's documents is made.
    clock: Clock,
}

/// A held state as a read gives it, shared with every other reader of it.
/// A clone copies nothing. A change copies the state first where another
/// reader or [`HeldStates`] shares it, so what they hold stays as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedState(Arc<HeldState>);

impl SharedState {
    /// The state as the reader's own.
    pub fn into_owned(self) -> HeldState {
        Arc::unwrap_or_clone(self.0)
    }
}

impl From<HeldState> for SharedState {
    fn from(state: HeldState) -> SharedState {
        SharedState(Arc::new(state))
    }
}

impl Deref for SharedState {
    type Target = HeldState;

    fn deref(&self) -> &HeldState {
        &self.0
    }
}

impl DerefMut for SharedState {
    fn deref_mut(&mut self) -> &mut HeldState {
        Arc::make_mut(&mut self.0)
    }
}

impl AsRef<HeldState> for SharedState {
    fn as_ref(&self) -> &HeldState {
        self
    }
}

/// A place's held state as [`Joined`] reads it. Its version is the count of
/// the place's events, which only grows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub version: u64,
    pub state: SharedState,
}

/// A take that a look at the offers left: its launch, its lease's number and
/// why.
type LeftTake = (String, i64, String);
/// A failure that passes, which stood in the way of an offer at a look: the
/// offer's launch and the cause, with when the first of the looks that found it
/// one after the other was. It names no lease, since a failure stands on while
/// planning offers the launch at its next one.
pub(crate) type Passing = ((String, Option<crate::Cause>), Seconds);

/// A place that does not read, by its path, or by its id where that does not
/// read either, and why.
pub(crate) type Unread = (String, String);

/// One reading of every place: each held state, as [`Joined::read_every`]
/// gives them, and each drive that holds a place, one whose store could not
/// be read among them; and each place that does not read.
pub(crate) struct EveryPlace {
    pub held: Vec<SharedState>,
    pub drives: BTreeSet<String>,
    pub unread: Vec<Unread>,
}

/// One place as a reading found it: its id in the stores, its drive and its
/// path, none where its own records do not read, and what its events make.
#[derive(Clone)]
pub(crate) struct PlaceFound {
    pub id: String,
    pub drive: Option<String>,
    pub place: Option<PlaceId>,
    pub state: FoundState,
}

impl PlaceFound {
    /// The place's held state, where it reads.
    pub(crate) fn held(&self) -> Option<&SharedState> {
        match &self.state {
            FoundState::Held(held) => Some(held),
            _ => None,
        }
    }

    fn without_records(id: String, why: String) -> PlaceFound {
        PlaceFound {
            id,
            drive: None,
            place: None,
            state: FoundState::Unread { why, closed: false },
        }
    }
}

impl EveryPlace {
    /// What `found`, one reading of every place, gives of them all.
    pub(crate) fn of(found: Vec<PlaceFound>) -> EveryPlace {
        let mut every = EveryPlace {
            held: vec![],
            drives: BTreeSet::new(),
            unread: vec![],
        };
        for of in found {
            every.drives.extend(of.drive);
            match of.state {
                FoundState::Held(held) => every.held.push(held),
                FoundState::Unread { why, closed: false } => {
                    let place = of.place.map_or(of.id, |place| place.0);
                    every.unread.push((place, why));
                }
                FoundState::Unread { closed: true, .. } | FoundState::NotLaunched => {}
            }
        }
        every
    }
}

/// What the events of a place make as a reading found them.
#[derive(Clone)]
pub(crate) enum FoundState {
    Held(SharedState),
    /// Its drive's store holds no launch of it.
    NotLaunched,
    /// It does not read, and why. `closed` where the store of its drive does
    /// not open, which is no fault of the place.
    Unread {
        why: String,
        closed: bool,
    },
}

/// The version of a drive's events that a place is decided in.
const DECIDED: u32 = 10;

/// Each place's state as this process last read or wrote it, by the place's
/// id in the stores: flume host's one memory, which it gives every engine it
/// builds, or an engine's own. It holds what no event says of a place while
/// the process runs ([`changes::unsaid`]), and spares a read whose events
/// did not grow from building the state again.
#[derive(Default)]
pub struct HeldStates {
    kept: Mutex<BTreeMap<String, Kept>>,
    /// Where each place is registered, by its id, or none where it is not,
    /// with the count of its records that say so.
    registered: Mutex<BTreeMap<String, (u64, Option<Registered>)>>,
    /// The lock of each path that a launch makes a place at.
    launches: Mutex<BTreeMap<String, Arc<Mutex<()>>>>,
    /// Held by each write of an engine that has no queues, from its last look
    /// at the events of a place until its own are committed.
    writes: Mutex<()>,
    /// What the last turn or launch of a place decided, by which a read of
    /// that version knows what no event says of it.
    expected: Mutex<BTreeMap<String, Arc<PlaceState>>>,
    /// The open acts of each place that this process began, by their ids.
    began: Mutex<BTreeMap<String, BTreeSet<String>>>,
    /// The opens whose opener is done and which no store holds an end of.
    left: Mutex<Vec<LeftOpen>>,
    /// The ends of closes of agents that no store took, by their places.
    closes: Mutex<Vec<(PlaceId, Closing)>>,
    /// Each place that did not read as flume's log last said it, and why.
    unread: Mutex<BTreeMap<String, String>>,
    /// The places whose make was refused while no store took their end.
    unmade: Mutex<BTreeSet<String>>,
    /// The takes that the last look at each drive's offers left, and why.
    takes_left: Mutex<BTreeMap<String, Vec<LeftTake>>>,
    /// The failures that pass which the last look at each drive's offers found.
    passing: Mutex<BTreeMap<String, Vec<Passing>>>,
    /// What flume launches by itself and waited to, as its log said it.
    waits_told: Mutex<BTreeSet<String>>,
    /// The secrets of the starts of every place.
    secrets: Arc<LiveSecrets>,
    /// What a store refused and flume tries again by itself.
    again: Again,
    /// The count of its base that each place's clues last showed, by the
    /// place's id. No event says it, so what other places do writes nothing to
    /// a place, and its clues are shown once more after a restart.
    bases_shown: Mutex<BTreeMap<String, BaseCount>>,
    /// The computer's own documents.
    computer: Documents,
    /// When each place wakes, from what this memory keeps of it.
    wakes: Wakes,
    /// Told of each change of what this memory holds.
    told: Option<Told>,
}

/// What of a process's one memory changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remembered<'a> {
    /// A place, by its id in the stores: a write of this process left it so,
    /// or it is forgotten.
    Place(&'a str),
    /// The computer's own documents.
    Host,
}

/// Who is told of each change of what a memory holds.
type Told = Box<dyn Fn(Remembered<'_>) + Send + Sync>;

/// An open whose opener is done, and whose end the store did not take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LeftOpen {
    pub place: PlaceId,
    pub identity: Identity,
    /// What its stage closes as.
    pub state: StageState,
    pub words: String,
}

#[derive(Clone)]
struct Kept {
    version: u64,
    state: Arc<PlaceState>,
    held: SharedState,
}

impl HeldStates {
    /// An empty memory that calls `told` after each change of the computer's
    /// own documents, and after each write or end of a place that moved what
    /// is remembered of it, one that no event says among them. So a reader
    /// that keeps what it read of them reads again. A read changes nothing
    /// here that it is told of.
    pub fn telling(told: impl Fn(Remembered<'_>) + Send + Sync + 'static) -> HeldStates {
        HeldStates {
            told: Some(Box::new(told)),
            ..HeldStates::default()
        }
    }

    fn tell(&self, of: Remembered<'_>) {
        if let Some(told) = &self.told {
            told(of);
        }
    }

    /// The secrets of the starts of every place that this process read or
    /// wrote, which the check of each store asks.
    pub fn live_secrets(&self) -> Arc<LiveSecrets> {
        self.secrets.clone()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Kept>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn launch_at(&self, path: &PlaceId) -> Arc<Mutex<()>> {
        let mut launches = self.launches.lock().unwrap_or_else(PoisonError::into_inner);
        launches.entry(path.0.clone()).or_default().clone()
    }

    /// The acts of the place `id` that this process began and whose ends do
    /// not stand.
    pub(crate) fn begun(&self, id: &str) -> BTreeSet<String> {
        let began = self.began.lock().unwrap_or_else(PoisonError::into_inner);
        began.get(id).cloned().unwrap_or_default()
    }

    /// Forgets the place `id`, which this computer registers no more.
    fn forget(&self, id: &str) {
        self.secrets.hold(id, vec![]);
        let held = {
            let mut kept = self.lock();
            self.wakes.forget(id);
            kept.remove(id).is_some()
        };
        let mut expected = self.expected.lock().unwrap_or_else(PoisonError::into_inner);
        expected.remove(id);
        drop(expected);
        let mut began = self.began.lock().unwrap_or_else(PoisonError::into_inner);
        began.remove(id);
        let mut unmade = self.unmade.lock().unwrap_or_else(PoisonError::into_inner);
        unmade.remove(id);
        drop(unmade);
        let shown = self.bases_shown.lock();
        shown.unwrap_or_else(PoisonError::into_inner).remove(id);
        let registered = self.registered.lock();
        let mut registered = registered.unwrap_or_else(PoisonError::into_inner);
        registered.remove(id);
        drop(registered);
        if held {
            self.tell(Remembered::Place(id));
        }
    }

    /// Remembers `state`, which a turn decided on the place at the version
    /// `at` and whose events go to the stores after this. Until they stand,
    /// a read finds the place at that version, as it was.
    pub(crate) fn expect(&self, id: &str, at: u64, state: PlaceState) {
        self.secrets.hold(id, secrets_of(&state.held));
        if state.written == at {
            self.keep(id, at, state);
            return;
        }
        let mut expected = self.expected.lock().unwrap_or_else(PoisonError::into_inner);
        expected.insert(id.to_string(), Arc::new(state));
    }

    /// Remembers that this process begins the acts `begun` of the place `id`,
    /// whose open acts are then `open`.
    pub(crate) fn begin(&self, id: &str, begun: Vec<String>, open: &[OpenAct]) {
        let mut began = self.began.lock().unwrap_or_else(PoisonError::into_inner);
        let mut acts = began.remove(id).unwrap_or_default();
        acts.extend(begun);
        acts.retain(|act| open.iter().any(|open| open.id == *act));
        if !acts.is_empty() {
            began.insert(id.to_string(), acts);
        }
    }

    /// Whether this process began the act `act` and its end does not stand,
    /// so that whoever asked for it here still does it.
    pub fn began(&self, act: &str) -> bool {
        let began = self.began.lock().unwrap_or_else(PoisonError::into_inner);
        began.values().any(|acts| acts.contains(act))
    }

    /// The state that a turn expected of the place at `version`.
    fn came(&self, id: &str, version: u64) -> Option<Arc<PlaceState>> {
        let expected = self.expected.lock().unwrap_or_else(PoisonError::into_inner);
        let state = expected.get(id);
        state.filter(|state| state.written == version).cloned()
    }

    /// Keeps `state`, which this process wrote. A later turn's state that is
    /// kept already stands.
    fn keep(&self, id: &str, version: u64, state: PlaceState) -> Kept {
        let was = self.lock().get(id).map(|kept| kept.held.clone());
        let kept = self.keep_over(id, version, state, |kept| kept.version <= version);
        if was.is_none_or(|was| *was != *kept.held) {
            self.tell(Remembered::Place(id));
        }
        kept
    }

    /// Keeps `state`, which a read built with no lock on the place after it
    /// saw the version `before` kept. A write or another read that kept this
    /// version or a later one meanwhile stands, since a write's state holds
    /// what no event says, the maker of a place among it.
    fn keep_read(&self, id: &str, version: u64, state: PlaceState, before: Option<u64>) -> Kept {
        self.keep_over(id, version, state, |kept| {
            Some(kept.version) == before || kept.version < version
        })
    }

    /// Keeps `state` where nothing is kept of the place, or where what is
    /// kept gives way to it. Gives what is kept then.
    fn keep_over(
        &self,
        id: &str,
        version: u64,
        state: PlaceState,
        gives_way: impl Fn(&Kept) -> bool,
    ) -> Kept {
        let mut all = self.lock();
        if let Some(stands) = all.get(id).filter(|kept| !gives_way(kept)) {
            return stands.clone();
        }
        self.secrets.hold(id, secrets_of(&state.held));
        let kept = Kept {
            version,
            held: state.held.clone().into(),
            state: Arc::new(state),
        };
        // Beside the insert, under its lock, so the wakes hold the newest.
        self.wakes.keeps(id, &kept.held);
        all.insert(id.to_string(), kept.clone());
        kept
    }
}

/// What a write of a place is given beside its state.
pub struct Writes {
    pub now: Seconds,
    /// The id of what caused the change.
    pub cause: String,
    /// A secret text that the host drew for the change.
    pub random: String,
    /// What no event names of this computer: the home folder of its user,
    /// and each live start's secret.
    pub known: Known,
    /// The events that go to the drive's store in the same write, after the
    /// change's own.
    pub with: Vec<Event>,
}

/// Whether nothing of the place is left but what this computer keeps of it:
/// its launch was refused, or its worktree went.
fn over(events: &[Event]) -> bool {
    events.iter().any(|event| match event {
        Event::V10PlaceEnded(ended) => matches!(ended.outcome, v10::Ended::Refused),
        Event::WorktreeRemoved(_) | Event::PlaceCleanedUp(_) => true,
        _ => false,
    })
}

/// The number of the newest lease of its launch that the place `state` took,
/// which each event of it names from then on. A place of an elaboration alone
/// takes a newer one in its own id, and its take is no event of its own, so
/// the drive's offers say it. Where they cannot be read, the next look at them
/// says it ([`Joined::goes_on_under`]).
fn take_up_lease(drive: &dyn DriveStore, state: &mut PlaceState) {
    let Some(lease) = state.lease.as_mut() else {
        return;
    };
    if state.held.place.elaboration.is_none() {
        return;
    }
    let Ok(Some(offer)) = drive.offer_of(&lease.launch) else {
        return;
    };
    let mut taken = offer.leases.iter().rev();
    let own = taken.find(|of| of.first_take().is_some_and(|take| take.place == state.id));
    if let Some(of) = own {
        lease.number = lease.number.max(of.number);
    }
}

/// The materials of one place, which its events name.
pub(crate) struct Materials {
    store: Arc<dyn Store>,
    folder: PlaceId,
    standing: Standing,
    /// Why the first material that an event names could not be read, and
    /// whether it is because it does not stand.
    unread: Mutex<Option<(String, bool)>>,
}

impl Materials {
    /// Or why a material could not be read: a place is never built with one
    /// of them taken as empty
    /// (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
    pub(crate) fn whole(&self) -> Result<(), String> {
        let unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
        unread.clone().map_or(Ok(()), |(why, _)| Err(why))
    }

    /// Whether a material that an event names does not stand.
    fn lost(&self) -> bool {
        let unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
        unread.as_ref().is_some_and(|(_, lost)| *lost)
    }
}

impl Reads for Materials {
    fn file(&self, fingerprint: &str) -> Option<String> {
        let read = materials::read(&*self.store, &self.folder, fingerprint);
        let why = match read {
            Ok(Some(text)) => return Some(text),
            Ok(None) => {
                let folder = &self.folder;
                let why = format!("the material {fingerprint} of the place {folder} is missing");
                (why, true)
            }
            Err(why) => (why, false),
        };
        let mut unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
        unread.get_or_insert(why);
        None
    }

    fn standing(&self, kind: &Kind, chart: &ChartHeld) -> Option<StandingRead> {
        (self.standing)(kind, chart)
    }
}

/// The events of one place as its drive's store holds them
/// ([`Joined::events_told`]).
pub(crate) struct EventsTold {
    pub id: String,
    pub drive: String,
    pub events: Vec<Event>,
    pub materials: Materials,
}

/// Where a place of this computer is recorded: its id in the stores, and the
/// drive that holds its events.
#[derive(Clone)]
struct Registered {
    id: String,
    drive: String,
    place: PlaceId,
    /// The path of its repository.
    repository: String,
}

impl Registered {
    /// Whether a stop cut its launch off between the two stores: its drive's
    /// store holds none of its `events`, and this computer's own `records` of it hold, since
    /// it last let go of the place, those of one write alone, the launch's. A
    /// refused launch asked again under the same id registers it anew. A place that did more stands,
    /// though its drive's store shows nothing of it now, as one does that
    /// another attachment opened.
    fn cut(events: &[Event], records: &[host_store::Event]) -> bool {
        let gone =
            |record: &host_store::Event| matches!(record, host_store::Event::PlaceUnregistered(_));
        let causes: BTreeSet<_> = records
            .iter()
            .rev()
            .take_while(|record| !gone(record))
            .map(|record| record.args()["cause"].to_string())
            .collect();
        events.is_empty() && causes.len() <= 1
    }
}

/// A place as one turn finds it.
pub(crate) struct At {
    pub(crate) id: String,
    pub(crate) drive: String,
    kept: Kept,
    materials: Materials,
    /// The id of the place that it fixes, or whose notes it is made from.
    of_place: Option<String>,
}

/// What a turn makes of a place: its next state, and what is to be written.
pub(crate) struct Changed {
    pub(crate) state: PlaceState,
    pub(crate) written: crate::machine::turn::Written,
}

impl At {
    pub(crate) fn held(&self) -> &SharedState {
        &self.kept.held
    }

    pub(crate) fn state(&self) -> &PlaceState {
        &self.kept.state
    }

    pub(crate) fn version(&self) -> u64 {
        self.kept.version
    }

    /// What `turn` writes of the place itself.
    pub(crate) fn turned(&self, writes: &Writes, turn: impl FnOnce(&mut Turn)) -> Changed {
        let held = &self.kept.held;
        let given = given(&self.materials, held, writes, self.of_place.clone());
        let mut of = Turn::new((*self.kept.state).clone(), given);
        turn(&mut of);
        let (state, written) = of.done();
        Changed { state, written }
    }

    /// The events that make `next` of the place, and the state that they
    /// give. Or why no events make it. Nothing is written.
    pub(crate) fn changed(&self, next: &HeldState, writes: &Writes) -> Result<Changed, String> {
        let given = given(&self.materials, next, writes, self.of_place.clone());
        let mut turn = Turn::new((*self.kept.state).clone(), given);
        changes::write(&mut turn, next)?;
        let (mut state, written) = turn.done();
        changes::unsaid(next, &mut state.held);
        Ok(Changed { state, written })
    }
}

fn given<'a>(
    materials: &'a Materials,
    next: &HeldState,
    writes: &Writes,
    of_place: Option<String>,
) -> Given<'a> {
    Given {
        now: writes.now,
        cause: writes.cause.clone(),
        known: known(next, &writes.known),
        reads: materials,
        of_place,
        random: writes.random.clone(),
    }
}

/// The folders and the secrets that no event of the place `held` may hold.
pub(crate) fn known(held: &HeldState, of: &Known) -> Known {
    let some = |folder: &String| Some(folder.clone()).filter(|folder| !folder.is_empty());
    let mut secrets = secrets_of(held);
    secrets.extend(of.secrets.iter().cloned());
    Known {
        place: some(&held.place.location),
        repository: some(&held.place.repository),
        home: of.home.clone(),
        secrets,
    }
}

/// The secret of each start that the place `held` has.
fn secrets_of(held: &HeldState) -> Vec<String> {
    let starts = held.stages.iter().filter_map(|stage| stage.start.as_ref());
    starts
        .map(|start| start.secret.0.clone())
        .chain(held.start_holds.iter().map(|hold| hold.secret.0.clone()))
        .filter(|secret| !secret.is_empty())
        .collect()
}

impl Joined {
    /// The places of this computer over the stores of `drives`.
    pub fn new(
        store: Arc<dyn Store>,
        drives: Arc<dyn DriveStores>,
        standing: Standing,
        clock: Clock,
    ) -> Joined {
        Joined {
            store,
            drives,
            kept: Arc::default(),
            standing,
            clock,
        }
    }

    /// The same places, their states kept in `kept`.
    pub fn with_states(&self, kept: Arc<HeldStates>) -> Joined {
        Joined {
            kept,
            ..self.again()
        }
    }

    /// The same places, read from the stores of `drives`.
    pub fn with_drives(&self, drives: Arc<dyn DriveStores>) -> Joined {
        Joined {
            drives,
            ..self.again()
        }
    }

    /// Each place that this computer's own store registers, by its path, in
    /// the store's order. Or why that store cannot be read.
    pub(crate) fn places(&self) -> Result<Vec<PlaceId>, String> {
        Ok(self.registered()?.into_iter().map(|of| of.place).collect())
    }

    fn again(&self) -> Joined {
        Joined {
            store: self.store.clone(),
            drives: self.drives.clone(),
            kept: self.kept.clone(),
            standing: self.standing.clone(),
            clock: self.clock.clone(),
        }
    }

    /// The count of its base that the clues of the place `id` last showed;
    /// none where this process showed none.
    pub(crate) fn base_shown(&self, id: &str) -> Option<BaseCount> {
        let shown = self.kept.bases_shown.lock();
        let shown = shown.unwrap_or_else(PoisonError::into_inner);
        shown.get(id).copied()
    }

    /// Remembers that the clues of the place `id` show `base`.
    pub(crate) fn keep_base_shown(&self, id: String, base: BaseCount) {
        let shown = self.kept.bases_shown.lock();
        let mut shown = shown.unwrap_or_else(PoisonError::into_inner);
        shown.insert(id, base);
    }

    /// [`HeldStates::began`].
    pub(crate) fn began(&self, act: &str) -> bool {
        self.kept.began(act)
    }

    /// Keeps `open` until its end stands, for the place's settle to write
    /// ([`Joined::left_opens`]).
    pub(crate) fn leave_open(&self, open: LeftOpen) {
        let mut left = self
            .kept
            .left
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if !left.contains(&open) {
            left.push(open);
        }
    }

    /// The opens of `place` whose end is still to be written.
    pub(crate) fn left_opens(&self, place: &PlaceId) -> Vec<LeftOpen> {
        let left = self
            .kept
            .left
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let of_place = left.iter().filter(|open| open.place == *place);
        of_place.cloned().collect()
    }

    /// Forgets `open`, whose end stands.
    pub(crate) fn forget_open(&self, open: &LeftOpen) {
        let mut left = self
            .kept
            .left
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        left.retain(|kept| kept != open);
    }

    fn materials(&self, id: &str) -> Materials {
        Materials {
            store: self.store.clone(),
            folder: PlaceId::new(id),
            standing: self.standing.clone(),
            unread: Mutex::default(),
        }
    }

    /// Each place that this computer's own store registers, in order of its
    /// path; and each whose records do not read, by its id, and why, which
    /// holds back no other. Or why that store cannot be read.
    fn registry(&self) -> Result<(Vec<Registered>, Vec<Unread>), String> {
        let host = self.drives.host_records();
        let (mut places, mut unread) = (vec![], vec![]);
        for id in host.registered()? {
            match self.registered_as(&id) {
                Ok(of) => places.extend(of),
                Err(why) => unread.push((id, why)),
            }
        }
        places.sort_by(|one, other| one.place.cmp(&other.place));
        Ok((places, unread))
    }

    /// The places of [`Joined::registry`] that read.
    fn registered(&self) -> Result<Vec<Registered>, String> {
        Ok(self.registry()?.0)
    }

    /// Those of `unread` that nobody was told of since they came to read so.
    pub(crate) fn newly_unread(&self, unread: &[Unread]) -> Vec<Unread> {
        let told = self.kept.unread.lock();
        let mut told = told.unwrap_or_else(PoisonError::into_inner);
        let was = std::mem::replace(&mut *told, unread.iter().cloned().collect());
        let new = unread
            .iter()
            .filter(|(place, why)| was.get(place) != Some(why));
        new.cloned().collect()
    }

    /// Why the place `id` does not read, or none where it reads or this
    /// computer registers none.
    pub(crate) fn why_unread(&self, id: &str) -> Option<String> {
        let read = match self.registered_as(id) {
            Ok(Some(of)) => self.state_of(&of).map(drop),
            Ok(None) => Ok(()),
            Err(why) => Err(why),
        };
        read.err()
    }

    /// Those of `left`, the takes of the drive `drive` that a look left with
    /// why, that nobody was told of since the last look that left them so. A
    /// number in the words, as the milliseconds of a network's error, makes
    /// them no other.
    pub(crate) fn newly_left(&self, drive: &str, left: &[LeftTake]) -> Vec<LeftTake> {
        let told = self.kept.takes_left.lock();
        let mut told = told.unwrap_or_else(PoisonError::into_inner);
        let was = told.insert(drive.to_string(), left.to_vec());
        let was = was.unwrap_or_default();
        let said = |(launch, lease, words): &LeftTake| {
            let words = words.replace(|of: char| of.is_ascii_digit(), "");
            (launch.clone(), *lease, words)
        };
        let was: Vec<_> = was.iter().map(said).collect();
        left.iter()
            .filter(|of| !was.contains(&said(of)))
            .cloned()
            .collect()
    }

    /// The failures that pass which the last look at the offers of the drive
    /// `drive` found, with since when each stands.
    pub(crate) fn passing(&self, drive: &str) -> Vec<Passing> {
        let passing = self.kept.passing.lock();
        let passing = passing.unwrap_or_else(PoisonError::into_inner);
        passing.get(drive).cloned().unwrap_or_default()
    }

    /// Keeps `found`, the failures that pass which a look at the offers of the
    /// drive `drive` found, in the place of the look's before it.
    pub(crate) fn keep_passing(&self, drive: &str, found: Vec<Passing>) {
        let passing = self.kept.passing.lock();
        let mut passing = passing.unwrap_or_else(PoisonError::into_inner);
        passing.insert(drive.to_string(), found);
    }

    /// Whether nobody was told yet that `what`, which flume launches by
    /// itself, waits.
    pub(crate) fn newly_waits(&self, what: &str) -> bool {
        let told = self.kept.waits_told.lock();
        let mut told = told.unwrap_or_else(PoisonError::into_inner);
        told.insert(what.to_string())
    }

    /// Every offer that the last look at each drive's left, and why.
    pub(crate) fn waiting_offers(&self) -> Vec<crate::WaitingOffer> {
        let left = self.kept.takes_left.lock();
        let left = left.unwrap_or_else(PoisonError::into_inner);
        let of_drive = |(drive, left): (&String, &Vec<LeftTake>)| {
            let drive = drive.clone();
            let of = left.clone().into_iter();
            of.map(move |(launch_id, lease, reason)| crate::WaitingOffer {
                drive: drive.clone(),
                launch_id,
                lease,
                reason,
            })
        };
        left.iter().flat_map(of_drive).collect()
    }

    /// What the offer of the launch `launch` in the drive `drive` waits on,
    /// with its lease, as the last look at the drive's offers left it.
    pub(crate) fn left_of(&self, drive: &str, launch: &str) -> Vec<(i64, String)> {
        let left = self.kept.takes_left.lock();
        let left = left.unwrap_or_else(PoisonError::into_inner);
        let of_drive = left.get(drive).into_iter().flatten();
        of_drive
            .filter(|(of, _, _)| of == launch)
            .map(|(_, lease, words)| (*lease, words.clone()))
            .collect()
    }

    /// The place whose id is `id`, where this computer registers it. Or why
    /// its own store cannot be read. Its records are read again only where
    /// their count moved.
    fn registered_as(&self, id: &str) -> Result<Option<Registered>, String> {
        let host = self.drives.host_records();
        let registered = || {
            let registered = self.kept.registered.lock();
            registered.unwrap_or_else(PoisonError::into_inner)
        };
        let known = registered().get(id).cloned();
        if let Some((count, of)) = known {
            if host.record_count(id)? == count {
                return Ok(of);
            }
        }
        let records = host.records_of(id)?;
        let last = records.iter().rev().find_map(|record| match record {
            host_store::Event::PlaceRegistered(of) => Some(Some((
                of.drive_id.to_string(),
                PlaceId::new(of.path.to_string()),
                of.repository_path.to_string(),
            ))),
            host_store::Event::PlaceUnregistered(_) => Some(None),
            _ => None,
        });
        let of = last.flatten().map(|(drive, place, repository)| Registered {
            id: id.to_string(),
            drive,
            place,
            repository,
        });
        let known = (records.len() as u64, of.clone());
        registered().insert(id.to_string(), known);
        Ok(of)
    }

    /// The drive and the path of the place whose id is `id`, where this
    /// computer registers it, as [`Joined::registered_as`] reads them.
    pub(crate) fn registration_of(&self, id: &str) -> Result<Option<(String, PlaceId)>, String> {
        Ok(self.registered_as(id)?.map(|of| (of.drive, of.place)))
    }

    /// The place at `place` that this computer registers. Or why its own
    /// store cannot be read.
    fn find(&self, place: &PlaceId) -> Result<Option<Registered>, String> {
        match self.drives.host_records().registered_at(&place.0)? {
            Some(id) => self.registered_as(&id),
            None => Ok(None),
        }
    }

    /// The state of `of` from its events as the stores hold them now. None
    /// where the store of its drive holds no launch of it. Or why a store
    /// cannot be read.
    ///
    /// A write puts the computer's own events before the drive's, so the
    /// drive's are read first: whatever a read across a write finds of the
    /// drive's, it finds what the computer's own store says of it too.
    ///
    /// A place that this process holds is asked for the count of its events
    /// alone, and they are taken only where it moved.
    fn state_of(&self, of: &Registered) -> Result<Option<Kept>, String> {
        let (drive, host) = (self.drives.store(&of.drive), self.drives.host_records());
        let held = self.kept.lock().get(&of.id).cloned();
        if let Some(kept) = held {
            let count = drive.event_count(&of.id)? + host.record_count(&of.id)?;
            if kept.version == count {
                return Ok(Some(kept));
            }
        }
        let events = drive.events_of(&of.id)?;
        let records = host.records_of(&of.id)?;
        let version = (events.len() + records.len()) as u64;
        let before = self.kept.lock().get(&of.id).cloned();
        if let Some(kept) = before.as_ref().filter(|kept| kept.version == version) {
            return Ok(Some(kept.clone()));
        }
        let materials = self.materials(&of.id);
        let built = PlaceState::build(&of.drive, &events, &records, &materials);
        materials.whole()?;
        let Some(mut state) = built else {
            return Ok(None);
        };
        take_up_lease(drive.as_ref(), &mut state);
        let seen = before.as_ref().map(|kept| kept.version);
        // What the process remembers of the place, from the turn whose events
        // now stand, or from the last read.
        match (self.kept.came(&of.id, version), before) {
            (Some(came), _) => changes::unsaid(&came.held, &mut state.held),
            (None, Some(before)) => changes::unsaid(&before.held, &mut state.held),
            (None, None) => {}
        }
        Ok(Some(self.kept.keep_read(&of.id, version, state, seen)))
    }

    /// The state of the place `id` as the events of the store of `drive`
    /// alone give it, whether or not this computer registers it; none where
    /// that store has no launch of it.
    pub(crate) fn stored(&self, drive: &str, id: &str) -> Result<Option<HeldState>, String> {
        let events = self.drives.store(drive).events_of(id)?;
        let built = PlaceState::build(drive, &events, &[], &self.materials(id));
        Ok(built.map(|state| state.held))
    }

    /// Every event of the place `place` that its drive's store holds, with the
    /// place's id there and what reads the materials that they name; none for
    /// a place that this computer does not register. Or why a store cannot be
    /// read.
    pub(crate) fn events_told(&self, place: &PlaceId) -> Result<Option<EventsTold>, String> {
        let Some(of) = self.find(place)? else {
            return Ok(None);
        };
        Ok(Some(EventsTold {
            events: self.drives.store(&of.drive).events_of(&of.id)?,
            materials: self.materials(&of.id),
            drive: of.drive,
            id: of.id,
        }))
    }

    /// The place's state from its events; none for a place that this
    /// computer does not register, one with no launch in its drive's store,
    /// or while a store cannot be read.
    pub fn read(&self, place: &PlaceId) -> Option<Read> {
        self.read_or_why(place).ok()?
    }

    /// [`Joined::read`], or why a store or a material cannot be read.
    pub fn read_or_why(&self, place: &PlaceId) -> Result<Option<Read>, String> {
        let Some(of) = self.find(place)? else {
            return Ok(None);
        };
        Ok(self.state_of(&of)?.map(|kept| Read {
            version: kept.version,
            state: kept.held,
        }))
    }

    /// The place's state with what its next events must name.
    pub fn place_state(&self, place: &PlaceId) -> Option<Arc<PlaceState>> {
        Some(self.state_of(&self.find(place).ok()??).ok()??.state)
    }

    /// The state of every place of this computer, in order of the places;
    /// none of a drive whose store cannot be read.
    pub fn read_every(&self) -> Vec<Read> {
        self.read_each(&self.registered().unwrap_or_default())
    }

    /// The state of each of `registered`. A place that it lacks keeps its
    /// memory, since it may have been launched after the list was read: a
    /// place leaves the memory only as this computer registers it no more
    /// ([`Joined::forget_place`]).
    fn read_each(&self, registered: &[Registered]) -> Vec<Read> {
        registered
            .iter()
            .filter_map(|of| {
                let kept = self.state_of(of).ok()??;
                Some(Read {
                    version: kept.version,
                    state: kept.held,
                })
            })
            .collect()
    }

    /// Every place's held state, each drive that holds one, a drive whose
    /// store cannot be read among them, and each place that does not read. A
    /// drive whose store does not open is no fault of a place of it.
    pub(crate) fn every_place(&self) -> EveryPlace {
        EveryPlace::of(self.find_every())
    }

    /// One reading of every place that this computer registers, in order of
    /// their paths, those whose records do not read first.
    pub(crate) fn find_every(&self) -> Vec<PlaceFound> {
        let (registered, unread) = self.registry().unwrap_or_default();
        let unread = unread
            .into_iter()
            .map(|(id, why)| PlaceFound::without_records(id, why));
        unread
            .chain(registered.iter().map(|of| self.found(of)))
            .collect()
    }

    /// When each place wakes.
    pub(crate) fn wakes(&self) -> &Wakes {
        &self.kept.wakes
    }

    /// Reads into memory every place that this computer registers, or, where
    /// that was done, each that did not read then. Gives each place that does
    /// not read, and why, but for one whose drive's store does not open. Where
    /// the computer's own store cannot be read, memory stays as it was.
    pub(crate) fn know_every(&self) -> Vec<Unread> {
        let found = match self.kept.wakes.unread() {
            Some(unread) => unread.iter().filter_map(|id| self.find_id(id)).collect(),
            None if self.registry().is_err() => return vec![],
            None => self.find_every(),
        };
        let unread = found.iter().filter(|found| found.held().is_none());
        self.kept
            .wakes
            .know(unread.map(|found| found.id.clone()).collect());
        EveryPlace::of(found).unread
    }

    /// Reads into memory the place that `name` names, its id in the stores or
    /// its path, where this computer registers it.
    pub(crate) fn read_named(&self, name: &str) {
        if self.find_id(name).is_none() {
            self.find_at(&PlaceId::new(name));
        }
    }

    /// The place whose id is `id` as the stores hold it now, none where this
    /// computer does not register it.
    pub(crate) fn find_id(&self, id: &str) -> Option<PlaceFound> {
        match self.registered_as(id) {
            Ok(of) => of.map(|of| self.found(&of)),
            Err(why) => Some(PlaceFound::without_records(id.to_string(), why)),
        }
    }

    /// The place at `place` as the stores hold it now, none where this
    /// computer registers none there or its own store does not read.
    pub(crate) fn find_at(&self, place: &PlaceId) -> Option<PlaceFound> {
        let of = self.find(place).ok()??;
        Some(self.found(&of))
    }

    fn found(&self, of: &Registered) -> PlaceFound {
        let state = match self.state_of(of) {
            Ok(Some(kept)) => FoundState::Held(kept.held),
            Ok(None) => FoundState::NotLaunched,
            Err(why) => FoundState::Unread {
                why,
                closed: self.drives.store(&of.drive).event_count("").is_err(),
            },
        };
        PlaceFound {
            id: of.id.clone(),
            drive: Some(of.drive.clone()),
            place: Some(of.place.clone()),
            state,
        }
    }

    /// Each drive that holds a place of this computer, in order of its id.
    pub fn drives(&self) -> BTreeSet<String> {
        let registered = self.registered().unwrap_or_default();
        registered.into_iter().map(|of| of.drive).collect()
    }

    /// Makes the place `next` with its launch, under `lease` where it is
    /// given. Or why not: a place stands at its path already, or a store
    /// refused it.
    pub fn launch(
        &self,
        next: &HeldState,
        lease: Option<&LeaseFacts>,
        writes: Writes,
    ) -> Result<u64, String> {
        let id = crate::drive::store_id(next.trace.as_ref())
            .ok_or_else(|| format!("the launch of {} named no trace", next.place.id))?;
        self.speaks(crate::drive::drive_of(&next.place))?;
        let launch = self.kept.launch_at(&next.place.id);
        let one = launch.lock().unwrap_or_else(PoisonError::into_inner);
        self.let_go_unlaunched(&next.place.id, &writes)?;
        if self.find(&next.place.id)?.is_some() {
            return Err(format!("the place {} already stands", next.place.id));
        }
        // A submission that waits is the place's wait on its caller, which a
        // record can leave to be read.
        let mut read = None;
        let waits = next.phase == Phase::Live && next.submission.waiting.is_some();
        if waits && next.waiting.is_none() {
            let next = read.insert(next.clone());
            crate::held::refresh_waiting(next, writes.now, None);
        }
        let next = read.as_ref().unwrap_or(next);
        let params = next.place.params.as_ref();
        let params = params.and_then(|path| self.store.read_file(&next.place.id, path));
        let materials = self.materials(&id);
        let given = given(&materials, next, &writes, self.of_place(next));
        let turn = changes::launch(next, lease, params.as_deref(), given)?;
        let (mut state, written) = turn.done();
        changes::unsaid(next, &mut state.held);
        let version = state.written;
        // The first turn of the place, which can come before this launch goes
        // on, finds what the launch made.
        self.kept.forget(&id);
        let begun = state.acts.iter().map(|act| act.id.clone()).collect();
        self.kept.begin(&id, begun, &state.acts);
        self.kept.expect(&id, 0, state.clone());
        let with = writes.with.clone();
        let drive = crate::drive::drive_of(&next.place);
        if let Err(why) = self.commit(&id, drive, written, with) {
            self.kept.forget(&id);
            // What this leaves goes before the next launch or start.
            let _ = self.let_go_unlaunched(&next.place.id, &writes);
            return Err(why);
        }
        self.kept.keep(&id, version, state);
        drop(one);
        self.prove(&id);
        Ok(version)
    }

    /// Lets go of what a cut left of the places of `drive`, before a queue of
    /// that drive runs: a place whose launch was cut off between the two stores,
    /// and one whose launch was refused or whose worktree went and that lost
    /// its folders already (a-launch-makes-one-place-whole-or-leaves-nothing).
    /// A place that a launch of this process makes now stands.
    pub fn let_go_left(&self, drive: &str, writes: &Writes) -> Result<(), String> {
        for of in self.registered()? {
            if of.drive != drive {
                continue;
            }
            let launch = self.kept.launch_at(&of.place);
            let Ok(_one) = launch.try_lock() else {
                continue;
            };
            // A place whose events do not read is let go of by no guess.
            let Ok(events) = self.drives.store(&of.drive).events_of(&of.id) else {
                continue;
            };
            let Ok(records) = self.drives.host_records().records_of(&of.id) else {
                continue;
            };
            let cut = Registered::cut(&events, &records);
            if cut || over(&events) && self.lost(&of, &events, &records) {
                self.let_go(&of, writes)?;
            }
        }
        Ok(())
    }

    /// Lets go of the place at `place` where its launch was cut off between
    /// the two stores. A store that cannot be read leaves it.
    pub fn let_go_unlaunched(&self, place: &PlaceId, writes: &Writes) -> Result<(), String> {
        let Some(of) = self.find(place)? else {
            return Ok(());
        };
        let events = self.drives.store(&of.drive).events_of(&of.id);
        let records = self.drives.host_records().records_of(&of.id);
        match (events, records) {
            (Ok(events), Ok(records)) if Registered::cut(&events, &records) => {
                self.let_go(&of, writes)
            }
            _ => Ok(()),
        }
    }

    /// Whether the folder that holds what `events` name does not stand.
    fn lost(&self, of: &Registered, events: &[Event], records: &[host_store::Event]) -> bool {
        let materials = self.materials(&of.id);
        PlaceState::build(&of.drive, events, records, &materials);
        materials.lost()
    }

    /// Lets go of `of`, which has no queue: its folders go, and this computer
    /// registers it no more.
    fn let_go(&self, of: &Registered, writes: &Writes) -> Result<(), String> {
        self.remove_folder(&of.place);
        let event = host_store::Event::from(host_store::v1::PlaceUnregistered {
            at: rfc3339_of(writes.now).into(),
            cause: writes.cause.clone().into(),
            place: of.id.clone().into(),
        });
        self.drives.host_records().record(&[event])?;
        self.forget_place(&of.id);
        Ok(())
    }

    /// Removes the folder of the place at `place`. The one of its materials,
    /// by which its events read, stays until [`Joined::forget_place`].
    pub(crate) fn remove_folder(&self, place: &PlaceId) {
        self.store.remove(place);
    }

    /// Forgets the place `id`, which its queue let go of, and removes the
    /// folder of its materials.
    /// The place `id` goes on under the lease `number` of its launch, which it
    /// took, so each later event of it names that number.
    pub(crate) fn goes_on_under(&self, id: &str, number: i64) {
        let mut all = self.kept.lock();
        let Some(kept) = all.get_mut(id) else {
            return;
        };
        if kept
            .state
            .lease
            .as_ref()
            .is_some_and(|of| of.number < number)
        {
            let mut state = PlaceState::clone(&kept.state);
            if let Some(lease) = state.lease.as_mut() {
                lease.number = number;
            }
            kept.state = Arc::new(state);
        }
    }

    pub(crate) fn forget_place(&self, id: &str) {
        self.store.remove(&PlaceId::new(id));
        self.kept.forget(id);
    }

    /// Removes the place at `place`, for a test that needs it gone with no
    /// act that ends it.
    pub fn remove(&self, place: &PlaceId, writes: &Writes) -> Result<(), String> {
        match self.find(place)? {
            Some(of) => self.let_go(&of, writes),
            None => {
                self.store.remove(place);
                Ok(())
            }
        }
    }

    /// What a store refused and this process tries again by itself.
    pub(crate) fn tried_again(&self) -> &Again {
        &self.kept.again
    }

    /// [`HeldStates::begun`].
    pub(crate) fn begun(&self, id: &str) -> BTreeSet<String> {
        self.kept.begun(id)
    }

    /// The secrets of the starts of every place that this process knows.
    pub(crate) fn live_secrets(&self) -> Arc<LiveSecrets> {
        self.kept.live_secrets()
    }

    /// The id in the stores of a place of this computer.
    pub fn id_of(&self, place: &PlaceId) -> Option<String> {
        Some(self.find(place).ok()??.id)
    }

    /// The id of the place that `next` fixes, or whose notes it is made
    /// from.
    fn of_place(&self, next: &HeldState) -> Option<String> {
        let fixes = next.place.fix_of.as_ref().map(|of| &of.place);
        let notes = next.place.notes_of.as_ref().map(|of| &of.place);
        self.id_of(fixes.or(notes)?)
    }

    fn speaks(&self, drive: &str) -> Result<(), String> {
        match self.drives.store(drive).speaks(DECIDED) {
            true => Ok(()),
            false => Err(format!(
                "the store of the drive {drive} does not take version {DECIDED} of flume's events"
            )),
        }
    }

    /// The place at `place` as its events stand, for one turn of it. None
    /// where [`Joined::read`] gives none.
    pub(crate) fn at(&self, place: &PlaceId) -> Result<Option<At>, String> {
        match self.find(place)? {
            Some(of) => self.at_of(&of),
            None => Ok(None),
        }
    }

    /// [`Joined::at`] of the place `id`, by its id in the stores.
    pub(crate) fn at_id(&self, id: &str) -> Result<Option<At>, String> {
        match self.registered_as(id)? {
            Some(of) => self.at_of(&of),
            None => Ok(None),
        }
    }

    pub(crate) fn places_of_drive(&self, drive: &str) -> Result<Vec<String>, String> {
        let places = self.registered()?.into_iter();
        Ok(places
            .filter(|of| of.drive == drive)
            .map(|of| of.id)
            .collect())
    }

    /// The id in the stores and the drive of the place at `place`.
    pub(crate) fn registered_at(
        &self,
        place: &PlaceId,
    ) -> Result<Option<(String, String)>, String> {
        Ok(self.find(place)?.map(|of| (of.id, of.drive)))
    }

    fn at_of(&self, of: &Registered) -> Result<Option<At>, String> {
        let Some(kept) = self.state_of(of)? else {
            return Ok(None);
        };
        Ok(Some(At {
            id: of.id.clone(),
            drive: of.drive.clone(),
            of_place: self.of_place(&kept.held),
            materials: self.materials(&of.id),
            kept,
        }))
    }

    /// Writes the change of the place from its state at the version `at` to
    /// `next`, or nothing where it moved on since.
    pub fn write_state(
        &self,
        place: &PlaceId,
        at: u64,
        next: &HeldState,
        writes: Writes,
    ) -> Result<Written, String> {
        match self.at(place)?.filter(|now| now.version() == at) {
            Some(at) => self.write(&at, at.changed(next, &writes)?, writes.with),
            None => Ok(Written::Moved),
        }
    }

    /// Holds the place `id`, as the last write left it, against the state
    /// that its events alone give, where the stores ask for it.
    fn prove(&self, id: &str) {
        if !self.drives.proves() {
            return;
        }
        let kept = self.kept.lock().get(id).cloned();
        let of = self.registered_as(id).unwrap_or_default();
        let (Some(kept), Some(of)) = (kept, of) else {
            return;
        };
        let events = self.drives.store(&of.drive).events_of(id);
        let records = self.drives.host_records().records_of(id);
        let (Ok(events), Ok(records)) = (events, records) else {
            return;
        };
        if (events.len() + records.len()) as u64 != kept.version {
            return;
        }
        let materials = self.materials(id);
        let mut told = PlaceState::build(&of.drive, &events, &records, &materials)
            .expect("a place that was written has a launch");
        changes::unsaid(&kept.held, &mut told.held);
        let mut lost = changes::differences(&told.held, &kept.held);
        let beside = |of: &PlaceState| {
            format!(
                "{:?} {:?} {:?} {:?} {:?} {:?}",
                of.runs, of.acts, of.setup, of.waits, of.run_ends, of.limits_told
            )
        };
        if beside(&told) != beside(&kept.state) {
            lost.push(format!(
                "beside: {} is not {}",
                beside(&told),
                beside(&kept.state)
            ));
        }
        assert!(
            lost.is_empty(),
            "the events of {} alone do not give its state: {}",
            of.place,
            lost.join("; ")
        );
    }

    /// Writes `changed`, which an engine with no queues decided on the place
    /// `at`: its events, and `with` after them in the same write. Nothing is
    /// written where the place moved on since. Or why a store refused it, and
    /// nothing of the change stands.
    pub(crate) fn write(
        &self,
        at: &At,
        changed: Changed,
        with: Vec<Event>,
    ) -> Result<Written, String> {
        self.speaks(&at.drive)?;
        let one = self.kept.writes.lock();
        let one = one.unwrap_or_else(PoisonError::into_inner);
        let stands = match self.find(&at.kept.held.place.id)? {
            Some(of) => self.state_of(&of)?,
            None => None,
        };
        if stands.map(|kept| kept.version) != Some(at.kept.version) {
            return Ok(Written::Moved);
        }
        self.kept
            .secrets
            .hold(&at.id, secrets_of(&changed.state.held));
        self.commit(&at.id, &at.drive, changed.written, with)?;
        let open = &changed.state.acts;
        let was = &at.kept.state.acts;
        let begun = open.iter().filter(|act| !was.contains(act));
        let begun = begun.map(|act| act.id.clone()).collect();
        self.kept.begin(&at.id, begun, open);
        let version = changed.state.written;
        self.kept.keep(&at.id, version, changed.state);
        drop(one);
        self.prove(&at.id);
        Ok(Written::Written { version })
    }

    /// Writes the texts that events of the place `id` name.
    pub(crate) fn write_materials(&self, id: &str, texts: &[Material]) -> Result<(), String> {
        let folder = PlaceId::new(id);
        for Material { text, .. } in texts {
            materials::write(&*self.store, &folder, text)?;
        }
        Ok(())
    }

    /// Commits what a turn wrote: its materials, then the events of this
    /// computer's own store, then those of the drive's, so nothing is named
    /// before it stands
    /// (an-act-is-done-only-after-its-event-is-committed).
    fn commit(
        &self,
        id: &str,
        drive: &str,
        written: crate::machine::turn::Written,
        with: Vec<Event>,
    ) -> Result<(), String> {
        self.write_materials(id, &written.materials)?;
        if !written.local.is_empty() {
            self.drives.host_records().record(&written.local)?;
        }
        let mut events = written.events;
        events.extend(with);
        if events.is_empty() {
            return Ok(());
        }
        self.drives.store(drive).commit(&events).map(|_| ())
    }

    /// Writes `next` as it stands, whatever stood at its path before: a
    /// place that a test needs in a state that acts would reach. Its trace
    /// is made from its path where it names none.
    pub fn put(&self, next: &HeldState, mut writes: Writes) -> Result<(), String> {
        let place = &next.place.id;
        // What each launch records, where the state names none, and the
        // time of the act that the state is at.
        let mut first = next.clone();
        // The place comes to a stage by its first start, or as it waits for
        // room or is refused before that.
        let comes_to = |stage: &StageHeld| {
            matches!(
                stage.state,
                StageState::WaitingForRoom | StageState::Refused
            )
        };
        let trace = materials::fingerprint(&place.0)[..32].to_string();
        let record = &mut first.place;
        record.token.get_or_insert_with(|| trace[..8].to_string());
        record.base_from.get_or_insert(BaseFrom::NoOrigin);
        record.recipients_from.get_or_insert(RecipientsFrom::Launch);
        if first
            .stages
            .iter()
            .all(|stage| stage.starts == 0 && stage.start.is_none() && !comes_to(stage))
        {
            first.current = None;
        }
        writes.now = match &first.phase {
            Phase::Gone { at, .. } => at.unwrap_or(writes.now),
            Phase::Tidied { at, .. } => *at,
            _ => writes.now,
        };
        // A state that another host's clock made stands from its own newest
        // time on.
        let times = first.stages.iter().flat_map(|stage| {
            let start = stage.start.as_ref();
            let sent = start.and_then(|start| start.prompt.sendings.last().copied());
            [
                stage.since,
                sent,
                start.map(|start| start.started_at),
                start.map(|start| start.last_head_move),
            ]
        });
        let ends = first.ends.iter().map(|end| Some(end.read_at));
        let waited = [first.submission.waiting_since];
        let newest = times.chain(ends).chain(waited).flatten().max();
        if matches!(first.phase, Phase::Live | Phase::Making { .. }) {
            writes.now = newest.unwrap_or_default().max(writes.now);
        }
        let stream = first.place.stream.name.clone();
        for stage in &mut first.stages {
            let Some(start) = &mut stage.start else {
                continue;
            };
            start.stream.get_or_insert_with(|| stream.clone());
            // An agent opened beside a pane opens in no session of its own.
            if start.settings.beside.is_none() {
                start.session.get_or_insert(SessionHeld {
                    name: None,
                    from: SessionFrom::Own,
                });
            }
            if !matches!(stage.state, StageState::Delivered | StageState::Finished) {
                stage.counts.get_or_insert_with(|| start.counted());
            }
            if let Some(begun) = start.begun_at {
                stage.since.get_or_insert(begun);
                start.prompt.received_at.get_or_insert(begun);
            }
        }
        let next = &first.clone();
        let Some(at) = self.at(place)? else {
            let trace = materials::fingerprint(&place.0)[..32].to_string();
            first.trace.get_or_insert_with(|| TraceHeld {
                span: crate::machine::state::span_id(&trace),
                trace,
                from: writes.now,
                ended: None,
            });
            self.launch(&first, None, writes)?;
            return Ok(());
        };
        let changed = at.changed(next, &writes)?;
        match self.write(&at, changed, writes.with)? {
            Written::Written { .. } => Ok(()),
            Written::Moved => Err(format!("the place {place} moved while it was put")),
        }
    }

    /// Keeps the waits of the place's trace that are open, while the process
    /// runs.
    pub(crate) fn keep_waits(&self, place: &PlaceId, waits: Vec<WaitHeld>) {
        self.remember(place, |held| held.waits = waits);
    }

    /// Nobody in this process runs the setup of the place any more, though its
    /// act has no end: the store refused the write of that end. So the place's
    /// next settle runs it again.
    pub(crate) fn leave_setup(&self, place: &PlaceId) {
        let kept = self.kept.lock();
        let one = kept.iter().find(|(_, kept)| kept.held.place.id == *place);
        let Some((id, one)) = one else {
            return;
        };
        let others: Vec<_> = (one.state.acts.iter())
            .filter(|act| act.kind != SETUP)
            .cloned()
            .collect();
        self.kept.begin(id, vec![], &others);
    }

    /// Names no maker of the place any more, where it is still being made,
    /// so its next settle takes the making over. Only this process knows a
    /// place's maker, so it needs no store, which may be the one that
    /// refused the maker's write.
    pub(crate) fn let_go_making(&self, place: &PlaceId) {
        self.remember(place, |held| {
            if let Phase::Making { by } = &mut held.phase {
                by.clear();
            }
        });
    }

    /// Changes what this process alone knows of the place
    /// ([`changes::unsaid`]).
    fn remember(&self, place: &PlaceId, change: impl FnOnce(&mut HeldState)) {
        let mut kept = self.kept.lock();
        let one = kept
            .iter_mut()
            .find(|(_, kept)| kept.held.place.id == *place);
        let Some((id, one)) = one else {
            return;
        };
        let mut state = (*one.state).clone();
        change(&mut state.held);
        if state.held == one.state.held {
            return;
        }
        one.held = state.held.clone().into();
        one.state = Arc::new(state);
        self.kept.wakes.keeps(id, &one.held);
    }

    /// Removes the folder of a place that was not made, where none stands at
    /// its path and none is launched there now. Or why that is not known.
    pub fn forget(&self, place: &PlaceId) -> Result<(), String> {
        let launch = self.kept.launch_at(place);
        let Ok(_one) = launch.try_lock() else {
            return Ok(());
        };
        if self.find(place)?.is_none() {
            self.store.remove(place);
        }
        Ok(())
    }

    /// Keeps that the make of the place `id` was refused, so it made nothing,
    /// while no store took the end of its launch.
    pub(crate) fn keep_unmade(&self, id: &str) {
        let unmade = self.kept.unmade.lock();
        let mut unmade = unmade.unwrap_or_else(PoisonError::into_inner);
        unmade.insert(id.to_string());
    }

    /// Whether [`Joined::keep_unmade`] keeps the place `id`.
    pub(crate) fn unmade(&self, id: &str) -> bool {
        let unmade = self.kept.unmade.lock();
        unmade.unwrap_or_else(PoisonError::into_inner).contains(id)
    }

    /// The places of the repository at `repository` on `base` that this
    /// computer registers, whose events do not read here and whose work is
    /// not over, as their drives say. One whose drive cannot say is among
    /// them. One that this computer's own records do not say the path of goes
    /// by its short name, and by its base in whatever drive holds it.
    pub(crate) fn unread_on(&self, repository: &str, base: &str) -> Vec<PlaceId> {
        let (registered, unread) = self.registry().unwrap_or_default();
        let on_base = |facts: &PlaceFacts| facts.ended.is_none() && facts.launch.base == base;
        let of_repository = |of: &Registered| of.repository == repository;
        let stands_on = |of: &Registered| {
            let drive = self.drives.store(&of.drive);
            let opens = drive.event_count("").is_ok();
            opens
                && drive
                    .place(&of.id)
                    .map_or(true, |facts| facts.as_ref().is_some_and(on_base))
        };
        let by_id: Vec<PlaceId> = unread
            .iter()
            .filter_map(|(id, _)| self.facts_of(id).ok())
            .filter(|unread| on_base(&unread.facts))
            .map(|unread| PlaceId::new(unread.short()))
            .collect();
        let by_path = registered
            .iter()
            .filter(|of| of_repository(of) && self.state_of(of).is_err() && stands_on(of))
            .map(|of| of.place.clone());
        by_path.chain(by_id).collect()
    }

    /// What the drives say of the place `id`, which does not read here: the
    /// first drive of a place of this computer that holds it. Or why none does.
    pub(crate) fn facts_of(&self, id: &str) -> Result<UnreadPlace, String> {
        let mut drives = self.drives();
        drives.insert(LOCAL_DRIVE.to_string());
        let mut whys = vec![];
        for drive in drives {
            match self.drives.store(&drive).place(id) {
                Ok(Some(facts)) => return Ok(UnreadPlace { drive, facts }),
                Ok(None) => {}
                Err(why) => whys.push(why),
            }
        }
        match whys.is_empty() {
            true => Err(format!("no drive that is open here holds the place {id}")),
            false => Err(whys.join("; ")),
        }
    }

    /// [`Joined::facts_of`] of the place that this computer holds at `place`.
    pub(crate) fn unread_at(&self, place: &PlaceId) -> Result<UnreadPlace, String> {
        match self.drives.host_records().registered_at(&place.0)? {
            Some(id) => self.facts_of(&id),
            None => Err(format!("no place {place} stands on this host")),
        }
    }

    /// Keeps `closing`, the end of a close of an agent of `place` that no
    /// store took, for the place's next settle to say again.
    pub(crate) fn owes_close(&self, place: &PlaceId, closing: Closing) {
        let owed = self.kept.closes.lock();
        let mut owed = owed.unwrap_or_else(PoisonError::into_inner);
        owed.push((place.clone(), closing));
    }

    /// The ends of closes that `place` still owes its store, each once.
    pub(crate) fn closes_owed(&self, place: &PlaceId) -> Vec<Closing> {
        let owed = self.kept.closes.lock();
        let mut owed = owed.unwrap_or_else(PoisonError::into_inner);
        let (of_place, rest): (Vec<_>, Vec<_>) = owed.drain(..).partition(|(at, _)| at == place);
        *owed = rest;
        of_place.into_iter().map(|(_, closing)| closing).collect()
    }

    pub fn folder(&self, place: &PlaceId) -> String {
        self.store.folder(place)
    }

    pub fn made(&self, place: &PlaceId) -> Vec<String> {
        self.store.made(place)
    }

    pub fn write_file(&self, place: &PlaceId, path: &str, text: &str) -> Result<(), String> {
        self.store.write_file(place, path, text)
    }

    pub fn write_link(&self, place: &PlaceId, path: &str, target: &str) -> Result<(), String> {
        self.store.write_link(place, path, target)
    }

    /// A file of the place's own folder written once: none once written,
    /// and the text that stands where a file does, writing nothing.
    pub fn create_file(
        &self,
        place: &PlaceId,
        path: &str,
        text: &str,
    ) -> Result<Option<String>, String> {
        self.store.create_file(place, path, text)
    }

    /// A file of the place's own folder as it stands, none where it is
    /// absent or outside the folder.
    pub fn read_file(&self, place: &PlaceId, path: &str) -> Option<String> {
        self.store.read_file(place, path)
    }

    /// The computer's own document under `key`; none where none stands, or
    /// while it cannot be read.
    pub fn read_host(&self, key: &HostKey) -> Option<HostVersioned> {
        self.read_host_or_why(key).ok()?
    }

    /// [`Joined::read_host`], or why the computer's own store or a file
    /// cannot be read.
    pub fn read_host_or_why(&self, key: &HostKey) -> Result<Option<HostVersioned>, String> {
        let records = self.drives.host_records();
        self.kept.computer.read(&*records, &*self.store, key)
    }

    /// [`Joined::write_host_or_why`], a write that was refused answered as
    /// moved, since nothing of it stands.
    pub fn write_host(
        &self,
        key: &HostKey,
        at: Option<u64>,
        next: Option<&HostDocument>,
    ) -> Written {
        let written = self.write_host_or_why(key, at, next);
        written.unwrap_or(Written::Moved)
    }

    /// Writes the events that make `next` of the document under `key`, where
    /// it stands at the version `at`, or where none stands and `at` is none.
    /// Or why they are not written, and nothing of `next` stands
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    pub fn write_host_or_why(
        &self,
        key: &HostKey,
        at: Option<u64>,
        next: Option<&HostDocument>,
    ) -> Result<Written, String> {
        let (now, cause, home) = (self.clock)();
        // Read before the documents are held, since it reads every place.
        let program = self.program_of(next);
        let given = computer::Given {
            now,
            cause,
            program,
            known: Known {
                home,
                secrets: self.live_secrets().every(),
                ..Known::default()
            },
        };
        let records = self.drives.host_records();
        let documents = &self.kept.computer;
        let written = documents.write(&*records, &*self.store, key, at, next, &given)?;
        let changed = matches!(written, Written::Written { version } if Some(version) != at);
        if changed {
            self.kept.tell(Remembered::Host);
        }
        Ok(written)
    }

    /// The program of the start that reported the reading that `next` holds.
    fn program_of(&self, next: Option<&HostDocument>) -> Option<String> {
        let Some(HostDocument::Account(AccountDocument {
            reading: Some(reading),
            ..
        })) = next
        else {
            return None;
        };
        self.read_every().iter().find_map(|read| {
            let mut starts = read
                .state
                .stages
                .iter()
                .filter_map(|stage| stage.start.as_ref());
            let start = starts.find(|start| start.identity.to_string() == reading.agent)?;
            Some(start.program.clone())
        })
    }
}

#[cfg(test)]
#[path = "tests/joined.rs"]
mod tests;
