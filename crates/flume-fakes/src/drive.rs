use crate::{lock, Log};
use flume_events::v10::CallType;
use flume_events::{Checker, Checkers, Refused};
use flume_seams::host_store as host;
use flume_seams::{
    close_requests_of, delivery_of, member_messages_of, unanswered_of, CloseRequestFacts,
    CommittedDeliveries, ControlFacts, Controls, DriveStore, DriveStores, Event, Halted,
    HostRecords, MemberMessageFacts, MergeRequestFacts, MergeRequests, MoveFacts, NumberedEvent,
    OfferFacts, Offers, PlaceFacts, Places, StoreSync, HOST_STORE, LAUNCH_AND_END_EVENTS,
    LOCAL_DRIVE,
};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::discriminant;
use std::sync::{Arc, Mutex};

/// The id of the store the fake is unless a test names another.
const LOCAL: &str = "flume_local";

/// The words that a caller ends with where a test stops flume host beside an
/// act.
pub const STOPS: &str = "flume host stops beside the act";

/// The version that places are decided in.
const DECIDED: u32 = 10;

/// Each version of flume's store but `version`, for a test that needs a
/// store that does not speak it.
pub fn every_version_but(version: u32) -> Vec<u32> {
    flume_seams::VERSIONS
        .iter()
        .copied()
        .filter(|held| *held != version)
        .collect()
}

/// The drive store seam: its events kept in order in memory, each
/// numbered by its place among every event it took, from 1, its places the
/// fold of them, each commit logged with the names of its events, each
/// event's version held to the versions the store speaks and each event
/// held to its version's file by `Event::fits`, as the profile holds it,
/// and the batch held against the places it names, the live controls and the
/// requests to merge of its log by the guards of a repeated commit, before a
/// commit is taken. It gives its live controls and its requests to merge
/// from its log in commit order. It gives its own events of
/// version 4 after a number with those numbers
/// (a-reader-keeps-its-own-position). A test gives the versions the store
/// speaks, scripts the next commit's refusal, makes the store unreadable,
/// sets the store's sync, commits events as another host's copy of the
/// store, which it keeps in its order and never gives as its own, and reads
/// back every commit, those refused among them
/// (each-tool-keeps-its-own-store-for-each-drive).
///
/// It gives each launch's offers, takes and declines of its own and every
/// other writer's settled events in its numbered order. A test may hold
/// its settling: its own commits then stay unsettled, in its copy, which
/// its places and its guard of a repeated commit read, and out of its
/// offers and its numbers, until the test lets it settle, when they are
/// numbered after every other writer's event taken meanwhile, as a sync's
/// rebase orders them (one-host-at-a-time-holds-a-launchs-numbered-lease).
///
/// It gives each launch and end of its settled events after a number, its
/// own and every other writer's, with those numbers, and none of its own
/// unsettled commits until the test lets them settle
/// (a-reader-keeps-its-own-position).
pub struct FakeDriveStore {
    id: String,
    state: Mutex<DriveState>,
    /// What runs once just before the next commit is decided, where a test
    /// gave it.
    before_commit: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    /// What runs once just before the next write of a place, which first asks
    /// whether the store speaks the version that places are decided in.
    before_write: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    /// What runs once just before the next write that holds an event of the
    /// computer's own of a name.
    before_record: Mutex<Vec<BeforeRecord>>,
    /// What runs after each read of a place's events, before it answers,
    /// until it says that it is done.
    after_events: Mutex<Option<Box<dyn FnMut() -> bool + Send>>>,
    /// What runs after each read of a place's records of the computer's own,
    /// before it answers, until it says that it is done.
    after_records: Mutex<Option<Box<dyn FnMut() -> bool + Send>>>,
    /// What runs once after the next list of the places that the computer
    /// registers is made and before it answers.
    after_registered: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    /// What runs once after the next read of the deliveries is made and
    /// before it answers, where a test gave it.
    after_deliveries: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    pub log: Log,
}

/// The checkers of the events that the fake stores were given so far, each
/// built once in a run of tests, as a real store's are while it is open.
struct Held {
    build: fn(&str) -> Result<Checker, Refused>,
    by_name: Mutex<BTreeMap<String, Arc<Checker>>>,
}

static OF_A_DRIVE: Held = Held::by(flume_events::checker);
static OF_THE_HOST: Held = Held::by(flume_events::host::checker);

impl Held {
    const fn by(build: fn(&str) -> Result<Checker, Refused>) -> Held {
        Held {
            build,
            by_name: Mutex::new(BTreeMap::new()),
        }
    }
}

impl Checkers for Held {
    fn checker(&self, name: &str) -> Result<Arc<Checker>, Refused> {
        let mut held = lock(&self.by_name);
        if let Some(checker) = held.get(name) {
            return Ok(checker.clone());
        }
        let checker = Arc::new((self.build)(name)?);
        held.insert(name.to_string(), checker.clone());
        Ok(checker)
    }
}

/// An event that the reads of one place's events look up by that place.
trait OfPlace {
    /// The place whose reads give the event; none for one that they give by
    /// another event, or never.
    fn of_place(&self) -> Option<&str>;

    /// Whether the reads of any place may give the event.
    fn of_any(&self) -> bool {
        false
    }
}

impl OfPlace for Event {
    fn of_place(&self) -> Option<&str> {
        match self {
            Event::MoveAnswered(answered) => Some(&answered.place),
            Event::QuestionWordsChanged(changed) => Some(&changed.place),
            event if event.version() == DECIDED => event.place(),
            _ => None,
        }
    }

    /// An answer of a live control names its place only by its ask.
    fn of_any(&self) -> bool {
        matches!(
            self,
            Event::LiveControlAsked(_) | Event::LiveControlAnswered(_)
        )
    }
}

impl OfPlace for host::Event {
    fn of_place(&self) -> Option<&str> {
        self.place()
    }
}

/// Events in their order, with where those of each place stand, so a read of
/// one place looks at no other's, as the real store's does. They change by
/// its own calls alone, each of which keeps that index.
struct InOrder<E> {
    events: Vec<E>,
    by_place: BTreeMap<String, Vec<usize>>,
    of_any: Vec<usize>,
}

impl<E> Default for InOrder<E> {
    fn default() -> Self {
        InOrder {
            events: vec![],
            by_place: BTreeMap::new(),
            of_any: vec![],
        }
    }
}

impl<E> std::ops::Deref for InOrder<E> {
    type Target = [E];

    fn deref(&self) -> &[E] {
        &self.events
    }
}

impl<E: OfPlace> InOrder<E> {
    fn push(&mut self, event: E) {
        let at = self.events.len();
        if event.of_any() {
            self.of_any.push(at);
        } else if let Some(place) = event.of_place() {
            match self.by_place.get_mut(place) {
                Some(of) => of.push(at),
                None => {
                    self.by_place.insert(place.to_string(), vec![at]);
                }
            }
        }
        self.events.push(event);
    }

    fn extend(&mut self, events: impl IntoIterator<Item = E>) {
        events.into_iter().for_each(|event| self.push(event));
    }

