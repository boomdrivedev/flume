//! The change profile: a change read at a revision.
//! Whether a standing change's planning is complete is OpenSpec's own
//! reading of it, whatever its schema, through the pinned `openspec
//! status --change <name> --json`; whether it exists, its tasks and
//! whether it is archived are read from its files with git alone. A change
//! lies at `openspec/changes/<name>` in the place.
//!
//! OpenSpec reads a change once for the files its `status` reads of the
//! revision, run in a checkout of those files alone made for that reading
//! and removed after it, and its reading is kept in flume's cache folder:
//! a read of the same files, at that revision or another, in any process,
//! gives the kept reading and unpacks nothing and runs no `openspec`.
//! Reading writes nothing to the place or the repository
//! (the-change-seam-reads-a-change-at-a-revision-and-writes-nothing), and
//! what a read killed before its end left in the cache folder is gone by
//! the next read.

use crate::git::{ChildCall, Git};
use crate::host::config;
use flume_seams::{Change, ChangeFacts, ChangeRead, Revision, Task, TaskGroup};
use sha2::{Digest as _, Sha256};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

/// The profile's name in a repository's binding, `change`.
pub const NAME: &str = "openspec";

const CHANGES: &str = "openspec/changes";
const ARCHIVE: &str = "openspec/changes/archive";

/// The change profile over OpenSpec, which keeps OpenSpec's readings and
/// the checkouts they are made in under its cache folder:
/// `$XDG_CACHE_HOME/flume/openspec` unless it is given one. Each git
/// process of the profile starts through the child call it holds.
#[derive(Clone)]
pub struct OpenSpec {
    cache: Option<PathBuf>,
    calls: ChildCall,
}

impl std::fmt::Debug for OpenSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenSpec")
            .field("cache", &self.cache)
            .finish_non_exhaustive()
    }
}

impl Change for OpenSpec {
    fn read_change(&self, repository: &str, revision: &Revision, name: &str) -> ChangeRead {
        match self.read(repository, revision, name) {
            Ok(facts) => ChangeRead::Read { facts },
            Err(reason) => ChangeRead::CouldNotRead { reason },
        }
    }

    fn path(&self, name: &str) -> String {
        format!("{CHANGES}/{name}")
    }
}

impl OpenSpec {
    /// The profile keeping its readings and checkouts in flume's cache,
    /// its git run through `calls`.
    pub fn new(calls: &ChildCall) -> OpenSpec {
        OpenSpec {
            cache: None,
            calls: calls.clone(),
        }
    }

    /// The profile keeping its readings and checkouts in `folder`, its git
    /// run through `calls`.
    pub fn cached_in(folder: impl Into<PathBuf>, calls: &ChildCall) -> OpenSpec {
        OpenSpec {
            cache: Some(folder.into()),
            calls: calls.clone(),
        }
    }

    /// The folder the profile keeps its readings and checkouts in.
    fn folder(&self) -> Result<PathBuf, String> {
        match &self.cache {
            Some(folder) => Ok(folder.clone()),
            None => config::flume_cache().map(|cache| cache.join("openspec")),
        }
    }

    fn read(
        &self,
        repository: &str,
        revision: &Revision,
        name: &str,
    ) -> Result<ChangeFacts, String> {
        let git = Git::at(repository, &self.calls);
        git.commit(&revision.0)?;
        let directory = format!("{CHANGES}/{name}");
        let exists = !git.files(&revision.0, &directory)?.is_empty();
        let archived_as = archived(&git, revision, name)?;
        let read_from = match (&archived_as, exists) {
            (Some(archived), false) => archived.clone(),
            _ => directory,
        };
        let (tasks, groups) = match git.file(&revision.0, &format!("{read_from}/tasks.md"))? {
            Some(text) => tasks(&text),
            None => (vec![], vec![]),
        };
        // A standing change's planning complete is OpenSpec's own reading,
        // whatever its schema, and not planned where OpenSpec reads no such
        // change (a-changes-planning-is-complete-as-openspec-reads-it). An
        // archived change that no longer stands was planned before it was
        // archived, and OpenSpec reads only a change that stands; a change
        // neither standing nor archived is not planned, with no `openspec` run.
        let planning_complete = if exists {
            self.status(&git, revision, name)?.unwrap_or(false)
        } else {
            archived_as.is_some()
        };
        Ok(ChangeFacts {
            exists,
            planning_complete,
            tasks,
            archived: archived_as.is_some(),
            groups,
        })
    }

