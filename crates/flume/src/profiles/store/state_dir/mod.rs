//! The store profile over the host's state directory.
//! Each place's held state is one document,
//! `$XDG_STATE_HOME/flume/places/<flat>.json`, its version inside it,
//! without the facts flume's store holds of the place's launch and end,
//! each read back with a blank in their place
//! (each-event-of-a-place-holds-its-own-facts), and the place's own
//! folder `<flat>/` beside it, the location flattened to one file name. A
//! write takes `<flat>.lock`, reads the version, and writes a temporary
//! file renamed over the document, or refuses when the version moved; a
//! new place's first write creates the document by a link that fails when
//! one exists (flume-host-decides-each-places-events-in-turn). A write of
//! none removes the document and the folder, and with it the lines of
//! `made.jsonl` a stage's run wrote there
//! (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
//! The host's own documents lie beside the places, an account's spent
//! time at `accounts/<pool>/<account>.json`, the host's watch at
//! `watch.json` and a drive's notes at `notes/<drive>.json`, its id
//! escaped as an account's name is
//! (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work),
//! and a kept branch's record at `kept/<repository>%3A<branch>.json`, the
//! repository and the branch each escaped as a drive's id is and joined by
//! a `%3A` that no escaped name holds, so two repositories' branches of
//! one name lie apart (one-live-place-for-each-repository-kind-and-name),
//! each written whole the same way under its own lock, readable by the host's
//! user alone. No document of deliveries lies here: each delivery is an
//! event of the store of its drive, and a `deliveries.json` an earlier
//! release left is read by nothing
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it),
//! and so is an `intents/` folder an earlier version wrote, which no key
//! reaches (an-upgrade-of-flume-or-sluice-starts-with-no-state). A file an agent's command lists is
//! written into the place's folder whole, beside and renamed over,
//! readable by the host's user alone, and goes with the folder. Nothing is
//! written into a repository
//! (flume-keeps-its-held-state-on-its-host-outside-every-repository).
//!
//! A place's document is parsed again only where its file changed: `kept`
//! holds each as the process last parsed it. A write reads the file
//! itself, under the place's lock.

mod kept;

use flume_seams::{
    HeldDocument, HeldRead, HeldState, HostDocument, HostKey, HostVersioned, PlaceId, Store,
    Written, MADE,
};
use serde::Serialize;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// The store in one state directory, `<state>/flume`.
#[derive(Clone, Debug)]
pub struct StateDir {
    root: PathBuf,
    /// The places' documents as this process last parsed them, shared by
    /// every store of the process over this directory.
    kept: Arc<kept::Kept>,
}

/// Temporary files' numbers in this process.
static TEMPORARY: AtomicU64 = AtomicU64::new(0);

impl StateDir {
    /// The host's store, `$XDG_STATE_HOME/flume`.
    pub fn of_host() -> Result<StateDir, String> {
        crate::host::config::flume_state().map(StateDir::at)
    }

    /// The store under `root`, which holds `places/`.
    pub fn at(root: impl Into<PathBuf>) -> StateDir {
        let root = root.into();
        let kept = kept::Kept::under(&root);
        StateDir { root, kept }
    }

    /// How many times this process parsed a place's document of this
    /// directory.
    pub fn parses(&self) -> u64 {
        self.kept.parses()
    }

    /// The directory the store's documents lie in.
    pub fn places(&self) -> PathBuf {
        self.root.join("places")
    }

    /// A place's location flattened to one file name.
    fn flat(place: &PlaceId) -> String {
        place.0.trim_start_matches('/').replace('/', "%")
    }

    fn document(&self, place: &PlaceId) -> PathBuf {
        self.places().join(format!("{}.json", Self::flat(place)))
    }

    fn lock_file(&self, place: &PlaceId) -> PathBuf {
        self.places().join(format!("{}.lock", Self::flat(place)))
    }

    fn folder_path(&self, place: &PlaceId) -> PathBuf {
        self.places().join(Self::flat(place))
    }

    /// The place's lock, held while the file lives.
    fn lock(&self, place: &PlaceId) -> std::io::Result<File> {
        lock_at(&self.lock_file(place))
    }