    /// Takes every event, and leaves none.
    fn take(&mut self) -> Vec<E> {
        std::mem::take(self).events
    }

    /// Puts `events` in the place of those that stand.
    fn put(&mut self, events: impl IntoIterator<Item = E>) {
        *self = InOrder::default();
        self.extend(events);
    }

    /// Keeps each event that `keeps` is true of, asked in their order.
    fn retain(&mut self, mut keeps: impl FnMut(&E) -> bool) {
        let events = self.take();
        self.put(events.into_iter().filter(|event| keeps(event)));
    }

    /// How many events a read of `place` gives; none where one that the read
    /// of any place may give stands, since only the read itself tells then.
    fn count(&self, place: &str) -> Option<usize> {
        let of = self.by_place.get(place).map_or(0, Vec::len);
        self.of_any.is_empty().then_some(of)
    }

    /// Each event that a read of `place` may give, in order.
    fn near(&self, place: &str) -> impl Iterator<Item = &E> {
        let of = self.by_place.get(place).into_iter().flatten();
        let mut at: Vec<usize> = of.chain(&self.of_any).copied().collect();
        at.sort_unstable();
        at.into_iter().map(|at| &self.events[at])
    }
}

#[derive(Default)]
struct DriveState {
    /// Every event taken, in order; an event's number is its place here,
    /// from 1.
    events: InOrder<Event>,
    /// The words that every commit with an event of a place is refused in,
    /// by the place's id, until a test lets them be taken again.
    refuse_place: BTreeMap<String, String>,
    /// Whether the refusal of a place's events ends once it was made.
    refuse_once: bool,
    /// Every event of the computer's own that the store took, in order.
    records: InOrder<host::Event>,
    /// The path of each place that `records` leave registered, by its id.
    standing: BTreeMap<String, String>,
    /// The words the next write of the computer's own events is refused in,
    /// where a test scripted it.
    refuse_records: Option<String>,
    /// The name of each event of the computer's own that is refused, with the
    /// words.
    refuse_recording: BTreeMap<String, String>,
    /// The places in `events` of the events another host's copy of the
    /// store committed, which the store never gives as its own.
    others: BTreeSet<usize>,
    /// The store's own commits that are not settled yet, in order, while a
    /// test holds its settling.
    unsettled: InOrder<Event>,
    /// Whether a test holds the store's settling.
    holding: bool,
    /// The versions of flume's store the store speaks, where a test gave
    /// them; every version flume-events gives otherwise.
    spoken: Option<Vec<u32>>,
    /// The words the next commit is refused in, where a test scripted it.
    refuse_next: Option<String>,
    /// How many commits stand before the one that is refused, and its words,
    /// where a test scripted it.
    refuse_after: Option<(usize, String)>,
    /// The words the next commit is answered in though its events stand,
    /// where a test scripted it.
    unheld_next: Option<String>,
    /// The words every commit is refused in, until a test lets them be
    /// taken again.
    refuse_every: Option<String>,
    /// The name of each event that every commit holding one is refused for,
    /// with the words, until a test lets them be taken again.
    refuse_holding: BTreeMap<String, String>,
    /// The end of a delivery's key and the words every commit holding that
    /// delivery is refused in, until a test lets them be taken again.
    refuse_delivery: Option<(String, String)>,
    /// Why the store cannot be read, where a test made it so.
    unreadable: Option<String>,
    /// Why the records of each place do not read, by its id.
    unreadable_places: BTreeMap<String, String>,
    /// The store's sync, where a test set one; a store with no backend
    /// otherwise.
    sync: Option<StoreSync>,
    /// Each commit asked, with whether it was taken.
    commits: Vec<(Vec<Event>, bool)>,
    /// Where flume host stops beside the next act of a kind, where a test
    /// set it, with the act once it began.
    stop: Option<(CallType, StopAt, Option<String>)>,
    /// Whether flume host stopped beside an act and is not back: what the
    /// stopped run still lets go of as it unwinds reaches no store.
    stopped: bool,
}

/// Where flume host stops beside an act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopAt {
    /// The act is decided and nothing of it is written.
    BeforeItsEvent,
    /// The event that begins it stands, and it has not run.
    BeforeItsRun,
    /// It has run, and nothing of how it came is written.
    BeforeItsEnd,
}

impl DriveState {
    /// Whether flume host stops at the commit of `events`: before it is
    /// taken where `taken` is false, and once it is otherwise.
    fn stops(&mut self, events: &[Event], taken: bool) -> bool {
        let Some((kind, at, began)) = &mut self.stop else {
            return false;
        };
        let begins = events.iter().find_map(|event| match event {
            Event::ExternalCallStarted(of) if discriminant(&of.call_type) == discriminant(kind) => {
                Some(of.call_id.to_string())
            }
            _ => None,
        });
        let stops = match (*at, taken) {
            (StopAt::BeforeItsEvent, false) | (StopAt::BeforeItsRun, true) => begins.is_some(),
            (StopAt::BeforeItsEnd, false) => events.iter().any(|event| match event {
                Event::ExternalCallFinished(of) => began.as_deref() == Some(of.call_id.as_str()),
                // A removal's worktree is written gone before the act ends.
                Event::WorktreeRemoved(of) => began.as_deref() == Some(of.call_id.as_str()),
                _ => false,
            }),
            _ => false,
        };
        if taken && began.is_none() {
            *began = begins;
        }
        if stops {
            self.stop = None;
            self.stopped = true;
        }
        stops
    }
}

/// The name of an event of the computer's own, and what runs once just
/// before the next write that holds one.
type BeforeRecord = (String, Box<dyn FnOnce() + Send>);

impl Default for FakeDriveStore {
    fn default() -> Self {
        FakeDriveStore::new(LOCAL)
    }
}

impl FakeDriveStore {
    /// An empty store of the id `id`.
    pub fn new(id: &str) -> FakeDriveStore {
        FakeDriveStore {
            id: id.to_string(),
            state: Mutex::default(),
            before_commit: Mutex::default(),
            before_write: Mutex::default(),
            before_record: Mutex::default(),
            after_registered: Mutex::default(),
            after_events: Mutex::default(),
            after_records: Mutex::default(),
            after_deliveries: Mutex::default(),
            log: Log::default(),
        }
    }

    /// The store speaks the versions `versions` of flume's store from now,
    /// and refuses a commit holding an event of any other; it speaks every
    /// version flume-events gives until a test calls it. A test that needs
    /// a store without a version gives it [`every_version_but`] that one.
    pub fn speak(&self, versions: &[u32]) {
        lock(&self.state).spoken = Some(versions.to_vec());
    }

    /// `act` runs after each read of a place's events, before it answers,
    /// until `act` says that it is done, so the reader goes on with events
    /// that `act` has made old.
    pub fn after_each_events(&self, act: impl FnMut() -> bool + Send + 'static) {
        *lock(&self.after_events) = Some(Box::new(act));
    }

    /// [`FakeDriveStore::after_each_events`], of the reads of what the
    /// computer's own store records of a place.
    pub fn after_each_records(&self, act: impl FnMut() -> bool + Send + 'static) {
        *lock(&self.after_records) = Some(Box::new(act));
    }