    /// Whether OpenSpec reads the change's planning complete at the
    /// revision, through the pinned `openspec status`; `None` where it
    /// reads no such change.
    ///
    /// The reading is OpenSpec's for the files its `status --change` reads
    /// of the revision ([`Inputs`]), made once for those files and the
    /// `openspec` that reads them and kept in the folder's readings: a
    /// read of the same files gives the kept reading, makes no checkout
    /// and runs no `openspec`. One process at a time makes a reading of
    /// the same files, and the others wait for it and take it. Each read
    /// first removes what a read killed before its end left in the
    /// folder's checkouts.
    pub fn status(
        &self,
        git: &Git,
        revision: &Revision,
        name: &str,
    ) -> Result<Option<bool>, String> {
        let folder = self.folder()?;
        let checkouts = folder.join(CHECKOUTS);
        sweep(&checkouts);
        let inputs = Inputs::of(git, revision, name)?;
        if !inputs.stands {
            // OpenSpec's `status --change` refuses a change whose folder
            // does not stand (`validateChangeExists`): it reads no such
            // change.
            return Ok(None);
        }
        let readings = folder.join(READINGS);
        let key = inputs.key(name);
        if let Some(read) = kept(&readings, &key) {
            return Ok(read);
        }
        std::fs::create_dir_all(&readings).map_err(|error| {
            format!(
                "the readings' folder {} could not be made: {error}",
                readings.display()
            )
        })?;
        let _making = Making::take(&readings, &key)?;
        if let Some(read) = kept(&readings, &key) {
            return Ok(read);
        }
        let read = run(
            Checkout::of(&checkouts, git, revision, &inputs)?.path(),
            name,
        )?;
        keep(&readings, &key, read);
        Ok(read)
    }
}

/// The archive's directory for the change, `<date>-<name>`, where the
/// revision holds one; the newest where it holds several.
fn archived(git: &Git, revision: &Revision, name: &str) -> Result<Option<String>, String> {
    let suffix = format!("-{name}");
    let mut held: Vec<String> = git
        .names(&revision.0, ARCHIVE)?
        .into_iter()
        .filter(|entry| {
            entry.strip_suffix(&suffix).is_some_and(|date| {
                date.len() == 10
                    && date.bytes().enumerate().all(|(n, b)| {
                        matches!(n, 4 | 7) == (b == b'-') && (b == b'-' || b.is_ascii_digit())
                    })
            })
        })
        .collect();
    held.sort();
    Ok(held.pop().map(|entry| format!("{ARCHIVE}/{entry}")))
}

/// The `- [ ]` and `- [x]` lines of a tasks file, in order, each in
/// its task group: a `## <n>. <title>` heading starts a group holding the
/// tasks under it, the tasks above every heading are a group with no
/// number or title, and any other heading starts no group.
pub fn tasks(text: &str) -> (Vec<Task>, Vec<TaskGroup>) {
    let mut tasks = vec![];
    let mut groups = vec![];
    for line in text.lines() {
        if let Some(group) = heading(line) {
            groups.push(group);
            continue;
        }
        let Some((text, ticked)) = checkbox(line) else {
            continue;
        };
        if groups.is_empty() {
            groups.push(TaskGroup::default());
        }
        tasks.push(Task {
            text,
            ticked,
            group: Some(groups.len() - 1),
        });
    }
    (tasks, groups)
}