    /// A temporary file beside the documents holding `versioned`.
    fn temporary(
        &self,
        place: &PlaceId,
        versioned: &Document<HeldDocument>,
    ) -> std::io::Result<PathBuf> {
        temporary_at(&self.places(), &Self::flat(place), versioned)
    }

    /// Where the host's document under `key` lies, and its lock.
    fn host_path(&self, key: &HostKey) -> (PathBuf, PathBuf) {
        let (directory, name) = match key {
            HostKey::Account { pool, account } => (
                self.root.join("accounts").join(flat_name(pool)),
                flat_name(account),
            ),
            HostKey::Watch => (self.root.clone(), "watch".into()),
            HostKey::Notes { drive } => (self.root.join("notes"), flat_name(drive)),
            HostKey::Controls { drive } => (self.root.join("controls"), flat_name(drive)),
            HostKey::Kept { repository, branch } => (
                self.root.join("kept"),
                format!("{}%3A{}", flat_name(repository), flat_name(branch)),
            ),
            HostKey::Notices { recipient } => (self.root.join("notices"), flat_name(recipient)),
        };
        (
            directory.join(format!("{name}.json")),
            directory.join(format!("{name}.lock")),
        )
    }

    fn host_written(&self, key: &HostKey, at: Option<u64>, next: Option<&HostDocument>) -> Written {
        let (document, lock_path) = self.host_path(key);
        let Ok(lock) = lock_at(&lock_path) else {
            return Written::Moved;
        };
        let current = read_json::<HostVersioned>(&document).map(|versioned| versioned.version);
        if current != at {
            return Written::Moved;
        }
        let Some(next) = next else {
            if fs::remove_file(&document).is_err() && document.exists() {
                return Written::Moved;
            }
            drop(lock);
            return Written::Written {
                version: at.map_or(0, |version| version + 1),
            };
        };
        let version = next_version(current);
        let versioned = HostVersioned {
            version,
            document: next.clone(),
        };
        let Some(directory) = document.parent() else {
            return Written::Moved;
        };
        let name = document
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Ok(temporary) = temporary_at(directory, &name, &versioned) else {
            return Written::Moved;
        };
        if fs::rename(&temporary, &document).is_err() {
            let _ = fs::remove_file(&temporary);
            return Written::Moved;
        }
        drop(lock);
        Written::Written { version }
    }

    fn written(&self, place: &PlaceId, at: Option<u64>, next: Option<&HeldState>) -> Written {
        let Ok(lock) = self.lock(place) else {
            return Written::Moved;
        };
        let document = self.document(place);
        let current = self
            .kept
            .read_file(&document)
            .map(|versioned| versioned.version);
        if current != at {
            return Written::Moved;
        }
        let Some(next) = next else {
            let _ = fs::remove_dir_all(self.folder_path(place));
            if fs::remove_file(&document).is_err() && document.exists() {
                return Written::Moved;
            }
            self.kept.forget(&document);
            let _ = fs::remove_file(self.lock_file(place));
            drop(lock);
            return Written::Written {
                version: at.map_or(0, |version| version + 1),
            };
        };
        let version = next_version(current);
        let versioned = Document {
            version,
            state: HeldDocument::of(next),
        };
        let Ok(temporary) = self.temporary(place, &versioned) else {
            return Written::Moved;
        };
        let placed = match at {
            None => {
                let linked = fs::hard_link(&temporary, &document);
                let _ = fs::remove_file(&temporary);
                linked
            }
            Some(_) => fs::rename(&temporary, &document).inspect_err(|_| {
                let _ = fs::remove_file(&temporary);
            }),
        };
        if placed.is_err() {
            return Written::Moved;
        }
        self.kept.forget(&document);
        if at.is_none() {
            let _ = fs::create_dir_all(self.folder_path(place));
        }
        drop(lock);
        Written::Written { version }
    }
}

/// A place's document as its file holds it: its version, and its held
/// state's document, without the facts flume's store holds.
#[derive(Serialize, serde::Deserialize)]
struct Document<T> {
    version: u64,
    state: T,
}

/// The document at `path`, none where there is none or it cannot be read.
fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// A name of the host's configuration as one file name: `%` and `/`
/// escaped, and a leading `.` too, so no name reaches outside its
/// directory or hides.
fn flat_name(name: &str) -> String {
    let escaped = name.replace('%', "%25").replace('/', "%2F");
    match escaped.strip_prefix('.') {
        Some(rest) => format!("%2E{rest}"),
        None => escaped,
    }
}

