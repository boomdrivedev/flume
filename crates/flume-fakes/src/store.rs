use crate::{lock, Log};
use flume_seams::{PlaceId, Store};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The store seam: the files of each place's folder in memory.
pub struct FakeStore {
    state: Mutex<StoreState>,
    root: String,
    /// What runs once just before the next material of a place is written.
    before_material: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// What runs once just after the next read of a file, by its path.
    after_read: Mutex<BTreeMap<String, Box<dyn FnOnce() + Send>>>,
    pub log: Log,
}

#[derive(Default)]
struct StoreState {
    /// The lines of each place's `made.jsonl`, which go with its folder.
    made: BTreeMap<PlaceId, Vec<String>>,
    /// The files written into each place's folder, by path, each with its
    /// text and its mode, which go with the folder
    /// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
    files: BTreeMap<PlaceId, BTreeMap<String, (String, u32)>>,
}

impl Default for FakeStore {
    fn default() -> Self {
        FakeStore::at("/host/state/flume")
    }
}

impl FakeStore {
    /// A store whose places' folders lie under `root`.
    pub fn at(root: &str) -> FakeStore {
        FakeStore {
            state: Mutex::default(),
            root: root.into(),
            before_material: Mutex::default(),
            after_read: Mutex::default(),
            log: Log::default(),
        }
    }

    /// `act` runs once, just before the next material of a place is written,
    /// which a turn does after it decided and before it commits.
    pub fn before_next_material(&self, act: impl FnOnce() + Send + 'static) {
        *lock(&self.before_material) = Some(Box::new(act));
    }

    /// `act` runs once, just after the next read of the file at `path` took
    /// what it gives and before the reader has it, so a test says what
    /// happens between two reads and waits on no clock.
    pub fn after_next_read(&self, path: &str, act: impl FnOnce() + Send + 'static) {
        lock(&self.after_read).insert(path.to_string(), Box::new(act));
    }

    /// A line written to the place's `made.jsonl`, as a stage's run
    /// records what it made
    /// (a-stage-records-what-it-makes-and-flume-carries-it-as-written).
    pub fn record_made(&self, place: &PlaceId, line: &str) {
        lock(&self.state)
            .made
            .entry(place.clone())
            .or_default()
            .push(line.to_string());
    }

    /// The text of the file at `path` in a place's folder and its mode,
    /// as the last write left it; none where none was written.
    pub fn file(&self, path: &str) -> Option<(String, u32)> {
        lock(&self.state)
            .files
            .values()
            .find_map(|files| files.get(path).cloned())
    }

    /// The file at `path` under the place's folder holding `text`, past
    /// the log and every check, as a command stage's run script would
    /// write it there for flume to read.
    pub fn put_file(&self, place: &PlaceId, path: &str, text: &str) {
        lock(&self.state)
            .files
            .entry(place.clone())
            .or_default()
            .insert(path.to_string(), (text.to_string(), 0o600));
    }

    /// Whether the place's folder holds a line of what was made.
    pub fn holds_made(&self, place: &PlaceId) -> bool {
        lock(&self.state).made.contains_key(place)
    }
}

impl FakeStore {
    /// Every text the store holds as it stands, past the log: each line of
    /// what a place made and each file written into a place's folder, for a
    /// scenario that reads what was kept.
    pub fn every_text(&self) -> Vec<String> {
        let state = lock(&self.state);
        let mut texts: Vec<String> = state.made.values().flatten().cloned().collect();
        texts.extend(
            state
                .files
                .values()
                .flat_map(|files| files.values().map(|(text, _)| text.clone())),
        );
        texts
    }
}

impl Store for FakeStore {
    fn remove(&self, place: &PlaceId) {
        self.log.push(format!("remove {place}"));
        let mut state = lock(&self.state);
        state.made.remove(place);
        state.files.remove(place);
    }

    fn folder(&self, place: &PlaceId) -> String {
        format!(
            "{}/{}",
            self.root,
            place.0.trim_start_matches('/').replace('/', "%")
        )
    }

    fn made(&self, place: &PlaceId) -> Vec<String> {
        self.log.push(format!("made {place}"));
        lock(&self.state)
            .made
            .get(place)
            .cloned()
            .unwrap_or_default()
    }

    /// Refuses a path outside the place's folder, and otherwise keeps the
    /// text whole, readable by the host's user alone.
    fn write_file(&self, place: &PlaceId, path: &str, text: &str) -> Result<(), String> {
        self.log.push(format!("write_file {place} {path}"));
        let under = format!("{}/", self.folder(place));
        if !path.starts_with(&under) || path.split('/').any(|part| part == "..") {
            return Err(format!("{path} lies outside the place's folder"));
        }
        lock(&self.state)
            .files
            .entry(place.clone())
            .or_default()
            .insert(path.to_string(), (text.to_string(), 0o600));
        Ok(())
    }

    /// Refuses a path outside the place's folder, and otherwise keeps the
    /// link as a file whose text is `-> <target>`.
    fn write_link(&self, place: &PlaceId, path: &str, target: &str) -> Result<(), String> {
        self.write_file(place, path, &format!("-> {target}"))
    }

    /// Refuses a path outside the place's folder, gives the text of a file
    /// that stands, and otherwise keeps the text whole, readable by the
    /// host's user alone, each asking logged `create_file`.
    fn create_file(
        &self,
        place: &PlaceId,
        path: &str,
        text: &str,
    ) -> Result<Option<String>, String> {
        self.log.push(format!("create_file {place} {path}"));
        if path.contains("/materials/") {
            let act = lock(&self.before_material).take();
            if let Some(act) = act {
                act();
            }
        }
        let under = format!("{}/", self.folder(place));
        if !path.starts_with(&under) || path.split('/').any(|part| part == "..") {
            return Err(format!("{path} lies outside the place's folder"));
        }
        let mut state = lock(&self.state);
        let files = state.files.entry(place.clone()).or_default();
        if let Some((standing, _)) = files.get(path) {
            return Ok(Some(standing.clone()));
        }
        files.insert(path.to_string(), (text.to_string(), 0o600));
        Ok(None)
    }

    /// Gives the text of each file written or put under the place's
    /// folder, and none for any other path.
    fn read_file(&self, place: &PlaceId, path: &str) -> Option<String> {
        self.log.push(format!("read_file {place} {path}"));
        let under = format!("{}/", self.folder(place));
        if !path.starts_with(&under) || path.split('/').any(|part| part == "..") {
            return None;
        }
        let text = lock(&self.state)
            .files
            .get(place)
            .and_then(|files| files.get(path))
            .map(|(text, _)| text.clone());
        let act = lock(&self.after_read).remove(path);
        if let Some(act) = act {
            act();
        }
        text
    }

    fn file_stands(&self, place: &PlaceId, path: &str) -> bool {
        self.log.push(format!("file_stands {place} {path}"));
        lock(&self.state)
            .files
            .get(place)
            .is_some_and(|files| files.contains_key(path))
    }
}
