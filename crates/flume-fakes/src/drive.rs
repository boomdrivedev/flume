use crate::{lock, Log};
use flume_seams::{
    delivery_of, unanswered_of, ControlFacts, Controls, DriveStore, DriveStores, Event, MoveFacts,
    PlaceFacts, Places, StoreSync, LOCAL_DRIVE,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// The id of the store the fake is unless a test names another.
const LOCAL: &str = "flume_local";

/// The drive store seam: its events kept in order in memory, each
/// numbered by its place among every event it took, from 1, its places the
/// fold of them, each commit logged with the names of its events, each
/// event's version held to the versions the store speaks and each event
/// held to its version's file by `Event::fits`, as the profile holds it,
/// and the batch held against the places it names and the live controls of
/// its log by the guards of a repeated commit, before a commit is taken. It
/// gives its live controls from its log in commit order. It gives its own events of
/// version 4 after a number with those numbers
/// (a-reader-keeps-its-own-position). A test gives the versions the store
/// speaks, scripts the next commit's refusal, makes the store unreadable,
/// sets the store's sync, commits events as another host's copy of the
/// store, which it keeps in its order and never gives, and reads back every
/// commit, those refused among them
/// (each-tool-keeps-its-own-store-for-each-drive).
pub struct FakeDriveStore {
    id: String,
    state: Mutex<DriveState>,
    /// What runs once just before the next commit is decided, where a test
    /// gave it.
    before_commit: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    pub log: Log,
}

#[derive(Default)]
struct DriveState {
    /// Every event taken, in order; an event's number is its place here,
    /// from 1.
    events: Vec<Event>,
    /// The places in `events` of the events another host's copy of the
    /// store committed, which the store never gives as its own.
    others: BTreeSet<usize>,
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
            before_commit: Mutex::default(),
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

    /// `act` runs once, just before the next commit is decided, so a test
    /// meets a commit with another act.
    pub fn before_next_commit(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_commit).push(Box::new(act));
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
        let taken = state
            .admit(events)
            .unwrap_or_else(|why| panic!("the fake drive store refuses the seed: {why}"));
        state.events.extend(taken);
    }

    /// Commits `events` as another host's copy of the store committed
    /// them: numbered among every event the store took and kept in its
    /// order, never given by `deliveries`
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
    /// each with its number, as `deliveries` gives them, logging no call;
    /// why where the store cannot be read.
    pub fn delivery_events(&self, after: u64) -> Result<Vec<weir_delivery::Numbered>, String> {
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let mut given = vec![];
        for (at, event) in state.events.iter().enumerate() {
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
                event: read?,
            });
        }
        Ok(given)
    }

    /// Every event the store took, in order, another host's among them.
    pub fn events(&self) -> Vec<Event> {
        lock(&self.state).events.clone()
    }

    /// Every event the store took with its number, in order, another
    /// host's among them.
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

    /// Each live control of the log, in commit order, with each host's
    /// answer of it.
    fn controls(&self) -> Result<Vec<ControlFacts>, String> {
        self.log.push("controls");
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(Controls::of(&state.events, &state.events).controls())
    }

    fn deliveries(&self, after: u64) -> Result<Vec<weir_delivery::Numbered>, String> {
        self.log.push(format!("deliveries {after}"));
        self.delivery_events(after)
    }

    fn commit(&self, events: &[Event]) -> Result<u64, String> {
        let acts: Vec<Box<dyn FnOnce() + Send>> = lock(&self.before_commit).drain(..).collect();
        for act in acts {
            act();
        }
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
        let refused = scripted
            .or_else(|| state.unspoken(&self.id, events))
            .or_else(|| events.iter().find_map(|event| event.fits().err()));
        let admitted = match refused {
            Some(words) => Err(words),
            None => state.admit(events),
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
    /// The events of `events` that the guards of a repeated commit take,
    /// held against the places and the live controls of the store's log;
    /// why where either refuses the batch.
    fn admit(&self, events: &[Event]) -> Result<Vec<Event>, String> {
        let places = Places::admit(events, &Places::of(&self.events).places())?;
        Controls::admit(
            &places,
            &Controls::of(&self.events, &self.events).controls(),
        )
    }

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
    /// The versions each store speaks that a test gave them all, those
    /// opened later among them; flume-events' spoken versions otherwise.
    spoken: Mutex<Option<Vec<u32>>>,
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
            spoken: Mutex::default(),
        }
    }

    /// Every store open speaks the versions `versions` from now, and so
    /// does each opened later, until a test gives one of them its own.
    pub fn speak(&self, versions: &[u32]) {
        *lock(&self.spoken) = Some(versions.to_vec());
        for store in lock(&self.stores).values() {
            store.speak(versions);
        }
    }

    /// The fake store of `drive`, opened empty where none is open,
    /// speaking the versions the stores were given.
    pub fn open(&self, drive: &str) -> Arc<FakeDriveStore> {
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

    fn controls(&self) -> Result<Vec<ControlFacts>, String> {
        self.refused()
    }

    fn deliveries(&self, _: u64) -> Result<Vec<weir_delivery::Numbered>, String> {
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
            "v1.PlaceLaunched",
            json!({
                "place": "0af7651916cd43dd8448eb211c80319c",
                "lease": null,
                "name": "store-drives",
                "kind": "flume/fix@2",
                "repository": "madswan/atlas",
                "branch": "fix/store-drives",
                "base": "main",
                "launched_at": "2026-11-30T09:15:00Z"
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

    /// seam-fakes' "Numbers among every event": the fake numbers each
    /// event it takes among every event, another host's among them, and
    /// gives its own delivery events alone, with those numbers
    /// (a-reader-keeps-its-own-position).
    #[test]
    fn the_fake_drive_store_numbers_each_event_it_takes() {
        let store = FakeDriveStore::default();
        store.speak(&[1, 2, 4]);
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
        let given = store.deliveries(0).expect("read");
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
            .iter()
            .map(|numbered| numbered.number.get())
            .collect();
        assert_eq!(after, [4]);
        assert_eq!(store.numbered().len(), 4, "every event numbered");

        // A store that speaks no version 4 refuses a delivery's event.
        let unspoken = FakeDriveStore::default();
        unspoken.speak(&[1, 2]);
        let refused = unspoken
            .commit(&[delivery("fix--a/0a1b2c3d/over/dropped")])
            .expect_err("refused");
        assert!(refused.contains("version 4"), "{refused}");
        assert_eq!(unspoken.deliveries(0), Ok(vec![]));

        // A store that cannot be read says why.
        store.unreadable(Some("the store is shut"));
        assert_eq!(store.deliveries(0), Err("the store is shut".to_string()));
    }
}
