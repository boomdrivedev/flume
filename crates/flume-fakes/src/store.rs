use crate::{lock, Log};
use flume_seams::{
    HeldDocument, HeldRead, HeldState, HostDocument, HostKey, HostVersioned, PlaceId, Store,
    Versioned, Written,
};
use std::collections::BTreeMap;
use std::sync::Mutex;

type Interleaved = Box<dyn FnOnce() + Send>;

/// A test of the held state a read hands out.
type Holds = Box<dyn Fn(&HeldState) -> bool + Send>;

/// The store seam: each place's held state with its version, written by
/// compare-and-set and read as its document, the files written into its
/// folder, the host's own documents in memory beside them, and hooks that
/// run another act just before the next write, or just after a read hands
/// out a held state a test holds of, as two commands acting at once do.
/// A scenario reads the whole held state it wrote by `held` and
/// `versioned`, beside the seam.
pub struct FakeStore {
    state: Mutex<StoreState>,
    before_write: Mutex<Vec<Interleaved>>,
    /// Acts run once, just before the next write of a host's document is
    /// decided.
    before_host_write: Mutex<Vec<Interleaved>>,
    /// Whether every write of a host's document is refused, as a store
    /// whose version moves at each write would refuse it.
    refuses_host_writes: Mutex<bool>,
    refuses_next_host_writes: Mutex<usize>,
    after_read: Mutex<Vec<(Holds, Interleaved)>>,
    /// Acts run once, inside the next read of every place, between its
    /// listing of the documents and its read of each.
    during_read_every: Mutex<Vec<Interleaved>>,
    /// The places whose next write is refused, each once.
    refused: Mutex<Vec<PlaceId>>,
    /// The places every write of which is refused while they are named.
    refusing: Mutex<Vec<PlaceId>>,
    root: String,
    pub log: Log,
}

#[derive(Default)]
struct StoreState {
    documents: BTreeMap<PlaceId, Versioned>,
    /// Each document as a read last gave it, given again, shared, while the
    /// place stands at its version, as the profile over a state directory
    /// gives a document that did not change.
    read: BTreeMap<PlaceId, HeldRead>,
    /// The lines of each place's `made.jsonl`, which go with its folder.
    made: BTreeMap<PlaceId, Vec<String>>,
    /// The files written into each place's folder, by path, each with its
    /// text and its mode, which go with the folder
    /// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
    files: BTreeMap<PlaceId, BTreeMap<String, (String, u32)>>,
    /// The host's own documents, by key.
    host: BTreeMap<HostKey, HostVersioned>,
    next: u64,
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
            before_write: Mutex::default(),
            before_host_write: Mutex::default(),
            refuses_host_writes: Mutex::default(),
            refuses_next_host_writes: Mutex::default(),
            after_read: Mutex::default(),
            during_read_every: Mutex::default(),
            refused: Mutex::default(),
            refusing: Mutex::default(),
            root: root.into(),
            log: Log::default(),
        }
    }

    /// `act` runs once, just before the next write is decided.
    pub fn before_next_write(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_write).push(Box::new(act));
    }

    /// Every write of a host's document refused from now while `refuses`,
    /// as moved, and taken again once it is false.
    pub fn refuse_host_writes(&self, refuses: bool) {
        *lock(&self.refuses_host_writes) = refuses;
    }

    /// The next `count` writes of a host's document refused, as moved, and
    /// those after them taken.
    pub fn refuse_next_host_writes(&self, count: usize) {
        *lock(&self.refuses_next_host_writes) = count;
    }

    /// `act` runs once, just before the next write of a host's document is
    /// decided.
    pub fn before_next_host_write(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_host_write).push(Box::new(act));
    }

    /// `act` runs once, just after the first read of a place that hands
    /// out a held state `when` holds of, so the reader goes on with what
    /// it read while `act` has moved the place on.
    pub fn after_read_of(
        &self,
        when: impl Fn(&HeldState) -> bool + Send + 'static,
        act: impl FnOnce() + Send + 'static,
    ) {
        lock(&self.after_read).push((Box::new(when), Box::new(act)));
    }

    /// `act` runs once, inside the next read of every place, after it
    /// listed the documents standing and before it reads each: a document
    /// `act` writes is not listed, and one it removes is read as none, so
    /// a document `act` moves to another name is read under neither, as a
    /// read of a directory misses a file another process renames while it
    /// reads.
    pub fn during_next_read_every(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.during_read_every).push(Box::new(act));
    }

    /// The next write of `place` refused as moved, once, nothing written,
    /// as a store refuses one whose file it could not write.
    pub fn refuse_next_write_of(&self, place: &PlaceId) {
        lock(&self.refused).push(place.clone());
    }

    /// Every write of `place` refused from now while `refuses`, as moved,
    /// nothing written, as a store refuses writes to a file it cannot
    /// write, and taken again once it is false.
    pub fn refuse_writes_of(&self, place: &PlaceId, refuses: bool) {
        let mut refusing = lock(&self.refusing);
        refusing.retain(|named| named != place);
        if refuses {
            refusing.push(place.clone());
        }
    }

    /// Takes out and runs the first hook whose test holds of `held`.
    fn read_out(&self, held: &HeldState) {
        let act = {
            let mut hooks = lock(&self.after_read);
            hooks
                .iter()
                .position(|(when, _)| when(held))
                .map(|at| hooks.remove(at).1)
        };
        if let Some(act) = act {
            act();
        }
    }

    /// The place's whole held state as it was written or put.
    pub fn held(&self, place: &PlaceId) -> Option<HeldState> {
        lock(&self.state)
            .documents
            .get(place)
            .map(|versioned| versioned.state.clone())
    }

    /// The place's whole held state as it was written or put, with its
    /// version.
    pub fn versioned(&self, place: &PlaceId) -> Option<Versioned> {
        lock(&self.state).documents.get(place).cloned()
    }

    /// Every place's whole held state as it was written or put, with its
    /// version, in order of the places.
    pub fn every_versioned(&self) -> Vec<Versioned> {
        lock(&self.state).documents.values().cloned().collect()
    }

    pub fn places(&self) -> Vec<PlaceId> {
        lock(&self.state).documents.keys().cloned().collect()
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

    /// The held state set as it stands, past every check, for a scenario
    /// that needs the store in a state the core would reach.
    pub fn put(&self, place: &PlaceId, held: HeldState) {
        let mut state = lock(&self.state);
        state.next += 1;
        let version = state.next;
        state.documents.insert(
            place.clone(),
            Versioned {
                version,
                state: held,
            },
        );
    }
}

