//! The places' documents as this process last parsed them, each kept
//! while its file is the one it was parsed from. Every store of the
//! process over one state directory shares them, since flume host builds
//! a store for each act.
//!
//! Other flume processes write these files too, so each read looks at the
//! file, and parses it again where its identity differs. A document that
//! cannot be read or parsed is not kept
//! (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
//! What is kept is the document alone, which holds no fact of flume's
//! store (a-read-document-gives-no-fact-of-flumes-store-before-its-join).

use super::{Document, HeldRead};
use flume_seams::read_document;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Metadata};
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// How long a file must have stood unchanged when it was read for its
/// identity to be trusted, in nanoseconds. A system with a coarse clock
/// can give two quick writes one time, and a freed inode can come back.
const SETTLED: i128 = 2_000_000_000;

/// What tells one writing of a file from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Identity {
    device: u64,
    inode: u64,
    size: u64,
    /// The time of change, in nanoseconds since the epoch.
    changed: i128,
    /// The time of modification, in nanoseconds since the epoch.
    modified: i128,
}

impl Identity {
    fn of(file: &Metadata) -> Identity {
        let nanos =
            |seconds: i64, nanos: i64| i128::from(seconds) * 1_000_000_000 + i128::from(nanos);
        Identity {
            device: file.dev(),
            inode: file.ino(),
            size: file.size(),
            changed: nanos(file.ctime(), file.ctime_nsec()),
            modified: nanos(file.mtime(), file.mtime_nsec()),
        }
    }

    /// Whether a file of this identity had stood unchanged for
    /// [`SETTLED`] at `now`; not where its time lies past `now`.
    fn settled(&self, now: i128) -> bool {
        now - self.changed.max(self.modified) >= SETTLED
    }
}

/// The documents kept of one state directory.
#[derive(Debug, Default)]
pub(super) struct Kept {
    documents: Mutex<BTreeMap<PathBuf, (Identity, HeldRead)>>,
    parses: AtomicU64,
}

/// What is kept of each state directory this process reads, by its path.
static KEPT: Mutex<BTreeMap<PathBuf, Arc<Kept>>> = Mutex::new(BTreeMap::new());

impl Kept {
    /// What this process keeps of the state directory `root`.
    pub(super) fn under(root: &Path) -> Arc<Kept> {
        KEPT.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(root.to_path_buf())
            .or_default()
            .clone()
    }

    fn documents(&self) -> MutexGuard<'_, BTreeMap<PathBuf, (Identity, HeldRead)>> {
        self.documents
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// How many times a file was parsed.
    pub(super) fn parses(&self) -> u64 {
        self.parses.load(Ordering::Relaxed)
    }

    /// The document at `path`: the one kept while the file is the one it
    /// was parsed from, and otherwise parsed now.
    pub(super) fn read(&self, path: &Path) -> Option<HeldRead> {
        self.read_by(path, Identity::of)
    }

    /// As [`Kept::read`], each look at the file giving the identity that
    /// `identity` makes of it.
    fn read_by(&self, path: &Path, identity: impl Fn(&Metadata) -> Identity) -> Option<HeldRead> {
        let standing = fs::metadata(path).ok().map(|file| identity(&file));
        if let (Some(standing), Some((kept, read))) = (standing, self.documents().get(path)) {
            if *kept == standing {
                return Some(read.clone());
            }
        }
        let parsed = self.parsed(path, identity);
        let mut documents = self.documents();
        match &parsed {
            Some((Some(settled), read)) => {
                documents.insert(path.to_path_buf(), (*settled, read.clone()));
            }
            _ => {
                documents.remove(path);
            }
        }
        parsed.map(|(_, read)| read)
    }

    /// The document at `path`, read from its file whatever is kept.
    pub(super) fn read_file(&self, path: &Path) -> Option<HeldRead> {
        self.parsed(path, Identity::of).map(|(_, read)| read)
    }