/// A `## <n>. <title>` heading's group, its number the digits and its
/// title what follows the dot.
fn heading(line: &str) -> Option<TaskGroup> {
    let rest = line.strip_prefix("## ")?.trim_start();
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (number, rest) = rest.split_at(digits);
    let title = rest.strip_prefix('.')?;
    if number.is_empty() || !title.starts_with(char::is_whitespace) {
        return None;
    }
    let title = title.trim();
    (!title.is_empty()).then(|| TaskGroup {
        number: Some(number.to_string()),
        title: Some(title.to_string()),
    })
}

/// A `- [ ]` or `- [x]` line's text and whether it is ticked.
fn checkbox(line: &str) -> Option<(String, bool)> {
    let line = line.trim_start();
    let rest = line
        .strip_prefix("- [")
        .or_else(|| line.strip_prefix("* ["))?;
    let mut chars = rest.chars();
    let mark = chars.next()?;
    let rest = chars.as_str().strip_prefix(']')?;
    let ticked = match mark {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    let text = rest.strip_prefix(' ').unwrap_or(rest).trim_end();
    Some((text.to_string(), ticked))
}

/// The configuration OpenSpec reads at the root, `config.yaml` before
/// `config.yml` (`resolveConfigFilePath`).
const CONFIG_YAML: &str = "openspec/config.yaml";
const CONFIG_YML: &str = "openspec/config.yml";
/// The project's own schemas (`getProjectSchemasDir`).
const SCHEMAS: &str = "openspec/schemas";
/// The specs' folder, which OpenSpec reads only as standing or not.
const SPECS: &str = "openspec/specs";
/// A store's mark in `specs/` or `changes/`, which makes that folder no
/// planning of the root's (`classifyOpenSpecDir`).
const SPECS_STORE: &str = "openspec/specs/.openspec-store/store.yaml";
const CHANGES_STORE: &str = "openspec/changes/.openspec-store/store.yaml";

/// The cache folder's readings, each `openspec status`'s by its key.
const READINGS: &str = "readings";
/// The cache folder's checkouts, each made for one making of a reading.
const CHECKOUTS: &str = "checkouts";
/// How long a reading is kept from its making: a reading no read has
/// asked for since is made again by the next.
const KEPT_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// What the pinned `openspec status --change <name>` reads of a revision,
/// as OpenSpec 1.14.3 reads it, and nothing else of the revision:
/// - its root, the nearest `openspec/` holding `specs/` or `changes/`
///   where neither is a store's, with no `.openspec-store/store.yaml`
///   (`findQualifyingRootSync`, `classifyOpenSpecDir`);
/// - the project's configuration, `openspec/config.yaml` or `config.yml`,
///   for its store and its schema (`readStorePointer`,
///   `resolveSchemaForChange`);
/// - each project schema's `openspec/schemas/<schema>/schema.yaml`
///   (`listSchemas`, `resolveSchema`), and none of its templates;
/// - every file of the change's folder (`validateChangeExists`,
///   `findNestedChangesIn`, `readChangeMetadata`, `detectCompleted`).
///
/// It reads no spec, no other change and nothing of the archive, which
/// are most of a repository's `openspec/`.
struct Inputs {
    /// Whether the change's folder stands at the revision.
    stands: bool,
    /// Whether `openspec/specs/` stands at the revision.
    specs: bool,
    /// What a checkout writes: the change's folder and each other file
    /// above that the revision holds.
    paths: Vec<String>,
    /// Each file above by its mode, object and path, and the specs'
    /// folder by its path alone: what a reading is kept by.
    listing: String,
}

impl Inputs {
    fn of(git: &Git, revision: &Revision, name: &str) -> Result<Inputs, String> {
        let change = format!("{CHANGES}/{name}");
        let within = format!("{change}/");
        // `-t` lists each folder on the way to a path, `openspec/specs`
        // among them, and no file of it but the store's mark.
        let listed = git.bytes(&[
            "ls-tree",
            "-r",
            "-t",
            "-z",
            &revision.0,
            "--",
            CONFIG_YAML,
            CONFIG_YML,
            SCHEMAS,
            SPECS_STORE,
            CHANGES_STORE,
            &change,
        ])?;
        let mut inputs = Inputs {
            stands: false,
            specs: false,
            paths: vec![],
            listing: String::new(),
        };
        for entry in listed
            .split(|byte| *byte == 0)
            .filter(|entry| !entry.is_empty())
        {
            let entry = String::from_utf8_lossy(entry);
            let Some((object, path)) = entry.split_once('\t') else {
                continue;
            };
            let mut object = object.split(' ');
            let (Some(mode), Some(kind), Some(id)) = (object.next(), object.next(), object.next())
            else {
                continue;
            };
            if kind == "tree" {
                if path == SPECS {
                    inputs.specs = true;
                    inputs.listing.push_str(&format!("tree {path}\n"));
                }
                inputs.stands |= path == change;
                continue;
            }
            let in_change = path.starts_with(&within);
            if !(in_change
                || [CONFIG_YAML, CONFIG_YML, SPECS_STORE, CHANGES_STORE].contains(&path)
                || schema_file(path))
            {
                continue;
            }
            inputs.listing.push_str(&format!("{mode} {id} {path}\n"));
            if !in_change {
                inputs.paths.push(path.to_string());
            }
        }
        if inputs.stands {
            inputs.paths.push(change);
        }
        Ok(inputs)
    }

    /// What OpenSpec's reading of these files is kept by: the files, the
    /// change's name, and what else the read takes from the host, the
    /// `openspec` that reads them and the user's own schemas.
    fn key(&self, name: &str) -> String {
        let mut hash = Sha256::new();
        hash.update(format!(
            "flume openspec status 1\nprogram {}\nuser schemas {}\nchange {name}\n",
            program(),
            user_schemas()
        ));
        hash.update(&self.listing);
        hash.finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

/// Whether `path` is a project schema's `schema.yaml`.
fn schema_file(path: &str) -> bool {
    path.strip_prefix("openspec/schemas/")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(schema, file)| !schema.is_empty() && file == "schema.yaml")
}

/// The `openspec` a read runs, as `PATH` finds it: its path with every
/// link resolved, its length and when it was written.
fn program() -> String {
    use std::os::unix::fs::PermissionsExt as _;
    let Some(path) = std::env::var_os("PATH") else {
        return String::new();
    };
    std::env::split_paths(&path)
        .map(|dir| dir.join("openspec"))
        .find_map(|candidate| {
            let held = std::fs::metadata(&candidate).ok()?;
            (held.is_file() && held.permissions().mode() & 0o111 != 0).then(|| {
                let real = candidate.canonicalize().unwrap_or(candidate);
                format!(
                    "{} {} {:?}",
                    real.display(),
                    held.len(),
                    held.modified().ok()
                )
            })
        })
        .unwrap_or_default()
}

/// The schemas OpenSpec finds in the user's own folder,
/// `$XDG_DATA_HOME/openspec/schemas` or `~/.local/share/openspec/schemas`
/// (`getUserSchemasDir`), each by its name and its `schema.yaml`'s length
/// and when it was written.
fn user_schemas() -> String {
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    let Some(entries) = data.and_then(|data| std::fs::read_dir(data.join("openspec/schemas")).ok())
    else {
        return String::new();
    };
    let mut schemas: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let schema = std::fs::metadata(entry.path().join("schema.yaml")).ok()?;
            Some(format!(
                "{} {} {:?}",
                entry.file_name().to_string_lossy(),
                schema.len(),
                schema.modified().ok()
            ))
        })
        .collect();
    schemas.sort();
    schemas.join("; ")
}