    /// `act` runs once, just after the next list of the places that the
    /// computer registers, so the reader goes on with a list that `act` has
    /// made old.
    pub fn after_next_registered(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.after_registered).push(Box::new(act));
    }

    /// flume host stops at `at` beside the next act of `kind`: the commit
    /// there ends its caller through [`Halted::end`].
    pub fn stop_beside(&self, kind: CallType, at: StopAt) {
        lock(&self.state).stop = Some((kind, at, None));
    }

    /// flume host is back after a stop beside an act.
    pub fn comes_back(&self) {
        lock(&self.state).stopped = false;
    }

    /// The next commit is refused in `words`, and takes nothing.
    pub fn refuse_next(&self, words: &str) {
        lock(&self.state).refuse_next = Some(words.to_string());
    }

    /// The commit after the next `count` is refused in `words`; the store
    /// takes every other. None of a later one where `words` are none. Whether
    /// the one scripted before still waits.
    pub fn refuse_after(&self, count: usize, words: Option<&str>) -> bool {
        let refused = words.map(|words| (count, words.to_string()));
        std::mem::replace(&mut lock(&self.state).refuse_after, refused).is_some()
    }

    /// Every commit with an event of the place `place` is refused in
    /// `words`, until they are none.
    pub fn refuse_place(&self, place: &str, words: Option<&str>) {
        let refused = &mut lock(&self.state).refuse_place;
        match words {
            Some(words) => refused.insert(place.to_string(), words.to_string()),
            None => refused.remove(place),
        };
    }

    /// `act` runs once, just before the next write of an event named `name`
    /// of the computer's own, as `v1.PlaceUnregistered`.
    pub fn before_next_record(&self, name: &str, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_record).push((name.to_string(), Box::new(act)));
    }

    /// The next write of the computer's own events is refused in `words`.
    pub fn refuse_next_record(&self, words: &str) {
        lock(&self.state).refuse_records = Some(words.to_string());
    }

    /// Every write from now of an event of the computer's own named `name` is
    /// refused in `words`, or taken again where none.
    pub fn refuse_recording(&self, name: &str, words: Option<&str>) {
        let refused = &mut lock(&self.state).refuse_recording;
        match words {
            Some(words) => refused.insert(name.into(), words.into()),
            None => refused.remove(name),
        };
    }

    /// Every event of the computer's own that the store took, in order.
    pub fn records(&self) -> Vec<host::Event> {
        lock(&self.state).records.to_vec()
    }

    /// The next commit's events stand, and it is answered as refused in
    /// `words`, as where the store does not hear in time that they are held.
    pub fn unheld_next(&self, words: &str) {
        lock(&self.state).unheld_next = Some(words.to_string());
    }

    /// Every commit from now is refused in `words`, or taken again where
    /// none.
    pub fn refuse_every(&self, words: Option<&str>) {
        lock(&self.state).refuse_every = words.map(str::to_string);
    }

    /// Every commit from now holding an event named `name`, as
    /// `v8.StageStarted`, is refused in `words`, or taken again where none;
    /// the store takes every other commit, but those of another name a test
    /// has refused.
    pub fn refuse_holding(&self, name: &str, words: Option<&str>) {
        let mut state = lock(&self.state);
        match words {
            Some(words) => state.refuse_holding.insert(name.into(), words.into()),
            None => state.refuse_holding.remove(name),
        };
    }

    /// Every commit from now holding a delivery whose key ends in `key`, as
    /// `submission/1/failed`, is refused in `words`, or taken again where
    /// none; the store takes every other commit.
    pub fn refuse_delivery(&self, key: &str, words: Option<&str>) {
        lock(&self.state).refuse_delivery = words.map(|words| (key.to_string(), words.to_string()));
    }

    /// `act` runs once, just before the next commit is decided, so a test
    /// meets a commit with another act.
    pub fn before_next_commit(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_commit).push(Box::new(act));
    }

    /// `act` runs once, after the next read of the deliveries is made and
    /// before it answers, so a test meets a read in flight with another
    /// act.
    pub fn after_next_deliveries(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.after_deliveries).push(Box::new(act));
    }

    /// The store cannot be read, for `reason`, or can again where none.
    pub fn unreadable(&self, reason: Option<&str>) {
        lock(&self.state).unreadable = reason.map(str::to_string);
    }

    /// What the computer records of the place `place` does not read, for
    /// `reason`, or does again where none.
    pub fn unreadable_place(&self, place: &str, reason: Option<&str>) {
        let mut state = lock(&self.state);
        match reason {
            Some(reason) => state
                .unreadable_places
                .insert(place.to_string(), reason.to_string()),
            None => state.unreadable_places.remove(place),
        };
    }

    /// The store's sync is `sync` from now; it has no backend until a test
    /// sets one.
    pub fn set_sync(&self, sync: StoreSync) {
        lock(&self.state).sync = Some(sync);
    }

    /// The store's own commits stay unsettled from now, in its copy and
    /// out of its offers, until [`FakeDriveStore::settle`].
    pub fn hold_settling(&self) {
        lock(&self.state).holding = true;
    }

    /// The store's own unsettled commits settle, numbered after every
    /// other writer's event taken meanwhile, and the store settles each of
    /// its own commits at once from now.
    pub fn settle(&self) {
        let mut state = lock(&self.state);
        state.holding = false;
        let unsettled = state.unsettled.take();
        state.events.extend(unsettled);
    }

    /// The store's own commits that are not settled yet, in order.
    pub fn unsettled(&self) -> Vec<Event> {
        lock(&self.state).unsettled.to_vec()
    }

    /// Commits `events` as a place's act would have, so a test's place
    /// stands in the store before it is read; panics where the store
    /// refuses them.
    pub fn seed(&self, events: &[Event]) {
        let mut state = lock(&self.state);
        let taken = state
            .admit(events)
            .unwrap_or_else(|why| panic!("the fake drive store refuses the seed: {why}"));
        state.events.extend(taken);
    }

    /// Puts each settled event the store holds in the form that `earlier`
    /// gives it, as an earlier flume wrote it, its number kept.
    pub fn write_as_earlier(&self, earlier: impl Fn(&Event) -> Event) {
        let mut state = lock(&self.state);
        let events = state.events.take();
        state.events.put(events.iter().map(earlier));
    }

    /// Takes away each settled event that `lost` is true of, asked in the
    /// store's order: what a flume that stopped earlier never wrote.
    pub fn lose(&self, lost: impl FnMut(&Event) -> bool) {
        let mut lost = lost;
        lock(&self.state).events.retain(|event| !lost(event));
    }

    /// Takes away each record of the computer's own that `lost` is true of, as
    /// one of a computer that was replaced.
    pub fn lose_records(&self, lost: impl Fn(&host::Event) -> bool) {
        let mut state = lock(&self.state);
        state.records.retain(|event| !lost(event));
        state.stand_again();
    }

    /// Commits `events` as another writer's copy of the store committed
    /// them, another host's or planning's, brought by the store's sync
    /// settled: numbered among every event the store took and kept in its
    /// order, before any of the store's own unsettled commits, never given
    /// by `deliveries`
    /// (a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed);
    /// panics where the store refuses them.
    pub fn commit_as_another_host(&self, events: &[Event]) {
        let mut state = lock(&self.state);
        let taken = state
            .admit(events)
            .unwrap_or_else(|why| panic!("the fake drive store refuses the events: {why}"));
        for event in taken {
            let at = state.events.len();
            state.others.insert(at);
            state.events.push(event);
        }
    }

    /// The events of version 4 the store's own copy took after `after`,
    /// each with its number, as `deliveries` gives them, logging no call:
    /// the settled ones, then its own unsettled commits, numbered after
    /// every settled event. Why where the store cannot be read.
    pub fn delivery_events(&self, after: u64) -> Result<CommittedDeliveries, String> {
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let mut given = vec![];
        for (at, event) in state.copy().enumerate() {
            let number = at as u64 + 1;
            if number <= after || state.others.contains(&at) {
                continue;
            }
            let Some(read) = delivery_of(event) else {
                continue;
            };
            given.push(weir_delivery::Numbered {
                number: weir_delivery::Number::new(number)
                    .map_err(|refused| refused.to_string())?,
                writer: "here".to_string(),
                event: read?,
            });
        }
        Ok(CommittedDeliveries {
            events: given,
            settled: state.events.len() as u64,
        })
    }

    /// Every event the store's copy holds, in order, another host's among
    /// them: each settled event, then its own unsettled commits.
    pub fn events(&self) -> Vec<Event> {
        lock(&self.state).copy().cloned().collect()
    }

    /// Every settled event the store took with its number, in order,
    /// another host's among them.
    pub fn numbered(&self) -> Vec<(u64, Event)> {
        lock(&self.state)
            .events
            .iter()
            .enumerate()
            .map(|(at, event)| (at as u64 + 1, event.clone()))
            .collect()
    }

    /// Each commit asked of the store, in order, with whether it was
    /// taken.
    pub fn commits(&self) -> Vec<(Vec<Event>, bool)> {
        lock(&self.state).commits.clone()
    }

    /// The commits the store took, each its events.
    pub fn taken(&self) -> Vec<Vec<Event>> {
        self.commits()
            .into_iter()
            .filter_map(|(events, taken)| taken.then_some(events))
            .collect()
    }
}

