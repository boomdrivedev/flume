use crate::{lock, Log};
use flume_events::schema::{event_schema, shared};
use flume_seams::{DriveStore, Event, PlaceFacts, Places};
use jsonschema::{Retrieve, Uri, Validator};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The id of the store of a host that is not attached.
const LOCAL: &str = "flume_local";

/// The drive store seam: its events kept in order in memory, its places
/// the fold of them, each commit logged with the names of its events, and
/// each event held to its version's JSON Schema, from flume-events' files
/// built in, before a commit is taken. A test scripts the next commit's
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

    /// The store cannot be read, for `reason`, or can again where none.
    pub fn unreadable(&self, reason: Option<&str>) {
        lock(&self.state).unreadable = reason.map(str::to_string);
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

/// Gives a version's shared definitions for the references to them.
struct Shared(Value);

impl Retrieve for Shared {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        if uri.path().as_str().ends_with("/shared.schema.json") {
            Ok(self.0.clone())
        } else {
            Err(format!("{uri} is no file of the version").into())
        }
    }
}

/// The validator of the event named `name`, its formats checked; or why
/// there is none.
fn validator(name: &str) -> Result<Validator, String> {
    let file = event_schema(name).ok_or_else(|| format!("{name} has no file in the schema"))?;
    let schema: Value = serde_json::from_str(file.text)
        .map_err(|error| format!("{}'s schema: {error}", file.file))?;
    let mut options = jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .should_validate_formats(true);
    if let Some(shared) = shared(file.version) {
        let shared: Value = serde_json::from_str(shared.text)
            .map_err(|error| format!("{}'s shared definitions: {error}", file.version))?;
        options = options.with_retriever(Shared(shared));
    }
    options
        .build(&schema)
        .map_err(|error| format!("{name}'s schema: {error}"))
}

/// Why `event` fails its version's JSON Schema, naming the event, its
/// place where it has one, and the JSON Pointer of each place it fails at;
/// none where it passes.
fn refused(event: &Event, validators: &mut BTreeMap<&'static str, Validator>) -> Option<String> {
    let name = event.name();
    if !validators.contains_key(name) {
        match validator(name) {
            Ok(validator) => {
                validators.insert(name, validator);
            }
            Err(why) => return Some(why),
        }
    }
    let json = event.json();
    let failures: Vec<String> = validators[name]
        .iter_errors(&json)
        .map(|error| {
            let at = error.instance_path().as_str().to_string();
            format!("at {} {error}", if at.is_empty() { "/" } else { &at })
        })
        .collect();
    if failures.is_empty() {
        return None;
    }
    let of = event
        .place()
        .map(|place| format!(" of the place {place}"))
        .unwrap_or_default();
    Some(format!(
        "{name}{of} fails its schema: {}",
        failures.join("; ")
    ))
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

    fn commit(&self, events: &[Event]) -> Result<(), String> {
        let names: Vec<&str> = events.iter().map(Event::name).collect();
        self.log.push(format!("commit {}", names.join(" ")));
        let mut state = lock(&self.state);
        let scripted = state
            .refuse_next
            .take()
            .or_else(|| state.refuse_every.clone());
        let mut validators = BTreeMap::new();
        let refusal = scripted.or_else(|| {
            events
                .iter()
                .find_map(|event| refused(event, &mut validators))
        });
        state.commits.push((events.to_vec(), refusal.is_none()));
        match refusal {
            Some(words) => Err(words),
            None => {
                state.events.extend(events.iter().cloned());
                Ok(())
            }
        }
    }
}