/// The reading kept for `key`, where one is.
fn kept(readings: &Path, key: &str) -> Option<Option<bool>> {
    match std::fs::read_to_string(readings.join(key)).ok()?.as_str() {
        "true" => Some(Some(true)),
        "false" => Some(Some(false)),
        "none" => Some(None),
        _ => None,
    }
}

/// Keeps `read` for `key`, written whole or not at all, then removes each
/// reading made longer ago than [`KEPT_FOR`]. A reading that cannot be
/// kept is made again by the next read.
fn keep(readings: &Path, key: &str, read: Option<bool>) {
    let words = match read {
        Some(true) => "true",
        Some(false) => "false",
        None => "none",
    };
    let part = readings.join(format!(
        "{key}.{}-{}.part",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    if std::fs::write(&part, words)
        .and_then(|()| std::fs::rename(&part, readings.join(key)))
        .is_err()
    {
        let _ = std::fs::remove_file(&part);
    }
    let Ok(entries) = std::fs::read_dir(readings) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|held| held.modified())
            .ok()
            .and_then(|made| now.duration_since(made).ok())
            .is_some_and(|age| age > KEPT_FOR);
        if old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Whether `file` is still the file at `path`, which another process
/// has not removed since it was opened.
fn still_linked(file: &File, path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    match (file.metadata(), std::fs::metadata(path)) {
        (Ok(held), Ok(named)) => held.dev() == named.dev() && held.ino() == named.ino(),
        _ => false,
    }
}

/// The making of one key's reading, by one process at a time: a lock on
/// `<key>.lock` in the readings, which goes with the process that holds
/// it, and the file removed once the making ends.
struct Making {
    held: PathBuf,
    lock: File,
}

impl Making {
    fn take(readings: &Path, key: &str) -> Result<Making, String> {
        let held = readings.join(format!("{key}.lock"));
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&held)
            .and_then(|lock| lock.lock().map(|()| lock))
            .map_err(|error| {
                format!(
                    "the reading's lock {} could not be taken: {error}",
                    held.display()
                )
            })?;
        Ok(Making { held, lock })
    }
}

impl Drop for Making {
    fn drop(&mut self) {
        if still_linked(&self.lock, &self.held) {
            let _ = std::fs::remove_file(&self.held);
        }
    }
}

/// Removes what each read killed before its end left in `checkouts`: a
/// checkout whose lock no process holds, since a lock goes with the
/// process that took it, and its lock with it; and a checkout whose lock
/// is gone, which a removal cut short left.
fn sweep(checkouts: &Path) {
    let Ok(entries) = std::fs::read_dir(checkouts) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(id) = name.strip_suffix(".lock") {
            let Ok(lock) = OpenOptions::new().write(true).open(&path) else {
                continue;
            };
            if lock.try_lock().is_ok() && still_linked(&lock, &path) {
                let _ = std::fs::remove_dir_all(checkouts.join(id));
                let _ = std::fs::remove_file(&path);
            }
        } else if entry.file_type().is_ok_and(|kind| kind.is_dir())
            && !checkouts.join(format!("{name}.lock")).exists()
        {
            let _ = std::fs::remove_dir_all(&path);
        }
    }
}

