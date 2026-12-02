use crate::{lock, Log};
use flume_events::schema::check;
use flume_seams::{DriveStore, Event, Folded, HeldState, Phase};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// What makes the store each fake drive store made on this thread mirrors
/// its commits to.
type Mirrors = Arc<dyn Fn() -> Arc<dyn DriveStore> + Send + Sync>;

thread_local! {
    static MIRRORS: RefCell<Option<Mirrors>> = const { RefCell::new(None) };
    static MIRRORED: RefCell<Vec<String>> = const { RefCell::new(vec![]) };
}

/// Each fake drive store made on this thread from now mirrors each commit
/// it takes to a store `make` gives it, and holds each place the commit
/// names in that store equal to its own fold of the place; where `make` is
/// none, none mirrors. A profile's test runs the engine's scenarios through
/// it, so the profile's tables meet every event the engine makes.
pub fn mirror_with(make: Option<Mirrors>) {
    MIRRORS.with(|mirrors| *mirrors.borrow_mut() = make);
}

/// Each way a mirror disagreed with the fold on this thread since the
/// last call: a commit it refused, or a place it gave otherwise.
pub fn mirrored() -> Vec<String> {
    MIRRORED.with(|mirrored| std::mem::take(&mut *mirrored.borrow_mut()))
}

/// The id of the store the fake is unless a test names another.
const LOCAL: &str = "flume_local";

/// The drive store seam: its events kept in order in memory, each place the
/// one fold of its events, `HeldState::of`, each commit logged with the
/// names of its events, and each event held to its version's JSON Schema by
/// flume-events' check before a commit is taken. A test commits events to
/// set a place up, scripts the next commit's refusal or every commit of a
/// place's, makes the store unreadable, and reads back every commit, those
/// refused among them (each-tool-keeps-its-own-store-for-each-drive;
/// each-place-is-a-state-machine-built-from-its-events).
pub struct FakeDriveStore {
    id: String,
    state: Mutex<DriveState>,
    /// Acts run once, just before the next commit is decided, as another
    /// place's task commits meanwhile.
    before_commit: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    /// Acts run once, inside the next read of every place.
    during_places: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    /// The store each commit taken is mirrored to, where a test asked.
    mirror: Option<Arc<dyn DriveStore>>,
    /// Each subscription to the store's changes, told the ids of the
    /// places each commit taken changed, as a store's subscription tells.
    subscribers: Mutex<Vec<Subscriber>>,
    pub log: Log,
}

/// A subscription to a fake drive store's changes.
type Subscriber = Box<dyn Fn(Vec<String>) + Send + Sync>;

#[derive(Default)]
struct DriveState {
    events: Vec<Event>,
    /// Each place's events, by its id, in the order committed.
    of_place: BTreeMap<String, Vec<Event>>,
    /// Each place's fold, kept between reads and taking the events
    /// committed since.
    folds: BTreeMap<String, Folded>,
    /// Each launched place's id, in the order its launch was committed.
    launched: Vec<String>,
    /// The words the next commit is refused in, where a test scripted it.
    refuse_next: Option<String>,
    /// The words every commit is refused in, until a test lets them be
    /// taken again.
    refuse_every: Option<String>,
    /// The words every commit holding an event of a place is refused in,
    /// by the place, until a test lets them be taken again.
    refuse_place: BTreeMap<String, String>,
    /// The words the next commit holding an event of a name is refused
    /// in, by the name, once.
    refuse_named: BTreeMap<String, String>,
    /// The words every commit holding an event of a name is refused in, by
    /// the name, until a test lets them be taken again.
    refuse_every_named: BTreeMap<String, String>,
    /// Why the store cannot be read, where a test made it so.
    unreadable: Option<String>,
    /// Each commit asked, with whether it was taken.
    commits: Vec<(Vec<Event>, bool)>,
}

impl DriveState {
    /// Each event of the place `place`, in the order committed.
    fn of(&self, place: &str) -> Vec<Event> {
        self.of_place.get(place).cloned().unwrap_or_default()
    }

    /// Takes `events`, committed, in order.
    fn take(&mut self, events: &[Event]) {
        for event in events {
            self.events.push(event.clone());
            if let Some(place) = event.place() {
                if matches!(event, Event::LaunchAsked(_)) {
                    self.launched.push(place.to_string());
                }
                self.of_place
                    .entry(place.to_string())
                    .or_default()
                    .push(event.clone());
            }
        }
    }