/// Says of each place that `commit` ends, or tidies, what of it the log
/// `held` leaves open then: a submission or a take that was queued and has no
/// end, and once it is tidied an act or a stage's run that has none. A later submission of the
/// same entry, or of the same request, is that submission still. What a drop
/// leaves in the merge queue is open there too, so the log says so.
fn left_open(held: &[&Event], commit: &[Event]) {
    for event in commit {
        let (Some(place), Some(ending)) = (event.place(), named(event)) else {
            continue;
        };
        if ending != "PlaceEnded" && ending != "PlaceCleanedUp" {
            continue;
        }
        let mut dropped = false;
        let mut open: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        for of in held.iter().filter(|of| of.place() == Some(place)) {
            let args = of.args();
            match named(of).unwrap_or_default() {
                "PlaceEnded" => dropped = args["outcome"] == "dropped",
                "SubmissionQueued" => {
                    open.retain(|_, earlier| {
                        !["merge_queue_number", "queue_request_id"]
                            .iter()
                            .any(|key| !args[*key].is_null() && args[*key] == earlier[*key])
                    });
                    open.insert(format!("submission {}", args["submission_number"]), args);
                }
                "SubmissionEnded" => {
                    open.remove(&format!("submission {}", args["submission_number"]));
                }
                "BaseMergeQueued" if ending == "PlaceCleanedUp" => {
                    open.insert(format!("take {}", args["base_merge_number"]), args);
                }
                "BaseMergeEnded" => {
                    open.remove(&format!("take {}", args["base_merge_number"]));
                }
                "ExternalCallStarted" if ending == "PlaceCleanedUp" => {
                    open.insert(format!("act {}", args["call_id"]), args);
                }
                "StageStarted" if ending == "PlaceCleanedUp" => {
                    open.insert(format!("run {}", args["run_id"]), args);
                }
                "StageEnded" | "StageStopped" => {
                    open.remove(&format!("run {}", args["run_id"]));
                }
                "ExternalCallFinished" => {
                    open.remove(&format!("act {}", args["call_id"]));
                }
                _ => {}
            }
        }
        for one in open.keys() {
            let queued = one.starts_with("submission") || one.starts_with("take");
            if !(dropped && queued) {
                crate::host::unsaid(format!("the {ending} of {place} leaves open: {one}"));
            }
        }
    }
}

/// The name of `event` without its version.
fn named(event: &Event) -> Option<&str> {
    event.name().split('.').nth(1)
}

impl FakeDriveStore {
    /// What `gives` makes of the events that the state of the place `place`
    /// is built from. Then what a test runs after such a read runs, as after
    /// a count of them.
    fn read_events<T>(
        &self,
        place: &str,
        gives: impl FnOnce(Vec<&Event>) -> T,
    ) -> Result<T, String> {
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let mut controls = BTreeSet::new();
        let near = state.events.near(place).chain(state.unsettled.near(place));
        let events: Vec<&Event> = near
            .filter(|event| match event {
                Event::LiveControlAsked(asked) => {
                    if let flume_seams::v1::ControlAct::Move { place: of, .. }
                    | flume_seams::v1::ControlAct::Reprioritise { place: of, .. } =
                        &asked.control
                    {
                        if **of == *place {
                            controls.insert(asked.id.to_string());
                        }
                    }
                    false
                }
                Event::LiveControlAnswered(answered) => controls.contains(&*answered.id.0),
                Event::MoveAnswered(answered) => *answered.place == *place,
                event => event.of_place() == Some(place),
            })
            .collect();
        let events = gives(events);
        drop(state);
        self.events_read();
        Ok(events)
    }

    /// Runs what a test runs after a read of a place's events.
    fn events_read(&self) {
        let act = lock(&self.after_events).take();
        if let Some(mut act) = act {
            if !act() {
                *lock(&self.after_events) = Some(act);
            }
        }
    }

    /// What `gives` makes of the records of the place `place` of the
    /// computer's own. Then what a test runs after such a read runs, as after
    /// a count of them.
    fn read_records<T>(
        &self,
        place: &str,
        gives: impl FnOnce(Vec<&host::Event>) -> T,
    ) -> Result<T, String> {
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        if let Some(reason) = state.unreadable_places.get(place) {
            return Err(reason.clone());
        }
        let records = gives(state.records.near(place).collect());
        drop(state);
        let act = lock(&self.after_records).take();
        if let Some(mut act) = act {
            if !act() {
                *lock(&self.after_records) = Some(act);
            }
        }
        Ok(records)
    }
}

impl DriveStore for FakeDriveStore {
    fn id(&self) -> &str {
        &self.id
    }

    fn places(&self) -> Result<Vec<PlaceFacts>, String> {
        self.log.push("places");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(Places::of(state.copy()).places())
    }

