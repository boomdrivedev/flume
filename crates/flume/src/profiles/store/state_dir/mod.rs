//! The store profile over the host's state directory.
//! Each place has a folder of its own, `$XDG_STATE_HOME/flume/places/<flat>/`,
//! the location flattened to one file name, which holds what the place's
//! stages write for flume, the lines of `made.jsonl` among it, and goes
//! whole when the place is removed
//! (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
//! The place's state is the fold of the events of flume's stores, and none
//! of it lies here (each-place-is-a-state-machine-built-from-its-events).
//! Neither does one of the computer's own documents: an account, the
//! watch, a drive's notes and live controls and a kept branch are each the
//! fold of the events of the computer's own store, whose texts that an
//! event names lie in the folder `places/host/`
//! (a-hosts-own-bookkeeping-stays-apart-from-every-drive). No document of
//! deliveries lies here: each delivery is an event of the store of its
//! drive, and a `deliveries.json` an earlier release left is read by nothing
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it),
//! and so is an `intents/` folder an earlier version wrote, which no key
//! reaches (an-upgrade-of-flume-or-sluice-starts-with-no-state). A file
//! an agent's command lists is written into the place's folder whole, beside and renamed over,
//! readable by the host's user alone, and goes with the folder. Nothing is
//! written into a repository
//! (flume-keeps-its-held-state-on-its-host-outside-every-repository).

use flume_seams::{PlaceId, Store, MADE};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The folder that holds each place's own folder.
pub const PLACES: &str = "places";

/// The folder in [`PLACES`] of the texts that the computer's own events name,
/// which is no place's.
pub const HOST_FOLDER: &str = "host";

/// The name of the place's own folder in [`PLACES`]: its location flattened
/// to one file name.
pub fn folder_name(place: &PlaceId) -> String {
    place.0.trim_start_matches('/').replace('/', "%")
}

/// The store in one state directory, `<state>/flume`.
#[derive(Clone, Debug)]
pub struct StateDir {
    root: PathBuf,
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
        StateDir { root: root.into() }
    }

    /// The directory the places' folders lie in.
    pub fn places(&self) -> PathBuf {
        self.root.join(PLACES)
    }

    fn folder_path(&self, place: &PlaceId) -> PathBuf {
        self.places().join(folder_name(place))
    }
}

impl Store for StateDir {
    /// Removes the place's folder where its flattened location names one
    /// entry of `places/`: a location that flattens to nothing, `.` or `..`
    /// names no folder of a place, and nothing is removed for it. A link in
    /// the folder's stead goes itself, and what it leads to stays.
    fn remove(&self, place: &PlaceId) {
        let flat = folder_name(place);
        let mut parts = Path::new(&flat).components();
        if let (Some(Component::Normal(_)), None) = (parts.next(), parts.next()) {
            let _ = fs::remove_dir_all(self.folder_path(place));
        }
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

    fn write_link(&self, place: &PlaceId, path: &str, target: &str) -> Result<(), String> {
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
        let made = fs::create_dir_all(directory).and_then(|()| {
            let temporary = directory.join(format!(
                ".{}.{}-{}.tmp",
                name.to_string_lossy(),
                std::process::id(),
                TEMPORARY.fetch_add(1, Ordering::Relaxed)
            ));
            std::os::unix::fs::symlink(target, &temporary)?;
            fs::rename(&temporary, file).inspect_err(|_| {
                let _ = fs::remove_file(&temporary);
            })
        });
        made.map_err(|error| format!("{path} could not be made a link: {error}"))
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
}