    /// The place `place`, the fold of its events, `HeldState::of`, taken
    /// on from the events its fold took before.
    fn place(&mut self, place: &str) -> Option<HeldState> {
        let events = self.of_place.get(place)?;
        let fold = self.folds.entry(place.to_string()).or_default();
        for event in &events[fold.taken()..] {
            fold.take(event);
        }
        fold.state().cloned()
    }

    /// Each place that is not removed, in order of its id.
    fn places(&mut self) -> Vec<HeldState> {
        let ids: Vec<String> = self.of_place.keys().cloned().collect();
        ids.iter().filter_map(|id| self.place(id)).collect()
    }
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
            during_places: Mutex::default(),
            mirror: MIRRORS.with(|mirrors| mirrors.borrow().as_ref().map(|make| make())),
            subscribers: Mutex::default(),
            log: Log::default(),
        }
    }

    /// The commit `events`, taken, made in the mirror too, and each place
    /// it names held equal there to the fold.
    fn mirror(&self, events: &[Event]) {
        let Some(mirror) = &self.mirror else {
            return;
        };
        let mut disagreed = vec![];
        let names: Vec<&str> = events.iter().map(Event::name).collect();
        match mirror.commit(events) {
            Err(why) => disagreed.push(format!("the mirror refused {names:?}: {why}")),
            Ok(()) => {
                let places: BTreeSet<&str> = events.iter().filter_map(Event::place).collect();
                for place in places {
                    let folded = HeldState::of(&lock(&self.state).of(place));
                    match mirror.place(place) {
                        Ok(read) if read == folded => {}
                        Ok(read) => disagreed.push(format!(
                            "after {names:?} the mirror gives the place {place} as {read:?} and the fold as {folded:?}"
                        )),
                        Err(why) => disagreed.push(format!("the mirror's place {place}: {why}")),
                    }
                }
            }
        }
        MIRRORED.with(|mirrored| mirrored.borrow_mut().extend(disagreed));
    }

    /// `act` runs once, inside the next read of every place, before the
    /// store answers it, as time passes while a settle reads the places.
    pub fn during_next_places(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.during_places).push(Box::new(act));
    }

    /// `act` runs once, just before the next commit is decided.
    pub fn before_next_commit(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_commit).push(Box::new(act));
    }

    /// The next commit that holds an event named `name` is refused in
    /// `words`, once, taking none of its events.
    pub fn refuse_next_named(&self, name: &str, words: &str) {
        lock(&self.state)
            .refuse_named
            .insert(name.to_string(), words.to_string());
    }

    /// Every commit from now that holds an event named `name` is refused in
    /// `words`, taking none of its events, or taken again where none.
    pub fn refuse_every_named(&self, name: &str, words: Option<&str>) {
        let mut state = lock(&self.state);
        match words {
            Some(words) => {
                state
                    .refuse_every_named
                    .insert(name.to_string(), words.to_string());
            }
            None => {
                state.refuse_every_named.remove(name);
            }
        }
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

    /// Every commit from now that holds an event of the place `place` is
    /// refused in `words`, taking none of its events, or taken again where
    /// none.
    pub fn refuse_place(&self, place: &str, words: Option<&str>) {
        let mut state = lock(&self.state);
        match words {
            Some(words) => {
                state
                    .refuse_place
                    .insert(place.to_string(), words.to_string());
            }
            None => {
                state.refuse_place.remove(place);
            }
        }
    }

    /// The store cannot be read, for `reason`, or can again where none.
    pub fn unreadable(&self, reason: Option<&str>) {
        lock(&self.state).unreadable = reason.map(str::to_string);
    }

    /// Every event the store took, in order.
    pub fn every_event(&self) -> Vec<Event> {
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

    /// Each event's name of the place `place`, in the order committed.
    pub fn names(&self, place: &str) -> Vec<&'static str> {
        lock(&self.state)
            .of(place)
            .iter()
            .map(Event::name)
            .collect()
    }
}

impl FakeDriveStore {
    /// The name of each event the store took after the first `seen`.
    pub fn names_since(&self, seen: usize) -> Vec<String> {
        lock(&self.state)
            .events
            .iter()
            .skip(seen)
            .map(|event| {
                let mut json = event.json();
                if let Some(json) = json.as_object_mut() {
                    json.remove("place");
                    json.remove("lease");
                    json.remove("at");
                }
                format!(
                    "{} {}",
                    event.name(),
                    json.to_string().chars().take(160).collect::<String>()
                )
            })
            .collect()
    }

