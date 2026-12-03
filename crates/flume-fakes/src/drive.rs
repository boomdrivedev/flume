use crate::{lock, Log};
use flume_events::schema::check;
use flume_seams::{unanswered_of, DriveStore, Event, MoveFacts, PlaceFacts, Places};
use std::sync::Mutex;

/// The id of the store the fake is unless a test names another.
const LOCAL: &str = "flume_local";

/// The drive store seam: its events kept in order in memory, its places
/// the fold of them, each commit logged with the names of its events, each
/// event held to its version's JSON Schema by flume-events' check, and the
/// batch held against the places it names by the guard of a repeated
/// commit, before a commit is taken. A test scripts the next commit's
/// refusal, makes the store unreadable, and reads back every commit, those
/// refused among them (each-tool-keeps-its-own-store-for-each-drive).
pub struct FakeDriveStore {
    id: String,
    state: Mutex<DriveState>,
    pub log: Log,
}

#[derive(Default)]
struct DriveState {
    events: Vec<Event>,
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
        let admitted = match scripted.or_else(|| events.iter().find_map(|event| check(event).err()))
        {
            Some(words) => Err(words),
            None => Places::admit(events, &held),
        };
        state.commits.push((events.to_vec(), admitted.is_ok()));
        let taken = admitted?;
        let count = taken.len() as u64;
        state.events.extend(taken);
        Ok(count)
    }
}