impl FakeStore {
    /// Every document the store holds as it stands, past the log, each
    /// as its text: each place's held state and the host's documents
    /// written as JSON, each line of what a place made and each file
    /// written into a place's folder, for a scenario that reads what
    /// was kept.
    pub fn every_text(&self) -> Vec<String> {
        let state = lock(&self.state);
        let mut texts: Vec<String> = state
            .documents
            .values()
            .map(|versioned| serde_json::to_string(&versioned.state).unwrap_or_default())
            .collect();
        texts.extend(
            state
                .host
                .values()
                .map(|versioned| serde_json::to_string(&versioned.document).unwrap_or_default()),
        );
        texts.extend(state.made.values().flatten().cloned());
        texts.extend(
            state
                .files
                .values()
                .flat_map(|files| files.values().map(|(text, _)| text.clone())),
        );
        texts
    }

    /// The host's document under `key` as it stands, past the log.
    pub fn host_document(&self, key: &HostKey) -> Option<HostDocument> {
        lock(&self.state)
            .host
            .get(key)
            .map(|versioned| versioned.document.clone())
    }

    /// The host's document under `key` set as it stands, past every
    /// check, for a scenario that needs it so.
    pub fn put_host(&self, key: &HostKey, document: HostDocument) {
        let mut state = lock(&self.state);
        state.next += 1;
        let version = state.next;
        state
            .host
            .insert(key.clone(), HostVersioned { version, document });
    }
}

impl StoreState {
    /// The document of the held state the store holds of `place`, as the
    /// seam reads it: the one an earlier read gave while the place stands
    /// at its version.
    fn read_of(&mut self, place: &PlaceId) -> Option<HeldRead> {
        let versioned = self.documents.get(place)?;
        if let Some(read) = self.read.get(place) {
            if read.version == versioned.version {
                return Some(read.clone());
            }
        }
        let read = HeldRead {
            version: versioned.version,
            document: HeldDocument::of(&versioned.state),
        };
        self.read.insert(place.clone(), read.clone());
        Some(read)
    }

    /// Every document the store holds of `places`, as the seam reads them.
    fn read_each(&mut self, places: &[PlaceId]) -> Vec<HeldRead> {
        places
            .iter()
            .filter_map(|place| self.read_of(place))
            .collect()
    }
}

