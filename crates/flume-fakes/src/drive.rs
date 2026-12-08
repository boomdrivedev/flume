use crate::{lock, Log};
use flume_seams::{
    unanswered_of, DriveStore, DriveStores, Event, MoveFacts, PlaceFacts, Places, StoreSync,
    LOCAL_DRIVE,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// The id of the store the fake is unless a test names another.
const LOCAL: &str = "flume_local";

/// The drive store seam: its events kept in order in memory, its places
/// the fold of them, each commit logged with the names of its events, each
/// event's version held to the versions the store speaks and each event
/// held to its version's file by `Event::fits`, as the profile holds it,
/// and the batch held against the places it names by the guard of a
/// repeated commit, before a commit is taken. A test gives the versions the
/// store speaks, scripts the next commit's refusal, makes the store
/// unreadable, sets the store's sync, and reads back every commit, those
/// refused among them (each-tool-keeps-its-own-store-for-each-drive).
pub struct FakeDriveStore {
    id: String,
    state: Mutex<DriveState>,
    pub log: Log,
}

#[derive(Default)]
struct DriveState {
    events: Vec<Event>,
    /// The versions of flume's store the store speaks, where a test gave
    /// them; flume-events' spoken versions otherwise.
    spoken: Option<Vec<u32>>,
    /// The words the next commit is refused in, where a test scripted it.
    refuse_next: Option<String>,
    /// The words every commit is refused in, until a test lets them be
    /// taken again.
    refuse_every: Option<String>,
    /// The name of an event and the words every commit holding one is
    /// refused in, until a test lets them be taken again.
    refuse_holding: Option<(String, String)>,
    /// Why the store cannot be read, where a test made it so.
    unreadable: Option<String>,
    /// The store's sync, where a test set one; a store with no backend
    /// otherwise.
    sync: Option<StoreSync>,
    /// Each commit asked, with whether it was taken.
    commits: Vec<(Vec<Event>, bool)>,
}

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
            log: Log::default(),
        }
    }

    /// The store speaks the versions `versions` of flume's store from now,
    /// and refuses a commit holding an event of any other; it speaks
    /// flume-events' spoken versions until a test calls it.
    pub fn speak(&self, versions: &[u32]) {
        lock(&self.state).spoken = Some(versions.to_vec());
    }

    /// The next commit is refused in `words`, and takes nothing.
    pub fn refuse_next(&self, words: &str) {
        lock(&self.state).refuse_next = Some(words.to_string());
    }

    /// Every commit from now is refused in `words`, or taken again where
    /// none.
    pub fn refuse_every(&self, words: Option<&str>) {
        lock(&self.state).refuse_every = words.map(str::to_string);
    }

    /// Every commit from now holding an event named `name`, as
    /// `v1.StageStarted`, is refused in `words`, or taken again where none;
    /// the store takes every other commit.
    pub fn refuse_holding(&self, name: &str, words: Option<&str>) {
        lock(&self.state).refuse_holding = words.map(|words| (name.to_string(), words.to_string()));
    }

    /// The store cannot be read, for `reason`, or can again where none.
    pub fn unreadable(&self, reason: Option<&str>) {
        lock(&self.state).unreadable = reason.map(str::to_string);
    }

    /// The store's sync is `sync` from now; it has no backend until a test
    /// sets one.
    pub fn set_sync(&self, sync: StoreSync) {
        lock(&self.state).sync = Some(sync);
    }

    /// Commits `events` as a place's act would have, so a test's place
    /// stands in the store before it is read; panics where the store
    /// refuses them.
    pub fn seed(&self, events: &[Event]) {
        let mut state = lock(&self.state);
        let held = Places::of(&state.events).places();
        let taken = Places::admit(events, &held)
            .unwrap_or_else(|why| panic!("the fake drive store refuses the seed: {why}"));
        state.events.extend(taken);
    }

    /// Every event the store took, in order.
    pub fn events(&self) -> Vec<Event> {
        lock(&self.state).events.clone()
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
        Ok(Places::of(&state.events).places())
    }

    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String> {
        self.log.push(format!("place {id}"));
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(Places::of(&state.events).get(id).cloned())
    }

    fn unanswered(&self) -> Result<Vec<MoveFacts>, String> {
        self.log.push("unanswered");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(unanswered_of(&Places::of(&state.events).places()))
    }

    fn commit(&self, events: &[Event]) -> Result<u64, String> {
        let names: Vec<&str> = events.iter().map(Event::name).collect();
        self.log.push(format!("commit {}", names.join(" ")));
        let mut state = lock(&self.state);
        let holding = state
            .refuse_holding
            .clone()
            .filter(|(name, _)| names.contains(&name.as_str()))
            .map(|(_, words)| words);
        let scripted = state
            .refuse_next
            .take()
            .or_else(|| state.refuse_every.clone())
            .or(holding);
        let held = Places::of(&state.events).places();
        let refused = scripted
            .or_else(|| state.unspoken(&self.id, events))
            .or_else(|| events.iter().find_map(|event| event.fits().err()));
        let admitted = match refused {
            Some(words) => Err(words),
            None => Places::admit(events, &held),
        };
        state.commits.push((events.to_vec(), admitted.is_ok()));
        let taken = admitted?;
        let count = taken.len() as u64;
        state.events.extend(taken);
        Ok(count)
    }

    fn speaks(&self, version: u32) -> bool {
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

impl DriveState {
    /// Whether the store speaks the version `version`.
    fn speaks(&self, version: u32) -> bool {
        match &self.spoken {
            Some(spoken) => spoken.contains(&version),
            None => flume_seams::SPOKEN.contains(&version),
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
pub struct FakeDriveStores {
    stores: Mutex<BTreeMap<String, Arc<FakeDriveStore>>>,
}

impl Default for FakeDriveStores {
    fn default() -> Self {
        FakeDriveStores::with_local(Arc::new(FakeDriveStore::default()))
    }
}

impl FakeDriveStores {
    /// The stores with `local`'s alone open, as `local`.
    pub fn with_local(local: Arc<FakeDriveStore>) -> FakeDriveStores {
        FakeDriveStores {
            stores: Mutex::new(BTreeMap::from([(LOCAL_DRIVE.to_string(), local)])),
        }
    }

    /// The fake store of `drive`, opened empty where none is open.
    pub fn open(&self, drive: &str) -> Arc<FakeDriveStore> {
        lock(&self.stores)
            .entry(drive.to_string())
            .or_insert_with(|| Arc::new(FakeDriveStore::new(&format!("flume_{drive}"))))
            .clone()
    }

    /// The fake store of `drive`, where one is open.
    pub fn get(&self, drive: &str) -> Option<Arc<FakeDriveStore>> {
        lock(&self.stores).get(drive).cloned()
    }

    /// The fake store of `local`.
    pub fn local(&self) -> Arc<FakeDriveStore> {
        self.open(LOCAL_DRIVE)
    }

    /// Each open fake store, by its drive, in order of the drive's id.
    pub fn open_stores(&self) -> Vec<(String, Arc<FakeDriveStore>)> {
        lock(&self.stores)
            .iter()
            .map(|(drive, store)| (drive.clone(), store.clone()))
            .collect()
    }
}

impl DriveStores for FakeDriveStores {
    fn store(&self, drive: &str) -> Arc<dyn DriveStore> {
        match self.get(drive) {
            Some(store) => store,
            None => Arc::new(Unopened::new(drive)),
        }
    }

    fn drives(&self) -> Result<Vec<String>, String> {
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

    fn place(&self, _: &str) -> Result<Option<PlaceFacts>, String> {
        self.refused()
    }

    fn unanswered(&self) -> Result<Vec<MoveFacts>, String> {
        self.refused()
    }

    fn commit(&self, _: &[Event]) -> Result<u64, String> {
        self.refused()
    }

    fn sync(&self) -> Result<StoreSync, String> {
        self.refused()
    }
}
