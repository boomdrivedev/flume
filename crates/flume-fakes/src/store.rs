use crate::{lock, Log};
use flume_seams::{digest_of, HostDocument, HostKey, HostVersioned, Store, Written};
use std::collections::BTreeMap;
use std::sync::Mutex;

type Interleaved = Box<dyn FnOnce() + Send>;

/// The store seam: each place's own folder by its id in flume's store,
/// the files written into it and its materials, and the host's own
/// documents in memory beside them, each written by compare-and-set, with
/// hooks that run another act just before the next write of a host's
/// document, as two commands acting at once do. It keeps no document of a
/// place's state (design 10).
pub struct FakeStore {
    state: Mutex<StoreState>,
    /// Acts run once, just before the next write of a host's document is
    /// decided.
    before_host_write: Mutex<Vec<Interleaved>>,
    /// Whether every write of a host's document is refused, as a store
    /// whose version moves at each write would refuse it.
    refuses_host_writes: Mutex<bool>,
    refuses_next_host_writes: Mutex<usize>,
    root: String,
    pub log: Log,
}

#[derive(Default)]
struct StoreState {
    /// The lines of each place's `made.jsonl`, which go with its folder.
    made: BTreeMap<String, Vec<String>>,
    /// The files written into each place's folder, by path, each with its
    /// text and its mode, which go with the folder (196).
    files: BTreeMap<String, BTreeMap<String, (String, u32)>>,
    /// Each place's materials, by their digest (design 2).
    materials: BTreeMap<String, BTreeMap<String, Vec<u8>>>,
    /// The host's own documents, by key (153).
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
            before_host_write: Mutex::default(),
            refuses_host_writes: Mutex::default(),
            refuses_next_host_writes: Mutex::default(),
            root: root.into(),
            log: Log::default(),
        }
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
    /// decided, the host's deliveries among them.
    pub fn before_next_host_write(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_host_write).push(Box::new(act));
    }

    /// A line written to the place's `made.jsonl`, as a stage's run
    /// records what it made (129).
    pub fn record_made(&self, place: &str, line: &str) {
        lock(&self.state)
            .made
            .entry(place.to_string())
            .or_default()
            .push(line.to_string());
    }

    /// The text of the file at `path` in a place's folder and its mode,
    /// as the last write left it; none where none was written (196).
    pub fn file(&self, path: &str) -> Option<(String, u32)> {
        lock(&self.state)
            .files
            .values()
            .find_map(|files| files.get(path).cloned())
    }

    /// Whether the place's folder holds a line of what was made.
    pub fn holds_made(&self, place: &str) -> bool {
        lock(&self.state).made.contains_key(place)
    }

    /// Whether the place's own folder holds anything: a line of what was
    /// made, a file or a material.
    pub fn holds_folder(&self, place: &str) -> bool {
        let state = lock(&self.state);
        state.made.contains_key(place)
            || state.files.contains_key(place)
            || state.materials.contains_key(place)
    }

    /// The digests of the place's materials, in order.
    pub fn materials(&self, place: &str) -> Vec<String> {
        lock(&self.state)
            .materials
            .get(place)
            .map(|materials| materials.keys().cloned().collect())
            .unwrap_or_default()
    }
}

impl FakeStore {
    /// Every document the store holds as it stands, past the log, each
    /// as its text: the host's documents written as JSON, each line of
    /// what a place made, each file written into a place's folder and each
    /// material, for a scenario that reads what was kept (56, 221).
    pub fn every_text(&self) -> Vec<String> {
        let state = lock(&self.state);
        let mut texts: Vec<String> = vec![];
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
        texts.extend(state.materials.values().flat_map(|materials| {
            materials
                .values()
                .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        }));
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

impl Store for FakeStore {
    fn folder(&self, place: &str) -> String {
        format!("{}/places/{place}", self.root)
    }

    fn made(&self, place: &str) -> Vec<String> {
        self.log.push(format!("made {place}"));
        lock(&self.state)
            .made
            .get(place)
            .cloned()
            .unwrap_or_default()
    }

    /// Refuses a path outside the place's folder, and otherwise keeps the
    /// text whole, readable by the host's user alone (196).
    fn write_file(&self, place: &str, path: &str, text: &str) -> Result<(), String> {
        self.log.push(format!("write_file {place} {path}"));
        let under = format!("{}/", self.folder(place));
        if !path.starts_with(&under) || path.split('/').any(|part| part == "..") {
            return Err(format!("{path} lies outside the place's folder"));
        }
        lock(&self.state)
            .files
            .entry(place.to_string())
            .or_default()
            .insert(path.to_string(), (text.to_string(), 0o600));
        Ok(())
    }

    fn write_material(&self, place: &str, bytes: &[u8]) -> Result<String, String> {
        let digest = digest_of(bytes);
        self.log.push(format!("write_material {place} {digest}"));
        lock(&self.state)
            .materials
            .entry(place.to_string())
            .or_default()
            .insert(digest.clone(), bytes.to_vec());
        Ok(digest)
    }

    fn material(&self, place: &str, digest: &str) -> Option<Vec<u8>> {
        lock(&self.state)
            .materials
            .get(place)?
            .get(digest)
            .filter(|bytes| digest_of(bytes) == digest)
            .cloned()
    }

    fn remove(&self, place: &str) -> Result<(), String> {
        self.log.push(format!("remove {place}"));
        let mut state = lock(&self.state);
        state.made.remove(place);
        state.files.remove(place);
        state.materials.remove(place);
        Ok(())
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