impl Store for FakeStore {
    fn read(&self, place: &PlaceId) -> Option<HeldRead> {
        self.log.push(format!("read {place}"));
        let (held, read) = {
            let mut state = lock(&self.state);
            let held = state.documents.get(place)?.state.clone();
            (held, state.read_of(place))
        };
        self.read_out(&held);
        read
    }

    fn read_every(&self) -> Vec<HeldRead> {
        self.log.push("read_every");
        let hooks: Vec<Interleaved> = std::mem::take(&mut *lock(&self.during_read_every));
        let listed: Vec<PlaceId> = {
            let mut state = lock(&self.state);
            let listed: Vec<PlaceId> = state.documents.keys().cloned().collect();
            if hooks.is_empty() {
                return state.read_each(&listed);
            }
            listed
        };
        for hook in hooks {
            hook();
        }
        lock(&self.state).read_each(&listed)
    }

    fn write(&self, place: &PlaceId, at: Option<u64>, next: Option<&HeldState>) -> Written {
        let hooks: Vec<Interleaved> = std::mem::take(&mut *lock(&self.before_write));
        for hook in hooks {
            hook();
        }
        let mut state = lock(&self.state);
        let current = state
            .documents
            .get(place)
            .map(|versioned| versioned.version);
        let what = if next.is_some() { "write" } else { "remove" };
        let at_text = at.map_or("new".to_string(), |version| version.to_string());
        let refused = {
            let mut refused = lock(&self.refused);
            let at = refused.iter().position(|refused| refused == place);
            at.map(|at| refused.remove(at)).is_some() || lock(&self.refusing).contains(place)
        };
        if refused {
            self.log
                .push(format!("{what} {place} at {at_text} refused"));
            return Written::Moved;
        }
        if current != at {
            self.log.push(format!("{what} {place} at {at_text} moved"));
            return Written::Moved;
        }
        self.log.push(format!("{what} {place} at {at_text}"));
        state.next += 1;
        let version = state.next;
        match next {
            Some(held) => {
                state.documents.insert(
                    place.clone(),
                    Versioned {
                        version,
                        state: held.clone(),
                    },
                );
            }
            None => {
                state.documents.remove(place);
                state.read.remove(place);
                state.made.remove(place);
                state.files.remove(place);
            }
        }
        Written::Written { version }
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
        lock(&self.state)
            .files
            .get(place)
            .and_then(|files| files.get(path))
            .map(|(text, _)| text.clone())
    }

    fn file_stands(&self, place: &PlaceId, path: &str) -> bool {
        self.log.push(format!("file_stands {place} {path}"));
        lock(&self.state)
            .files
            .get(place)
            .is_some_and(|files| files.contains_key(path))
    }

    fn read_host(&self, key: &HostKey) -> Option<HostVersioned> {
        self.log.push(format!("read_host {key}"));
        lock(&self.state).host.get(key).cloned()
    }

    fn host_version(&self, key: &HostKey) -> Option<u64> {
        self.log.push(format!("host_version {key}"));
        lock(&self.state).host.get(key).map(|read| read.version)
    }

    fn write_host(&self, key: &HostKey, at: Option<u64>, next: Option<&HostDocument>) -> Written {
        let hooks: Vec<Interleaved> = std::mem::take(&mut *lock(&self.before_host_write));
        for hook in hooks {
            hook();
        }
        let mut state = lock(&self.state);
        let current = state.host.get(key).map(|versioned| versioned.version);
        let counted = {
            let mut left = lock(&self.refuses_next_host_writes);
            let refused = *left > 0;
            *left = left.saturating_sub(1);
            refused
        };
        if counted || *lock(&self.refuses_host_writes) {
            let at_text = at.map_or("new".to_string(), |version| version.to_string());
            self.log
                .push(format!("write_host {key} at {at_text} refused"));
            return Written::Moved;
        }
        let what = if next.is_some() {
            "write_host"
        } else {
            "remove_host"
        };
        let at_text = at.map_or("new".to_string(), |version| version.to_string());
        if current != at {
            self.log.push(format!("{what} {key} at {at_text} moved"));
            return Written::Moved;
        }
        self.log.push(format!("{what} {key} at {at_text}"));
        state.next += 1;
        let version = state.next;
        match next {
            Some(document) => {
                state.host.insert(
                    key.clone(),
                    HostVersioned {
                        version,
                        document: document.clone(),
                    },
                );
            }
            None => {
                state.host.remove(key);
            }
        }
        Written::Written { version }
    }
}