    /// The document at `path` parsed from its file, with the file's
    /// identity where it can be trusted. The identity is the opened
    /// file's, taken before its bytes are read, so a write meanwhile
    /// leaves an identity that no longer stands.
    fn parsed(
        &self,
        path: &Path,
        identity: impl Fn(&Metadata) -> Identity,
    ) -> Option<(Option<Identity>, HeldRead)> {
        let mut file = File::open(path).ok()?;
        let identity = identity(&file.metadata().ok()?);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos() as i128);
        let mut text = String::new();
        file.read_to_string(&mut text).ok()?;
        self.parses.fetch_add(1, Ordering::Relaxed);
        let document: Document<serde_json::Value> = serde_json::from_str(&text).ok()?;
        let read = HeldRead {
            version: document.version,
            document: read_document(document.state).ok()?,
        };
        Some((identity.settled(now).then_some(identity), read))
    }

    /// Lets go of the document at `path`, which a write replaced or
    /// removed. A file written just now has not settled, so the next read
    /// parses it.
    pub(super) fn forget(&self, path: &Path) {
        self.documents().remove(path);
    }

    /// Lets go of each document whose file is not among `paths`, a
    /// listing of every place's.
    pub(super) fn keep_only(&self, paths: &[PathBuf]) {
        let standing: BTreeSet<&PathBuf> = paths.iter().collect();
        self.documents().retain(|path, _| standing.contains(path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::tests::Scratch;

    /// Writes a document of the version `version` whose place is `mark`.
    fn write(path: &Path, version: u64, mark: &str) {
        let text = format!(r#"{{"version":{version},"state":{{"mark":"{mark}"}}}}"#);
        fs::write(path, text).expect("the document");
    }

    fn version(read: Option<HeldRead>) -> Option<u64> {
        read.map(|read| read.version)
    }

    /// One identity whatever the file, last changed `ago` nanoseconds ago.
    fn forced(ago: i128) -> impl Fn(&Metadata) -> Identity + Copy {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the clock")
            .as_nanos() as i128;
        let identity = Identity {
            device: 1,
            inode: 1,
            size: 1,
            changed: now - ago,
            modified: now - ago,
        };
        move |_| identity
    }

    /// The file's own identity, as though it was last changed a minute
    /// before.
    fn aged(file: &Metadata) -> Identity {
        let own = Identity::of(file);
        Identity {
            changed: own.changed - 30 * SETTLED,
            modified: own.modified - 30 * SETTLED,
            ..own
        }
    }

    #[test]
    fn a_file_written_twice_within_two_seconds_under_one_identity_is_read_again() {
        let scratch = Scratch::new("kept-quick");
        let path = scratch.path("one.json");
        let kept = Kept::default();
        let quick = forced(SETTLED / 2);
        write(&path, 1, "a");
        assert_eq!(version(kept.read_by(&path, quick)), Some(1));
        write(&path, 2, "b");
        assert_eq!(version(kept.read_by(&path, quick)), Some(2));
        assert_eq!(kept.parses(), 2);

        // The same two writes under one identity that had settled give the
        // first, so the age is what tells them apart.
        let settled = forced(SETTLED * 2);
        assert_eq!(version(kept.read_by(&path, settled)), Some(2));
        write(&path, 3, "c");
        assert_eq!(version(kept.read_by(&path, settled)), Some(2));
    }

    #[test]
    fn a_file_that_did_not_change_is_parsed_once_and_one_that_did_is_parsed_again() {
        let scratch = Scratch::new("kept-same");
        let path = scratch.path("one.json");
        let kept = Kept::default();
        write(&path, 1, "a");
        let first = kept.read_by(&path, aged).expect("the document");
        let second = kept.read_by(&path, aged).expect("the document");
        assert!(first.document.is_shared_with(&second.document));
        assert_eq!(kept.parses(), 1);

        // Another process writes as many bytes in place, and then renames a
        // file of as many over it.
        write(&path, 2, "b");
        assert_eq!(version(kept.read_by(&path, aged)), Some(2));
        let beside = scratch.path("beside");
        write(&beside, 3, "c");
        fs::rename(&beside, &path).expect("the rename");
        assert_eq!(version(kept.read_by(&path, aged)), Some(3));
        assert_eq!(kept.parses(), 3);
    }

    #[test]
    fn a_document_that_does_not_parse_is_not_kept_and_reads_once_mended() {
        let scratch = Scratch::new("kept-torn");
        let path = scratch.path("one.json");
        let kept = Kept::default();
        write(&path, 1, "a");
        assert_eq!(version(kept.read_by(&path, aged)), Some(1));
        for torn in ["{\"version\":", r#"{"version":2,"state":"a word"}"#] {
            fs::write(&path, torn).expect("the torn document");
            assert_eq!(kept.read_by(&path, aged), None);
            assert!(kept.documents().is_empty());
        }
        write(&path, 3, "c");
        assert_eq!(version(kept.read_by(&path, aged)), Some(3));
    }

    #[test]
    fn a_document_whose_file_is_gone_goes_at_the_next_listing() {
        let scratch = Scratch::new("kept-gone");
        let (one, two) = (scratch.path("one.json"), scratch.path("two.json"));
        let kept = Kept::default();
        write(&one, 1, "a");
        write(&two, 1, "b");
        kept.read_by(&one, aged);
        kept.read_by(&two, aged);
        kept.keep_only(std::slice::from_ref(&two));
        assert_eq!(kept.documents().keys().collect::<Vec<_>>(), [&two]);
    }
}