    fn places_of(&self, ids: &BTreeSet<String>) -> Result<Vec<PlaceFacts>, String> {
        let asked: Vec<&str> = ids.iter().map(String::as_str).collect();
        self.log.push(format!("places_of {}", asked.join(" ")));
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let places = Places::of(state.copy());
        Ok(ids
            .iter()
            .filter_map(|id| places.get(id).cloned())
            .collect())
    }

    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String> {
        self.log.push(format!("place {id}"));
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(Places::of(state.copy()).get(id).cloned())
    }

    fn events_of(&self, place: &str) -> Result<Vec<Event>, String> {
        self.log.push(format!("events_of {place}"));
        self.read_events(place, |events| events.into_iter().cloned().collect())
    }

    fn event_count(&self, place: &str) -> Result<u64, String> {
        self.log.push(format!("event_count {place}"));
        let state = lock(&self.state);
        let counts = (state.events.count(place), state.unsettled.count(place));
        if let (None, (Some(settled), Some(own))) = (&state.unreadable, counts) {
            drop(state);
            self.events_read();
            return Ok((settled + own) as u64);
        }
        drop(state);
        self.read_events(place, |events| events.len() as u64)
    }

    fn unanswered(&self) -> Result<Vec<MoveFacts>, String> {
        self.log.push("unanswered");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(unanswered_of(&Places::of(state.copy()).places()))
    }

    /// Each live control of the settled log, in its numbered order, with
    /// each host's answer of it that the store's copy holds, its own
    /// unsettled answers among them.
    fn controls(&self) -> Result<Vec<ControlFacts>, String> {
        self.log.push("controls");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(Controls::of(state.events.iter(), state.copy()).controls())
    }

    /// Each request to merge of the settled log, with each status of it
    /// that the store's copy holds, its own unsettled statuses among them.
    fn merge_requests(&self) -> Result<Vec<MergeRequestFacts>, String> {
        self.log.push("merge_requests");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let statuses = state
            .unsettled
            .iter()
            .filter(|event| matches!(event, Event::MergeStatusChanged(_)));
        Ok(MergeRequests::of(state.events.iter().chain(statuses)).requests())
    }

    /// The requests to close of the settled log.
    fn close_requests(&self) -> Result<Vec<CloseRequestFacts>, String> {
        self.log.push("close_requests");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(close_requests_of(state.events.iter()))
    }

    /// The members' messages of the settled log, each with an answer that the
    /// store's copy holds, its own unsettled answers among them.
    fn member_messages(&self) -> Result<Vec<MemberMessageFacts>, String> {
        self.log.push("member_messages");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let answers = state.unsettled.iter();
        let answers = answers.filter(|event| matches!(event, Event::MemberMessageAnswered(_)));
        Ok(member_messages_of(state.events.iter().chain(answers)))
    }

    fn deliveries(&self, after: u64) -> Result<CommittedDeliveries, String> {
        self.log.push(format!("deliveries {after}"));
        let given = self.delivery_events(after);
        let acts = std::mem::take(&mut *lock(&self.after_deliveries));
        for act in acts {
            act();
        }
        given
    }

    /// Each launch and end of the settled log after `after`, of every
    /// writer, numbered by its place there; none of its own unsettled
    /// commits.
    fn launches(&self, after: u64) -> Result<Vec<NumberedEvent>, String> {
        self.log.push(format!("launches {after}"));
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(state
            .events
            .iter()
            .enumerate()
            .map(|(at, event)| (at as u64 + 1, event))
            .filter(|(number, event)| {
                *number > after && LAUNCH_AND_END_EVENTS.contains(&event.name())
            })
            .map(|(number, event)| NumberedEvent {
                number,
                event: event.clone(),
            })
            .collect())
    }

    /// The offers that the store's settled events make, of every writer,
    /// in its numbered order; none of its own unsettled commits.
    fn offers(&self) -> Result<Vec<OfferFacts>, String> {
        self.log.push("offers");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(Offers::of(state.events.iter()).offers())
    }

    fn commit(&self, events: &[Event]) -> Result<u64, String> {
        let acts: Vec<Box<dyn FnOnce() + Send>> = lock(&self.before_commit).drain(..).collect();
        for act in acts {
            act();
        }
        let names: Vec<&str> = events.iter().map(Event::name).collect();
        self.log.push(format!("commit {}", names.join(" ")));
        let mut state = lock(&self.state);
        if state.stopped {
            return Err("flume host stopped".into());
        }
        if state.stops(events, false) {
            drop(state);
            Halted::end(STOPS);
        }
        let holding = state
            .refuse_holding
            .iter()
            .find(|(name, _)| events.iter().any(|event| event.name() == *name))
            .map(|(_, words)| words.clone());
        let delivery = state
            .refuse_delivery
            .clone()
            .filter(|(key, _)| {
                events
                    .iter()
                    .any(|event| matches!(event, Event::Delivery(one) if one.key.ends_with(key)))
            })
            .map(|(_, words)| words);
        let of_place = events
            .iter()
            .filter_map(Event::place)
            .find_map(|place| state.refuse_place.get(place).cloned());
        if of_place.is_some() && std::mem::take(&mut state.refuse_once) {
            state.refuse_place.clear();
        }
        let counted = match state.refuse_after.take() {
            Some((0, words)) => Some(words),
            waits => {
                state.refuse_after = waits.map(|(count, words)| (count - 1, words));
                None
            }
        };
        let scripted = state
            .refuse_next
            .take()
            .or(counted)
            .or(of_place)
            .or_else(|| state.refuse_every.clone())
            .or(holding)
            .or(delivery);
        let refused = scripted
            .or_else(|| state.unspoken(&self.id, events))
            .or_else(|| {
                events
                    .iter()
                    .find_map(|event| event.fits_by(&OF_A_DRIVE).err())
            });
        let admitted = match refused {
            Some(words) => Err(words),
            None => state.admit(events),
        };
        state.commits.push((events.to_vec(), admitted.is_ok()));
        let taken = Offers::of(state.copy()).admit(&admitted?);
        let count = taken.len() as u64;
        if state.holding {
            state.unsettled.extend(taken);
        } else {
            state.events.extend(taken);
        }
        left_open(&state.copy().collect::<Vec<_>>(), events);
        if state.stops(events, true) {
            drop(state);
            Halted::end(STOPS);
        }
        state.unheld_next.take().map_or(Ok(count), Err)
    }

    fn speaks(&self, version: u32) -> bool {
        if version == DECIDED {
            let acts: Vec<Box<dyn FnOnce() + Send>> = lock(&self.before_write).drain(..).collect();
            for act in acts {
                act();
            }
        }
        lock(&self.state).speaks(version)
    }

    fn sync(&self) -> Result<StoreSync, String> {
        self.log.push("sync");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(state.sync.clone().unwrap_or(StoreSync::NoBackend))
    }
}