    /// Subscribes `tell` to the store's changes: after each commit taken,
    /// the ids of the places its events name, in the order first named, as
    /// a store's subscription gives them, whoever committed.
    pub fn subscribe(&self, tell: impl Fn(Vec<String>) + Send + Sync + 'static) {
        lock(&self.subscribers).push(Box::new(tell));
    }

    /// How many events the store took.
    pub fn count(&self) -> usize {
        lock(&self.state).events.len()
    }

    /// How many events the store took, and each place, by its id, that an
    /// event taken after the first `seen` names, in the order first named:
    /// the changes the store's subscription gives.
    pub fn changed_since(&self, seen: usize) -> (usize, Vec<String>) {
        let state = lock(&self.state);
        let mut changed: Vec<String> = vec![];
        for event in state.events.iter().skip(seen) {
            if let Some(place) = event.place() {
                if !changed.iter().any(|known| known == place) {
                    changed.push(place.to_string());
                }
            }
        }
        (state.events.len(), changed)
    }
}

impl DriveStore for FakeDriveStore {
    fn id(&self) -> &str {
        &self.id
    }

    fn commit(&self, events: &[Event]) -> Result<(), String> {
        let names: Vec<&str> = events.iter().map(Event::name).collect();
        self.log.push(format!("commit {}", names.join(" ")));
        let hooks: Vec<Box<dyn FnOnce() + Send>> = std::mem::take(&mut *lock(&self.before_commit));
        for hook in hooks {
            hook();
        }
        let mut state = lock(&self.state);
        let named = names
            .iter()
            .find_map(|name| state.refuse_named.remove(*name))
            .or_else(|| {
                names
                    .iter()
                    .find_map(|name| state.refuse_every_named.get(*name).cloned())
            });
        let told = events.iter().find_map(|event| {
            let place = event.place()?;
            state
                .refuse_place
                .get(place)
                .map(|words| format!("{words}: a commit of the place {place}"))
        });
        let scripted = named
            .or_else(|| state.refuse_next.take())
            .or_else(|| state.refuse_every.clone())
            .or(told);
        let refusal = scripted.or_else(|| events.iter().find_map(|event| check(event).err()));
        state.commits.push((events.to_vec(), refusal.is_none()));
        match refusal {
            Some(words) => Err(words),
            None => {
                state.take(events);
                drop(state);
                self.mirror(events);
                let mut changed: Vec<String> = vec![];
                for place in events.iter().filter_map(Event::place) {
                    if !changed.iter().any(|known| known == place) {
                        changed.push(place.to_string());
                    }
                }
                for tell in lock(&self.subscribers).iter() {
                    tell(changed.clone());
                }
                Ok(())
            }
        }
    }

    fn asked(&self, request: &str) -> Result<Option<String>, String> {
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(state
            .events
            .iter()
            .find(|event| event.json()["request"] == serde_json::json!(request))
            .and_then(Event::place)
            .map(str::to_string))
    }

    fn place(&self, place: &str) -> Result<Option<HeldState>, String> {
        self.log.push(format!("place {place}"));
        let mut state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(state.place(place))
    }

    fn places(&self) -> Result<Vec<HeldState>, String> {
        self.log.push("places");
        let hooks: Vec<Box<dyn FnOnce() + Send>> = std::mem::take(&mut *lock(&self.during_places));
        for hook in hooks {
            hook();
        }
        let mut state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(state.places())
    }

    /// The place at the location: one not tidied before one tidied, and
    /// the last launched of each.
    fn at(&self, location: &str) -> Result<Option<String>, String> {
        let mut state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let launched = state.launched.clone();
        let mut at: Vec<(bool, usize, String)> = state
            .places()
            .into_iter()
            .filter(|held| held.place.location_digest == location)
            .filter_map(|held| {
                let id = held.store_id()?.to_string();
                let order = launched.iter().rposition(|launched| *launched == id)?;
                let live = !matches!(held.phase, Phase::Tidied { .. });
                Some((live, order, id))
            })
            .collect();
        at.sort();
        Ok(at.pop().map(|(_, _, id)| id))
    }

    fn events(&self, place: &str) -> Result<Vec<Event>, String> {
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        Ok(state.of(place))
    }
}
