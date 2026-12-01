//! The store profile over the host's state directory (C.7; design 10).
//! A place's state is its events in flume's store, and this profile keeps
//! no document of a place: it keeps each place's own folder,
//! `$XDG_STATE_HOME/flume/places/<id>/` by the place's id in flume's
//! store, readable by the host's user alone (128). Its materials lie in
//! `materials/<sha256>`, each written beside and renamed over and read
//! back only where its bytes give its digest (design 2); the lines of
//! `made.jsonl` a stage's run wrote lie there too (129). The folder goes
//! with the place's removal from flume's store (62). The host's own
//! documents lie beside the places, an account's spent time at
//! `accounts/<pool>/<account>.json`, an intent's affinity at
//! `intents/<digest>.json`, the host's watch at `watch.json` and the
//! host's deliveries, weir's records as its JSON spells them, at
//! `deliveries.json`, each written whole the same way under its own lock,
//! readable by the host's user alone (43, 153, 208, C.7; weir 112). A
//! file an agent's command lists is written into the place's folder
//! whole, beside and renamed over, readable by the host's user alone, and
//! goes with the folder (196). Nothing is written
//! into a repository (104, core.16).

use flume_seams::{
    digest_of, is_digest, HostDocument, HostKey, HostVersioned, Store, Written, MADE,
};
use serde::Serialize;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// The store in one state directory, `<state>/flume`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateDir {
    root: PathBuf,
}

/// Temporary files' numbers in this process.
static TEMPORARY: AtomicU64 = AtomicU64::new(0);

impl StateDir {
    /// The host's store, `$XDG_STATE_HOME/flume` (C.7).
    pub fn of_host() -> Result<StateDir, String> {
        crate::host::config::flume_state().map(StateDir::at)
    }

    /// The store under `root`, which holds `places/`.
    pub fn at(root: impl Into<PathBuf>) -> StateDir {
        StateDir { root: root.into() }
    }

    /// The directory each place's own folder lies in.
    pub fn places(&self) -> PathBuf {
        self.root.join("places")
    }

    /// The place's own folder, by its id in flume's store: an id is
    /// hex, or a location's digest and a time joined by `@`, so it never
    /// reaches outside `places/`.
    fn folder_path(&self, place: &str) -> PathBuf {
        self.places().join(flat_name(place))
    }

    /// The place's own folder made where it stands not, readable by the
    /// host's user alone (128).
    fn made_folder(&self, place: &str) -> std::io::Result<PathBuf> {
        let folder = self.folder_path(place);
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)?;
        Ok(folder)
    }

    /// Where the host's document under `key` lies, and its lock.
    fn host_path(&self, key: &HostKey) -> (PathBuf, PathBuf) {
        let (directory, name) = match key {
            HostKey::Account { pool, account } => (
                self.root.join("accounts").join(flat_name(pool)),
                flat_name(account),
            ),
            HostKey::Intent { digest } => (self.root.join("intents"), flat_name(digest)),
            HostKey::Watch => (self.root.clone(), "watch".into()),
            HostKey::Deliveries => (self.root.clone(), "deliveries".into()),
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
}

/// The folder of a place's materials, inside its own folder (design 2).
const MATERIALS: &str = "materials";

/// `bytes` written whole as `name` in `directory`: beside, readable by
/// the host's user alone, and renamed over, so writing it again is the
/// same act (196; design 2).
fn written_whole(directory: &Path, name: &str, bytes: &[u8]) -> std::io::Result<()> {
    let temporary = directory.join(format!(
        ".{name}.{}-{}.tmp",
        std::process::id(),
        TEMPORARY.fetch_add(1, Ordering::Relaxed)
    ));
    let mut open = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temporary)?;
    open.write_all(bytes)
        .and_then(|()| open.sync_all())
        .and_then(|()| fs::rename(&temporary, directory.join(name)))
        .inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
        })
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
/// their environment's values (32).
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
    fn folder(&self, place: &str) -> String {
        self.folder_path(place).to_string_lossy().into_owned()
    }

    fn made(&self, place: &str) -> Vec<String> {
        fs::read_to_string(self.folder_path(place).join(MADE))
            .map(|text| {
                text.lines()
                    .filter(|line| !line.trim().is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn write_file(&self, place: &str, path: &str, text: &str) -> Result<(), String> {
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
        self.made_folder(place)
            .and_then(|_| fs::create_dir_all(directory))
            .and_then(|()| written_whole(directory, &name.to_string_lossy(), text.as_bytes()))
            .map_err(|error| format!("{path} could not be written: {error}"))
    }

    fn write_material(&self, place: &str, bytes: &[u8]) -> Result<String, String> {
        let digest = digest_of(bytes);
        let written = self.made_folder(place).and_then(|folder| {
            let materials = folder.join(MATERIALS);
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(&materials)?;
            written_whole(&materials, &digest, bytes)
        });
        written
            .map(|()| digest.clone())
            .map_err(|error| format!("the material {digest} could not be written: {error}"))
    }

    fn material(&self, place: &str, digest: &str) -> Option<Vec<u8>> {
        if !is_digest(digest) {
            return None;
        }
        let bytes = fs::read(self.folder_path(place).join(MATERIALS).join(digest)).ok()?;
        (digest_of(&bytes) == digest).then_some(bytes)
    }

    fn remove(&self, place: &str) -> Result<(), String> {
        match fs::remove_dir_all(self.folder_path(place)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!(
                "{} could not be removed: {error}",
                self.folder(place)
            )),
        }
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
/// over unbuilt (153).
#[derive(serde::Deserialize)]
struct VersionOnly {
    version: u64,
}

/// The version of the host's document at `path`, read from the bytes it
/// opens with, since this store writes a document's version as its first
/// field; the document read whole for its version where it opens
/// otherwise; none where there is none (153).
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