impl HostRecords for FakeDriveStore {
    fn registered(&self) -> Result<Vec<String>, String> {
        self.log.push("registered");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let standing = state.standing.keys().cloned().collect();
        drop(state);
        let acts: Vec<Box<dyn FnOnce() + Send>> = lock(&self.after_registered).drain(..).collect();
        for act in acts {
            act();
        }
        Ok(standing)
    }

    fn registered_at(&self, path: &str) -> Result<Option<String>, String> {
        self.log.push(format!("registered_at {path}"));
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let mut each = state.standing.iter();
        Ok(each
            .find(|(_, at)| **at == path)
            .map(|(id, _)| id.to_string()))
    }

    fn records_of(&self, place: &str) -> Result<Vec<host::Event>, String> {
        self.log.push(format!("records_of {place}"));
        self.read_records(place, |records| records.into_iter().cloned().collect())
    }

    fn record_count(&self, place: &str) -> Result<u64, String> {
        self.log.push(format!("record_count {place}"));
        self.read_records(place, |records| records.len() as u64)
    }

    fn own_records(&self, after: u64) -> Result<Vec<(u64, host::Event)>, String> {
        self.log.push(format!("own_records {after}"));
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let own = state.records.iter().filter(|event| event.place().is_none());
        let numbered = (1..).zip(own.cloned());
        Ok(numbered.filter(|(number, _)| *number > after).collect())
    }

    fn record(&self, events: &[host::Event]) -> Result<(), String> {
        let acts: Vec<_> = lock(&self.before_record)
            .extract_if(.., |(name, _)| {
                events.iter().any(|event| event.name() == name.as_str())
            })
            .collect();
        for (_, act) in acts {
            act();
        }
        let mut state = lock(&self.state);
        if let Some(words) = state.refuse_records.take() {
            return Err(words);
        }
        let mut named = events.iter().map(host::Event::name);
        if let Some(words) = named.find_map(|name| state.refuse_recording.get(name)) {
            return Err(words.clone());
        }
        let refused = events
            .iter()
            .filter_map(host::Event::place)
            .find_map(|place| state.refuse_place.get(place).cloned());
        if let Some(words) = refused {
            if std::mem::take(&mut state.refuse_once) {
                state.refuse_place.clear();
            }
            return Err(words);
        }
        for event in events {
            event
                .check_by(&OF_THE_HOST)
                .map_err(|refused| refused.to_string())?;
        }
        state.records.extend(events.iter().cloned());
        for event in events {
            state.stand(event);
        }
        Ok(())
    }
}

impl DriveState {
    /// Takes what `event` registers, or lets go of.
    fn stand(&mut self, event: &host::Event) {
        match event {
            host::Event::PlaceRegistered(of) => {
                let (place, path) = (of.place.to_string(), of.path.to_string());
                self.standing.insert(place, path);
            }
            host::Event::PlaceUnregistered(of) => {
                self.standing.remove(&*of.place.0);
            }
            _ => {}
        }
    }

    /// Takes what the records register, once some of them went.
    fn stand_again(&mut self) {
        self.standing.clear();
        let records = std::mem::take(&mut self.records);
        for event in records.iter() {
            self.stand(event);
        }
        self.records = records;
    }

    /// Every event of the store's copy: each settled event, then its own
    /// unsettled commits.
    fn copy(&self) -> impl Iterator<Item = &Event> {
        self.events.iter().chain(self.unsettled.iter())
    }

    /// The events of `events` that the guards of a repeated commit take,
    /// held against the places, the live controls and the requests to merge
    /// of the store's copy; why where one of them refuses the batch.
    fn admit(&self, events: &[Event]) -> Result<Vec<Event>, String> {
        let places = Places::admit(events, &Places::of(self.copy()).places())?;
        let answers = Controls::admit(&places, &Controls::of(self.copy(), self.copy()).controls())?;
        MergeRequests::admit(&answers, &MergeRequests::of(self.copy()).requests())
    }

    /// Whether the store speaks the version `version`.
    fn speaks(&self, version: u32) -> bool {
        match &self.spoken {
            Some(spoken) => spoken.contains(&version),
            None => flume_seams::VERSIONS.contains(&version),
        }
    }

    /// The words that refuse `events`, naming the first of a version the
    /// store `id` does not speak and its place in the commit, as
    /// weir-resident's commit refuses it; none where the store speaks each.
    fn unspoken(&self, id: &str, events: &[Event]) -> Option<String> {
        let (at, event) = events
            .iter()
            .enumerate()
            .find(|(_, event)| !self.speaks(event.version()))?;
        Some(format!(
            "the store `{id}` refused the commit, as its event `{}`, `{}`, is of version {} of the store's schema, which it does not speak; it took none of its events",
            at + 1,
            event.name(),
            event.version()
        ))
    }
}

/// The stores of the drives a test opens, each the fake drive store of
/// its own drive, `flume_<drive>`, which keeps its own events; `local`'s
/// open in each. A drive with no fake store is refused at each read and
/// commit, its words naming the drive
/// (each-tool-keeps-its-own-store-for-each-drive).
///
/// The fake store of the host, `flume_host`, is open in each too, given by
/// `host` and listed as no drive
/// (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host,
/// a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub struct FakeDriveStores {
    stores: Mutex<BTreeMap<String, Arc<FakeDriveStore>>>,
    /// The fake store of the host, which no list of the drives holds.
    host: Arc<FakeDriveStore>,
    /// The versions each store speaks that a test gave them all, those
    /// opened later among them; every version flume-events gives
    /// otherwise.
    spoken: Mutex<Option<Vec<u32>>>,
    /// Why the list of the drives cannot be read, while a test has it so.
    unlisted: Mutex<Option<String>>,
}

impl Default for FakeDriveStores {
    fn default() -> Self {
        FakeDriveStores::with_local(Arc::new(FakeDriveStore::default()))
    }
}

impl FakeDriveStores {
    /// The stores with `local`'s alone open among the drives, as `local`,
    /// beside an empty fake store of the host.
    pub fn with_local(local: Arc<FakeDriveStore>) -> FakeDriveStores {
        FakeDriveStores {
            stores: Mutex::new(BTreeMap::from([(LOCAL_DRIVE.to_string(), local)])),
            host: Arc::new(FakeDriveStore::new(&format!("flume_{HOST_STORE}"))),
            spoken: Mutex::default(),
            unlisted: Mutex::default(),
        }
    }

    /// The list of the drives cannot be read, for `reason`, or can again
    /// where none; each store is read as before.
    pub fn unlisted(&self, reason: Option<&str>) {
        *lock(&self.unlisted) = reason.map(str::to_string);
    }

    /// Every store open, the store of the host among them, speaks the
    /// versions `versions` from now, and so does each opened later, until
    /// a test gives one of them its own.
    pub fn speak(&self, versions: &[u32]) {
        *lock(&self.spoken) = Some(versions.to_vec());
        for store in lock(&self.stores).values() {
            store.speak(versions);
        }
        self.host.speak(versions);
    }