/// A checkout of what OpenSpec reads of a revision, made for one making
/// of a reading in the cache folder's checkouts and removed when dropped.
/// It is `<id>` beside its lock `<id>.lock`, which it holds from before
/// the folder is made until after it is removed, so a sweep removes no
/// checkout whose read still runs.
struct Checkout {
    directory: PathBuf,
    held: PathBuf,
    _lock: File,
}

impl Drop for Checkout {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
        let _ = std::fs::remove_file(&self.held);
    }
}

impl Checkout {
    fn of(
        checkouts: &Path,
        git: &Git,
        revision: &Revision,
        inputs: &Inputs,
    ) -> Result<Checkout, String> {
        let checkout = Checkout::made(checkouts).map_err(|error| {
            format!(
                "a checkout for the read could not be made in {}: {error}",
                checkouts.display()
            )
        })?;
        let mut archive = vec![
            "--literal-pathspecs",
            "archive",
            "--format=tar",
            &revision.0,
            "--",
        ];
        archive.extend(inputs.paths.iter().map(String::as_str));
        let archive = git.bytes(&archive)?;
        let mut tar = Command::new("tar")
            .arg("-x")
            .arg("-C")
            .arg(&checkout.directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("tar could not run: {error}"))?;
        {
            use std::io::Write;
            let mut stdin = tar.stdin.take().ok_or("tar took no input")?;
            stdin
                .write_all(&archive)
                .map_err(|error| format!("the checkout could not be written: {error}"))?;
        }
        let done = tar
            .wait_with_output()
            .map_err(|error| format!("tar could not run: {error}"))?;
        if !done.status.success() {
            return Err(format!(
                "the checkout could not be written: {}",
                String::from_utf8_lossy(&done.stderr).trim()
            ));
        }
        if inputs.specs {
            std::fs::create_dir_all(checkout.directory.join(SPECS))
                .map_err(|error| format!("the checkout could not be written: {error}"))?;
        }
        Ok(checkout)
    }