/// The lock at `path`, held while the file lives. A lock taken on a file
/// that a removal unlinked meanwhile is let go and taken again on the
/// file that now stands, so two writers never hold two locks.
fn lock_at(path: &Path) -> std::io::Result<File> {
    loop {
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)?;
        file.lock()?;
        let held = file.metadata()?;
        match fs::metadata(path) {
            Ok(standing) if standing.ino() == held.ino() && standing.dev() == held.dev() => {
                return Ok(file)
            }
            Ok(_) => continue,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
    }
}

/// A temporary file in `directory` holding `document`, readable and
/// writable by the host's user alone, since a launch's settings hold
/// their environment's values.
fn temporary_at(
    directory: &Path,
    name: &str,
    document: &impl Serialize,
) -> std::io::Result<PathBuf> {
    let path = directory.join(format!(
        ".{name}.{}-{}.tmp",
        std::process::id(),
        TEMPORARY.fetch_add(1, Ordering::Relaxed)
    ));
    let text = serde_json::to_string_pretty(document).map_err(std::io::Error::other)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    Ok(path)
}

/// A version past `current` that no earlier document of the place held,
/// even one removed and made again: the clock's nanoseconds where they
/// are past it.
fn next_version(current: Option<u64>) -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as u64);
    match current {
        Some(current) => now.max(current + 1),
        None => now.max(1),
    }
}

impl Store for StateDir {
    fn read(&self, place: &PlaceId) -> Option<HeldRead> {
        self.kept.read(&self.document(place))
    }

    fn read_every(&self) -> Vec<HeldRead> {
        let Ok(entries) = fs::read_dir(self.places()) else {
            return vec![];
        };
        let mut documents: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
                    && !path
                        .file_name()
                        .is_some_and(|name| name.to_string_lossy().starts_with('.'))
            })
            .collect();
        documents.sort();
        self.kept.keep_only(&documents);
        documents
            .iter()
            .filter_map(|path| self.kept.read(path))
            .collect()
    }

    fn write(&self, place: &PlaceId, at: Option<u64>, next: Option<&HeldState>) -> Written {
        self.written(place, at, next)
    }

    fn folder(&self, place: &PlaceId) -> String {
        self.folder_path(place).to_string_lossy().into_owned()
    }

    fn made(&self, place: &PlaceId) -> Vec<String> {
        fs::read_to_string(self.folder_path(place).join(MADE))
            .map(|text| {
                text.lines()
                    .filter(|line| !line.trim().is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn write_file(&self, place: &PlaceId, path: &str, text: &str) -> Result<(), String> {
        let folder = self.folder_path(place);
        let file = Path::new(path);
        let under = file.starts_with(&folder)
            && file != folder
            && !file
                .components()
                .any(|part| matches!(part, std::path::Component::ParentDir));
        let (Some(directory), Some(name), true) = (file.parent(), file.file_name(), under) else {
            return Err(format!("{path} lies outside the place's folder"));
        };
        let written = fs::create_dir_all(directory).and_then(|()| {
            let temporary = directory.join(format!(
                ".{}.{}-{}.tmp",
                name.to_string_lossy(),
                std::process::id(),
                TEMPORARY.fetch_add(1, Ordering::Relaxed)
            ));
            let mut open = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temporary)?;
            open.write_all(text.as_bytes())
                .and_then(|()| open.sync_all())
                .and_then(|()| fs::rename(&temporary, file))
                .inspect_err(|_| {
                    let _ = fs::remove_file(&temporary);
                })
        });
        written.map_err(|error| format!("{path} could not be written: {error}"))
    }

    /// Written beside and linked to its path, which fails where a file
    /// stands, so the file is never half written and two writers never
    /// both write; the text that stands given where one does.
    fn create_file(
        &self,
        place: &PlaceId,
        path: &str,
        text: &str,
    ) -> Result<Option<String>, String> {
        let folder = self.folder_path(place);
        let file = Path::new(path);
        let under = file.starts_with(&folder)
            && file != folder
            && !file
                .components()
                .any(|part| matches!(part, std::path::Component::ParentDir));
        let (Some(directory), Some(name), true) = (file.parent(), file.file_name(), under) else {
            return Err(format!("{path} lies outside the place's folder"));
        };
        let could_not = |error: std::io::Error| format!("{path} could not be written: {error}");
        fs::create_dir_all(directory).map_err(could_not)?;
        let temporary = directory.join(format!(
            ".{}.{}-{}.tmp",
            name.to_string_lossy(),
            std::process::id(),
            TEMPORARY.fetch_add(1, Ordering::Relaxed)
        ));
        let written = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)
            .and_then(|mut open| {
                open.write_all(text.as_bytes())
                    .and_then(|()| open.sync_all())
            });
        let linked = written.and_then(|()| fs::hard_link(&temporary, file));
        let _ = fs::remove_file(&temporary);
        match linked {
            Ok(()) => Ok(None),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                fs::read_to_string(file).map(Some).map_err(could_not)
            }
            Err(error) => Err(could_not(error)),
        }
    }

    /// The text of a file under the place's folder, none where it is
    /// absent, is no text, or lies outside the folder: a path through
    /// `..`, or one a link leads out of, reads none.
    fn read_file(&self, place: &PlaceId, path: &str) -> Option<String> {
        let folder = self.folder_path(place);
        let file = Path::new(path);
        let under = file.starts_with(&folder)
            && file != folder
            && !file
                .components()
                .any(|part| matches!(part, std::path::Component::ParentDir));
        if !under {
            return None;
        }
        let real = fs::canonicalize(file).ok()?;
        let real_folder = fs::canonicalize(&folder).ok()?;
        if !real.starts_with(&real_folder) {
            return None;
        }
        fs::read_to_string(real).ok()
    }

    fn file_stands(&self, place: &PlaceId, path: &str) -> bool {
        let file = Path::new(path);
        file.starts_with(self.folder_path(place)) && file.symlink_metadata().is_ok()
    }

    fn read_host(&self, key: &HostKey) -> Option<HostVersioned> {
        read_json(&self.host_path(key).0)
    }

    fn host_version(&self, key: &HostKey) -> Option<u64> {
        version_at(&self.host_path(key).0)
    }

    fn write_host(&self, key: &HostKey, at: Option<u64>, next: Option<&HostDocument>) -> Written {
        self.host_written(key, at, next)
    }
}