    /// The fake store of `drive`, opened empty where none is open,
    /// speaking the versions the stores were given; the fake store of the
    /// host for `host`.
    pub fn open(&self, drive: &str) -> Arc<FakeDriveStore> {
        if drive == HOST_STORE {
            return self.host();
        }
        let spoken = lock(&self.spoken).clone();
        lock(&self.stores)
            .entry(drive.to_string())
            .or_insert_with(|| {
                let store = FakeDriveStore::new(&format!("flume_{drive}"));
                if let Some(versions) = &spoken {
                    store.speak(versions);
                }
                Arc::new(store)
            })
            .clone()
    }

    /// Opens the store of `drive` again: a new empty store of the drive in
    /// place of the one that was open.
    pub fn open_again(&self, drive: &str) -> Arc<FakeDriveStore> {
        lock(&self.stores).remove(drive);
        self.open(drive)
    }

    /// The fake store of `drive`, where one is open; the fake store of the
    /// host for `host`.
    pub fn get(&self, drive: &str) -> Option<Arc<FakeDriveStore>> {
        if drive == HOST_STORE {
            return Some(self.host());
        }
        lock(&self.stores).get(drive).cloned()
    }

    /// The fake store of `local`.
    pub fn local(&self) -> Arc<FakeDriveStore> {
        self.open(LOCAL_DRIVE)
    }

    /// The fake store of the host, `flume_host`, which holds each message
    /// to a role's address
    /// (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host).
    pub fn host(&self) -> Arc<FakeDriveStore> {
        self.host.clone()
    }

    /// `act` runs once, just before the next write of a place in any drive.
    pub fn before_next_write(&self, act: impl FnOnce() + Send + 'static) {
        let act = Arc::new(Mutex::new(Some(act)));
        for (_, store) in self.open_stores() {
            let act = act.clone();
            lock(&store.before_write).push(Box::new(move || {
                let act = lock(&act).take();
                if let Some(act) = act {
                    act();
                }
            }));
        }
    }

    /// Every write of the place `place` is refused in `words`, in each drive
    /// and in the store of the computer, until they are none.
    pub fn refuse_place(&self, place: &str, words: Option<&str>) {
        for (_, store) in self.open_stores() {
            store.refuse_place(place, words);
        }
        self.host.refuse_place(place, words);
    }

    /// Lets go of every event of the place `place`, in each drive and in the
    /// store of the computer.
    pub fn forget(&self, place: &str) {
        let stores = self.open_stores().into_iter().map(|(_, store)| store);
        for store in stores.chain([self.host.clone()]) {
            let state = &mut lock(&store.state);
            state.events.retain(|event| event.place() != Some(place));
            state.records.retain(|event| event.place() != Some(place));
            state.stand_again();
        }
    }

    /// The next write of the place `place` is refused in `words`, once.
    pub fn refuse_place_once(&self, place: &str, words: &str) {
        self.refuse_place(place, Some(words));
        for (_, store) in self.open_stores() {
            lock(&store.state).refuse_once = true;
        }
        lock(&self.host.state).refuse_once = true;
    }

    /// Each open fake store of a drive, by its drive, in order of the
    /// drive's id; never the store of the host
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    pub fn open_stores(&self) -> Vec<(String, Arc<FakeDriveStore>)> {
        lock(&self.stores)
            .iter()
            .map(|(drive, store)| (drive.clone(), store.clone()))
            .collect()
    }
}

impl DriveStores for FakeDriveStores {
    fn proves(&self) -> bool {
        true
    }

    fn host_records(&self) -> Arc<dyn HostRecords> {
        self.host()
    }

    fn store(&self, drive: &str) -> Arc<dyn DriveStore> {
        match self.get(drive) {
            Some(store) => store,
            None => Arc::new(Unopened::new(drive)),
        }
    }

    fn drives(&self) -> Result<Vec<String>, String> {
        if let Some(reason) = &*lock(&self.unlisted) {
            return Err(reason.clone());
        }
        Ok(lock(&self.stores).keys().cloned().collect())
    }
}

/// The store of a drive with no fake store: each read and commit refused,
/// naming the drive.
struct Unopened {
    id: String,
    drive: String,
}

impl Unopened {
    fn new(drive: &str) -> Unopened {
        Unopened {
            id: format!("flume_{drive}"),
            drive: drive.to_string(),
        }
    }

    fn refused<T>(&self) -> Result<T, String> {
        Err(format!(
            "no store of the drive {} is open: no fake store was opened for it",
            self.drive
        ))
    }
}

impl DriveStore for Unopened {
    fn id(&self) -> &str {
        &self.id
    }

    fn places(&self) -> Result<Vec<PlaceFacts>, String> {
        self.refused()
    }

    fn places_of(&self, _: &BTreeSet<String>) -> Result<Vec<PlaceFacts>, String> {
        self.refused()
    }

    fn place(&self, _: &str) -> Result<Option<PlaceFacts>, String> {
        self.refused()
    }

    fn unanswered(&self) -> Result<Vec<MoveFacts>, String> {
        self.refused()
    }

    fn controls(&self) -> Result<Vec<ControlFacts>, String> {
        self.refused()
    }

    fn merge_requests(&self) -> Result<Vec<MergeRequestFacts>, String> {
        self.refused()
    }

    fn deliveries(&self, _: u64) -> Result<CommittedDeliveries, String> {
        self.refused()
    }

    fn launches(&self, _: u64) -> Result<Vec<NumberedEvent>, String> {
        self.refused()
    }

    fn commit(&self, _: &[Event]) -> Result<u64, String> {
        self.refused()
    }