    fn path(&self) -> &Path {
        &self.directory
    }

    /// A checkout's folder, empty, and its lock, held. A sweep that took
    /// the lock between its making and its taking removed it, and another
    /// is made.
    fn made(checkouts: &Path) -> std::io::Result<Checkout> {
        std::fs::create_dir_all(checkouts)?;
        let mut tries = 0;
        loop {
            tries += 1;
            let id = format!(
                "{}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
                SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .map_or(0, |since| since.as_nanos())
            );
            let held = checkouts.join(format!("{id}.lock"));
            let lock = match OpenOptions::new().write(true).create_new(true).open(&held) {
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists && tries < 8 => {
                    continue
                }
                made => made?,
            };
            lock.lock()?;
            if !still_linked(&lock, &held) {
                if tries < 8 {
                    continue;
                }
                return Err(std::io::Error::other(
                    "each lock made for it was removed by a sweep",
                ));
            }
            let directory = checkouts.join(&id);
            if let Err(error) = std::fs::create_dir(&directory) {
                let _ = std::fs::remove_file(&held);
                return Err(error);
            }
            return Ok(Checkout {
                directory,
                held,
                _lock: lock,
            });
        }
    }
}

/// What the pinned `openspec status --change <name> --json` reads in
/// `checkout`: whether the change's planning is complete, `None` where it
/// reads no such change.
fn run(checkout: &Path, name: &str) -> Result<Option<bool>, String> {
    let output = Command::new("openspec")
        .args(["status", "--change", name, "--json"])
        .current_dir(checkout)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("openspec could not run: {error}"))?;
    let read: serde_json::Value = match serde_json::from_slice(&output.stdout) {
        Ok(read) => read,
        Err(_) => {
            return Err(format!(
                "openspec status --change {name} gave no answer: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    };
    match read.get("isPlanningComplete").and_then(|v| v.as_bool()) {
        Some(complete) => Ok(Some(complete)),
        None if !output.status.success() => Ok(None),
        None => Err(format!(
            "openspec status --change {name} named no isPlanningComplete"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(text: &str, ticked: bool, group: usize) -> Task {
        Task {
            text: text.into(),
            ticked,
            group: Some(group),
        }
    }

    fn group(number: &str, title: &str) -> TaskGroup {
        TaskGroup {
            number: Some(number.into()),
            title: Some(title.into()),
        }
    }

    /// A scratch repository of the test's own, removed when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(label: &str) -> Scratch {
            let dir = std::env::temp_dir().join(format!(
                "flume-openspec-unit-{label}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("the test's scratch");
            let scratch = Scratch(dir.canonicalize().expect("the scratch's path"));
            scratch.git(&["init", "--quiet", "--initial-branch=main"]);
            scratch
        }

        /// Writes `files` and commits them, giving the commit.
        fn commit(&self, files: &[(&str, &str)]) -> Revision {
            for (path, text) in files {
                let path = self.0.join("repository").join(path);
                std::fs::create_dir_all(path.parent().expect("a folder")).expect("its folder");
                std::fs::write(path, text).expect("the file");
            }
            self.git(&["add", "--all"]);
            self.git(&["commit", "--quiet", "--allow-empty", "-m", "the files"]);
            Revision::new(self.git(&["rev-parse", "HEAD"]).trim())
        }

        fn git(&self, args: &[&str]) -> String {
            let repository = self.0.join("repository");
            std::fs::create_dir_all(&repository).expect("the repository");
            let output = Command::new("git")
                .arg("-C")
                .arg(&repository)
                .args(["-c", "user.name=flume tests"])
                .args(["-c", "user.email=tests@flume.invalid"])
                .args(["-c", "commit.gpgsign=false"])
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .expect("git runs");
            assert!(
                output.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).expect("git's words")
        }

        fn repository(&self) -> Git {
            Git::at(
                &self.0.join("repository").to_string_lossy(),
                &crate::git::direct(&self.0.join("state")),
            )
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Every file and folder under `dir`, by its path from it.
    fn written(dir: &Path) -> Vec<String> {
        let mut found = vec![];
        let mut folders = vec![dir.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).expect("the folder").flatten() {
                let path = entry.path();
                let mut named = path
                    .strip_prefix(dir)
                    .expect("under the checkout")
                    .to_string_lossy()
                    .into_owned();
                if entry.file_type().expect("its kind").is_dir() {
                    folders.push(path);
                    named.push('/');
                }
                found.push(named);
            }
        }
        found.sort();
        found
    }

    /// A repository's `openspec/` with more than one change: its specs,
    /// its archive, another change named as the change's name begins and a
    /// project schema with its templates.
    const OPENSPEC: [(&str, &str); 11] = [
        ("README", "a scratch repository\n"),
        ("openspec/config.yaml", "schema: spec-driven\n"),
        ("openspec/project.md", "# Project\n"),
        ("openspec/specs/one/spec.md", "# One\n"),
        ("openspec/schemas/own/schema.yaml", "name: own\n"),
        ("openspec/schemas/own/templates/proposal.md", "# Proposal\n"),
        (
            "openspec/changes/plan/.openspec.yaml",
            "schema: spec-driven\n",
        ),
        ("openspec/changes/plan/proposal.md", "# Proposal\n"),
        ("openspec/changes/plan/specs/one/spec.md", "# One\n"),
        ("openspec/changes/planned/proposal.md", "# Another\n"),
        (
            "openspec/changes/archive/2026-10-28-old/proposal.md",
            "# Old\n",
        ),
    ];

    #[test]
    fn a_checkout_holds_only_what_openspec_status_reads() {
        let scratch = Scratch::new("holds");
        let revision = scratch.commit(&OPENSPEC);
        let git = scratch.repository();
        let inputs = Inputs::of(&git, &revision, "plan").expect("the inputs");
        assert!(inputs.stands && inputs.specs);
        let checkouts = scratch.0.join("checkouts");
        let checkout = Checkout::of(&checkouts, &git, &revision, &inputs).expect("a checkout");
        assert_eq!(
            written(checkout.path()),
            [
                "openspec/",
                "openspec/changes/",
                "openspec/changes/plan/",
                "openspec/changes/plan/.openspec.yaml",
                "openspec/changes/plan/proposal.md",
                "openspec/changes/plan/specs/",
                "openspec/changes/plan/specs/one/",
                "openspec/changes/plan/specs/one/spec.md",
                "openspec/config.yaml",
                "openspec/schemas/",
                "openspec/schemas/own/",
                "openspec/schemas/own/schema.yaml",
                "openspec/specs/",
            ],
            "no spec, other change, archive, template or other file of the revision"
        );
        drop(checkout);
        assert_eq!(
            written(&checkouts),
            Vec::<String>::new(),
            "its checkout goes with it"
        );
        let absent = Inputs::of(&git, &revision, "absent").expect("the inputs");
        assert!(!absent.stands, "a change whose folder is not there");
    }

    #[test]
    fn a_reading_is_kept_by_the_files_openspec_status_reads() {
        let scratch = Scratch::new("kept-by");
        let git = scratch.repository();
        let key = |revision: &Revision| {
            Inputs::of(&git, revision, "plan")
                .expect("the inputs")
                .key("plan")
        };
        let first = key(&scratch.commit(&OPENSPEC));
        for unread in [
            ("README", "read by no one\n"),
            ("openspec/project.md", "# Project, again\n"),
            ("openspec/specs/one/spec.md", "# One, again\n"),
            ("openspec/specs/two/spec.md", "# Two\n"),
            ("openspec/schemas/own/templates/proposal.md", "# Again\n"),
            ("openspec/changes/planned/proposal.md", "# Again\n"),
            (
                "openspec/changes/archive/2026-10-29-new/proposal.md",
                "# New\n",
            ),
        ] {
            assert_eq!(
                key(&scratch.commit(&[unread])),
                first,
                "{} is no file openspec status reads",
                unread.0
            );
        }
        let mut seen = vec![first];
        for read in [
            ("openspec/changes/plan/design.md", "# Design\n"),
            ("openspec/changes/plan/specs/one/spec.md", "# One, again\n"),
            ("openspec/config.yaml", "schema: own\n"),
            ("openspec/config.yml", "schema: own\n"),
            ("openspec/schemas/own/schema.yaml", "name: own, again\n"),
            ("openspec/schemas/new/schema.yaml", "name: new\n"),
            ("openspec/changes/.openspec-store/store.yaml", "id: a\n"),
            ("openspec/specs/.openspec-store/store.yaml", "id: a\n"),
        ] {
            let now = key(&scratch.commit(&[read]));
            assert!(
                !seen.contains(&now),
                "{} is a file openspec status reads",
                read.0
            );
            seen.push(now);
        }
        scratch.git(&["rm", "--quiet", "-r", "openspec/specs"]);
        assert!(
            !seen.contains(&key(&scratch.commit(&[]))),
            "whether openspec/specs stands is read"
        );
    }

    #[test]
    fn a_tasks_file_gives_its_checkbox_lines_in_order() {
        let text = "# Tasks\n\n## 1. One\n\n- [ ] 1.1 first\n- [x] 1.2 second\n  - [X] 1.3 nested\nnot - [ ] a task\n- [~] 1.4 neither\n";
        assert_eq!(
            tasks(text),
            (
                vec![
                    task("1.1 first", false, 0),
                    task("1.2 second", true, 0),
                    task("1.3 nested", true, 0),
                ],
                vec![group("1", "One")]
            )
        );
    }

    #[test]
    fn groups_are_read_from_their_headings() {
        let text = "# Tasks\n\n## 1. Parser\n\n- [x] 1.1 the grammar\n- [ ] 1.2 the parser\n\n## 2. Tests\n\n- [ ] 2.1 its tests\n";
        assert_eq!(
            tasks(text),
            (
                vec![
                    task("1.1 the grammar", true, 0),
                    task("1.2 the parser", false, 0),
                    task("2.1 its tests", false, 1),
                ],
                vec![group("1", "Parser"), group("2", "Tests")]
            )
        );
    }

    #[test]
    fn tasks_above_every_heading_are_a_group_of_their_own() {
        let text = "# Tasks\n\n- [ ] first\n\n## 1. Parser\n\n- [ ] 1.1 the parser\n";
        assert_eq!(
            tasks(text),
            (
                vec![task("first", false, 0), task("1.1 the parser", false, 1)],
                vec![TaskGroup::default(), group("1", "Parser")]
            )
        );
        assert_eq!(
            tasks("- [x] alone\n"),
            (vec![task("alone", true, 0)], vec![TaskGroup::default()]),
            "a file with no heading"
        );
        assert_eq!(tasks("# Tasks\n"), (vec![], vec![]), "no task, no group");
    }

    #[test]
    fn any_other_heading_starts_no_group() {
        let text = "## 1. Parser\n- [ ] 1.1 a\n### 1.2 detail\n## Notes\n## 2.no space\n## 3.\n# 4. Top\n##5. Tight\n- [ ] 1.2 b\n";
        assert_eq!(
            tasks(text),
            (
                vec![task("1.1 a", false, 0), task("1.2 b", false, 0)],
                vec![group("1", "Parser")]
            )
        );
        assert_eq!(
            heading("## 12.  Many  words "),
            Some(group("12", "Many  words"))
        );
    }
}