/// A host's document read for its version alone, its document passed
/// over unbuilt.
#[derive(serde::Deserialize)]
struct VersionOnly {
    version: u64,
}

/// The version of the host's document at `path`, read from the bytes it
/// opens with, since this store writes a document's version as its first
/// field; the document read whole for its version where it opens
/// otherwise; none where there is none.
fn version_at(path: &Path) -> Option<u64> {
    let mut head = [0u8; 128];
    let read = File::open(path).ok()?.read(&mut head).ok()?;
    leading_version(&head[..read])
        .or_else(|| read_json::<VersionOnly>(path).map(|read| read.version))
}

/// The version a document's first bytes `head` open with, `{"version":`
/// and its whole number; none where they open otherwise or the number
/// runs past them.
fn leading_version(head: &[u8]) -> Option<u64> {
    let text = match std::str::from_utf8(head) {
        Ok(text) => text,
        Err(error) => std::str::from_utf8(&head[..error.valid_up_to()]).ok()?,
    };
    let rest = text
        .trim_start()
        .strip_prefix('{')?
        .trim_start()
        .strip_prefix("\"version\"")?
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let end = rest.find(|c: char| !c.is_ascii_digit())?;
    rest[..end].parse().ok()
}

#[cfg(test)]
mod tests {
    use super::leading_version;

    #[test]
    fn a_documents_version_is_read_from_the_bytes_it_opens_with() {
        assert_eq!(
            leading_version(b"{\n  \"version\": 1795124219129819000,\n  \"document\": {"),
            Some(1_795_124_219_129_819_000)
        );
        assert_eq!(leading_version(b"{\"version\":7,\"document\":{}}"), Some(7));
    }

    #[test]
    fn a_document_that_opens_otherwise_gives_no_version_from_its_head() {
        assert_eq!(leading_version(b"{\"document\": {}, \"version\": 7}"), None);
        assert_eq!(leading_version(b"{\"version\": 17951242"), None);
        assert_eq!(leading_version(b""), None);
    }
}