    fn sync(&self) -> Result<StoreSync, String> {
        self.refused()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(name: &str, args: serde_json::Value) -> Event {
        Event::read(name, args).unwrap_or_else(|why| panic!("{name}: {why}"))
    }

    fn launched() -> Event {
        event(
            "v3.PlaceLaunched",
            json!({
                "place": "0af7651916cd43dd8448eb211c80319c",
                "lease": null,
                "name": "store-drives",
                "kind": "flume/fix@2",
                "repository": "madswan/atlas",
                "branch": "fix/store-drives",
                "base": "main",
                "launched_at": "2026-11-30T09:15:00Z",
                "stream": "work",
                "priority": 5
            }),
        )
    }

    fn delivery(key: &str) -> Event {
        event(
            "v4.Delivery",
            json!({
                "format": "weir-delivery/3",
                "key": key,
                "readers": ["ops"],
                "message": "an end",
                "recorded_at": "2026-11-30T09:20:00Z",
                "expires_at": "2026-12-07T09:20:00Z"
            }),
        )
    }

    fn take(place: &str, host: &str) -> Event {
        flume_seams::lease_taken_event(
            "c0ffee00-1234-4abc-9def-0123456789ab",
            1,
            place,
            Some(host),
            "2026-12-11T09:30:00Z",
        )
    }

    /// seam-fakes' "Another writer's take settles first": while a test
    /// holds its settling, the fake keeps its own take in its copy and out
    /// of its offers, and once it settles, numbers it after another
    /// writer's take taken meanwhile
    /// (one-host-at-a-time-holds-a-launchs-numbered-lease).
    #[test]
    fn the_fake_drive_store_settles_its_commits_after_another_writers() {
        let store = FakeDriveStore::default();
        store.commit_as_another_host(&[event(
            "v1.LaunchOffered",
            json!({
                "launch": "c0ffee00-1234-4abc-9def-0123456789ab",
                "lease": 1,
                "expires_at": "2026-12-11T10:00:00Z",
                "repository": "acme/atlas",
                "kind": "flume/fix@2",
                "name": "store-drives",
                "brief": "Give each drive its store.",
                "base": "main",
                "stream": null,
                "priority": 0,
                "intent": null,
                "hold_submission": false
            }),
        )]);
        let own = "4bf92f3577b34da6a3ce929d0e0e4736";
        let other = "00f067aa0ba902b7a3ce929d0e0e4736";
        store.hold_settling();
        assert_eq!(store.commit(&[take(own, "a")]), Ok(1));
        store.commit_as_another_host(&[take(other, "b")]);
        let hosts = |store: &FakeDriveStore| -> Vec<(String, Option<String>)> {
            let offers = store.offers().expect("the offers");
            assert_eq!(offers.len(), 1);
            offers[0]
                .number(1)
                .map(|held| {
                    held.takes
                        .iter()
                        .map(|take| (take.place.clone(), take.host.clone()))
                        .collect()
                })
                .unwrap_or_default()
        };
        assert_eq!(hosts(&store), [(other.to_string(), Some("b".to_string()))]);
        assert_eq!(store.unsettled(), [take(own, "a")]);
        assert_eq!(store.events().len(), 3, "the copy holds the own take");
        assert_eq!(store.numbered().len(), 2, "the own take is not numbered");
        // The copy's take guards a second take of the lease by the host.
        assert_eq!(store.commit(&[take(other, "a")]), Ok(0));

        store.settle();
        assert_eq!(
            hosts(&store),
            [
                (other.to_string(), Some("b".to_string())),
                (own.to_string(), Some("a".to_string()))
            ]
        );
        let numbers: Vec<u64> = store.numbered().iter().map(|(number, _)| *number).collect();
        assert_eq!(numbers, [1, 2, 3]);
        assert!(store.unsettled().is_empty());

        // The store settles each own commit at once from now.
        let fresh = FakeDriveStore::default();
        fresh.commit(&[take(own, "c")]).expect("taken");
        assert_eq!(fresh.numbered().len(), 1);
    }

    /// The fake gives and counts each place's own events after each way that
    /// a test changes what it holds, the answer of a live control that names
    /// the place among them.
    #[test]
    fn the_fake_drive_store_finds_a_places_events_after_each_change() {
        const ONE: &str = "4bf92f3577b34da6a3ce929d0e0e4736";
        const OTHER: &str = "00f067aa0ba902b7a3ce929d0e0e4736";
        let answered = |place: &str, id: u32| {
            event(
                "v1.MoveAnswered",
                json!({
                    "id": format!("019ad3b0-1a00-7b11-8c22-{id:012}"),
                    "place": place,
                    "lease": null,
                    "done": true,
                    "words": null,
                    "host": null,
                    "at": "2026-11-30T09:30:02Z"
                }),
            )
        };
        let store = FakeDriveStore::default();
        let holds = |one: &[&Event], other: &[&Event]| {
            for (place, holds) in [(ONE, one), (OTHER, other)] {
                let given = store.events_of(place).expect("read");
                assert_eq!(given.iter().collect::<Vec<_>>(), holds, "{place}");
                assert_eq!(store.event_count(place), Ok(holds.len() as u64), "{place}");
            }
        };
        let (a, b, c) = (answered(ONE, 1), answered(OTHER, 2), answered(ONE, 3));
        lock(&store.state).events.extend([a.clone(), b.clone()]);
        holds(&[&a], &[&b]);
        store.hold_settling();
        lock(&store.state).unsettled.push(c.clone());
        holds(&[&a, &c], &[&b]);
        store.settle();
        holds(&[&a, &c], &[&b]);

        store.lose(|event| *event == a);
        holds(&[&c], &[&b]);
        let moved = answered(ONE, 2);
        store.write_as_earlier(|event| if *event == b { &moved } else { event }.clone());
        holds(&[&moved, &c], &[]);

        let asked = event(
            "v1.LiveControlAsked",
            json!({
                "id": "ctl-0001",
                "control": {"act": "move", "place": OTHER, "stream": "fast"},
                "at": "2026-11-30T09:02:00Z"
            }),
        );
        let done = event(
            "v1.LiveControlAnswered",
            json!({
                "id": "ctl-0001",
                "done": true,
                "words": null,
                "host": null,
                "at": "2026-11-30T09:02:05Z"
            }),
        );
        lock(&store.state).events.extend([asked, done.clone()]);
        holds(&[&moved, &c], &[&done]);
    }

    /// seam-fakes' "Numbers among every event": the fake numbers each
    /// event it takes among every event, another host's among them, and
    /// gives its own delivery events alone, with those numbers
    /// (a-reader-keeps-its-own-position).
    #[test]
    fn the_fake_drive_store_numbers_each_event_it_takes() {
        let store = FakeDriveStore::default();
        store.commit(&[launched()]).expect("the launch taken");
        store
            .commit(&[delivery(
                "fix--store-drives/0a1b2c3d/stage/code/1/delivered",
            )])
            .expect("the delivery taken");
        store.commit_as_another_host(&[delivery("fix--other/1b2c3d4e/stage/code/1/delivered")]);
        store
            .commit(&[event(
                "v4.Confirmation",
                json!({
                    "format": "weir-confirmation/3",
                    "key": "fix--store-drives/0a1b2c3d/stage/code/1/delivered",
                    "reader": "ops",
                    "at": "2026-11-30T09:30:00Z"
                }),
            )])
            .expect("the confirmation taken");
        let given = store.deliveries(0).expect("read").events;
        let numbers: Vec<(u64, &str)> = given
            .iter()
            .map(|numbered| (numbered.number.get(), numbered.event.name()))
            .collect();
        assert_eq!(numbers, [(2, "Delivery"), (4, "Confirmation")]);
        let weir_delivery::Event::Delivery(first) = &given[0].event else {
            panic!("the first is no delivery")
        };
        assert_eq!(
            first.key().as_str(),
            "fix--store-drives/0a1b2c3d/stage/code/1/delivered"
        );
        let after: Vec<u64> = store
            .deliveries(2)
            .expect("read")
            .events
            .iter()
            .map(|numbered| numbered.number.get())
            .collect();
        assert_eq!(after, [4]);
        assert_eq!(store.numbered().len(), 4, "every event numbered");

        // A store that speaks no version 4 refuses a delivery's event.
        let unspoken = FakeDriveStore::default();
        unspoken.speak(&every_version_but(4));
        let refused = unspoken
            .commit(&[delivery("fix--a/0a1b2c3d/over/dropped")])
            .expect_err("refused");
        assert!(refused.contains("version 4"), "{refused}");
        assert_eq!(unspoken.deliveries(0).expect("read").events, []);

        // A store that cannot be read says why.
        store.unreadable(Some("the store is shut"));
        assert_eq!(store.deliveries(0), Err("the store is shut".to_string()));
    }
}
