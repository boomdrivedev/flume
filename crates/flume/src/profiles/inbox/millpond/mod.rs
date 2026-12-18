//! The host's inbox's `millpond` profile: it keeps a drive's follows as
//! one source of the drive's millpond settings, which headwater declares
//! and reads, read and recorded by millpond's own commands
//! (a-drive-follows-releases-by-one-choice-and-one-yes,
//! a-drives-follows-are-one-source-of-its-settings).
//!
//! It reads the drive's settings by `millpond settings --drive <drive>
//! --json`, run from `PATH`, as `recorded.text`, none where `recorded` is
//! null. It forms one entry for each repository of each follow, in the
//! order given, naming the follow's id, the repository and its packages,
//! and edits the recorded text as a TOML document, so every other table,
//! key and comment stays as recorded:
//!
//! - where the source names the same entries, the entries and each
//!   entry's packages taken as sets, it records nothing, `Alike`;
//! - where the source stands, it replaces its `config.follows` alone, and
//!   keeps its `host`, its `schedule` and every other key;
//! - where no source stands, it adds one, its `host` millpond's name of
//!   this host from `millpond status --drive <drive> --json` and its
//!   `schedule` each hour;
//! - where no entry remains, the source goes whole, and where none stood,
//!   it records nothing.
//!
//! It writes the new text to a file of its own under the system's
//! temporary folder, records it by `millpond settings --drive <drive>
//! --set <file> --json`, removes the file, and answers `Recorded` at exit
//! 0. Recorded text that does not parse as TOML is refused, naming the
//! drive and why, and nothing is written over it. A run that exits other
//! than 0 is refused in millpond's words, the text after `millpond: `. A
//! run of millpond is ended past its bound, 120 seconds, more than
//! millpond's own two waits of 30 seconds, and refused naming the command
//! and the bound; no run outlives the keep that started it
//! (a-leaked-child-fails-its-test).

use crate::host::process::{program_path, run_bounded_read, Bounded};
use flume_seams::inbox::{Inbox, Kept};
use flume_seams::Follow;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table};

/// The profile's name, as `[host] inbox` binds it.
pub const NAME: &str = "millpond";

/// The program the profile runs, from `PATH`.
pub const PROGRAM: &str = "millpond";

/// The bound on each run of millpond: more than millpond's own two waits
/// of 30 seconds, for a held store and for the cloud.
pub const BOUND: Duration = Duration::from_secs(120);

/// The source's names: its adapter, its keys and its schedule, each a
/// draft that the person settles on the configuration page
/// (a-settings-names-are-settled-on-its-draft-documentation), in one
/// table, so a settled name changes here alone.
pub struct SourceNames {
    /// The adapter of the source, `[adapters.<adapter>]`, which headwater
    /// declares.
    pub adapter: &'static str,
    /// The adapter's key that names the host the source runs on.
    pub host: &'static str,
    /// The adapter's key that names when the source runs.
    pub schedule: &'static str,
    /// The adapter's table of the source's own configuration.
    pub config: &'static str,
    /// The configuration's list of entries, one for each repository of
    /// each follow.
    pub follows: &'static str,
    /// An entry's key naming the follow's id.
    pub follow: &'static str,
    /// An entry's key naming the repository.
    pub repository: &'static str,
    /// An entry's key naming the repository's packages.
    pub packages: &'static str,
    /// The schedule of a source made new, five-field cron: each hour.
    pub each_hour: &'static str,
}

/// The source's names as drafted.
pub const SOURCE: SourceNames = SourceNames {
    adapter: "headwater-follows",
    host: "host",
    schedule: "schedule",
    config: "config",
    follows: "follows",
    follow: "follow",
    repository: "repository",
    packages: "packages",
    each_hour: "0 * * * *",
};

/// The table of a settings' adapters.
const ADAPTERS: &str = "adapters";

/// One entry of the source: a follow's id, a repository it reads, and
/// the repository's packages, taken as a set.
type Entry = (String, String, BTreeSet<String>);

/// The inbox over millpond's own commands.
pub struct MillpondInbox {
    /// The `PATH` millpond is found on and run with; the process's own
    /// where none is given.
    path: Option<OsString>,
    /// The folder a file of new settings is written in: the system's
    /// temporary folder.
    temp: PathBuf,
    /// The bound on each run of millpond.
    bound: Duration,
}

impl Default for MillpondInbox {
    fn default() -> Self {
        MillpondInbox::new()
    }
}

impl MillpondInbox {
    /// The inbox that runs millpond from the process's `PATH`, writes its
    /// files under the system's temporary folder, and ends each run past
    /// [`BOUND`].
    pub fn new() -> MillpondInbox {
        MillpondInbox {
            path: None,
            temp: std::env::temp_dir(),
            bound: BOUND,
        }
    }

    /// This inbox running millpond from `path` in place of the process's
    /// `PATH`.
    pub fn on_path(mut self, path: impl Into<OsString>) -> MillpondInbox {
        self.path = Some(path.into());
        self
    }

    /// This inbox writing its files under `temp`.
    pub fn with_temp(mut self, temp: impl Into<PathBuf>) -> MillpondInbox {
        self.temp = temp.into();
        self
    }

    /// This inbox ending each run past `bound`.
    pub fn with_bound(mut self, bound: Duration) -> MillpondInbox {
        self.bound = bound;
        self
    }

    /// The `PATH` millpond runs from.
    fn path(&self) -> OsString {
        self.path
            .clone()
            .or_else(|| std::env::var_os("PATH"))
            .unwrap_or_default()
    }

    /// `millpond <arguments>` run to its end within the bound: its output
    /// at exit 0, or the refusal in millpond's words, or naming the
    /// command and the bound.
    fn run(&self, arguments: &[&str]) -> Result<String, String> {
        let path = self.path();
        let named = format!("{PROGRAM} {}", arguments.join(" "));
        let program = program_path(PROGRAM, &path.to_string_lossy())
            .ok_or_else(|| format!("{PROGRAM} is not on PATH"))?;
        let mut command = Command::new(program);
        command.args(arguments).env("PATH", &path);
        match run_bounded_read(command, self.bound)
            .map_err(|why| format!("{named} could not run: {why}"))?
        {
            (Bounded::Exited { success: true, .. }, output) => Ok(output.unwrap_or_default()),
            (Bounded::Exited { code, errors, .. }, _) => Err(words(&errors, code)),
            (Bounded::Unanswered, _) => Err(format!(
                "{named} did not exit within {}, and was ended",
                span(self.bound)
            )),
        }
    }

    /// The drive's settings as recorded, none where none are.
    fn recorded(&self, drive: &str) -> Result<Option<String>, String> {
        let answer = self.run(&["settings", "--drive", drive, "--json"])?;
        let read: serde_json::Value = serde_json::from_str(&answer).map_err(|error| {
            format!("{PROGRAM} settings --drive {drive} --json answered no JSON: {error}")
        })?;
        match &read["recorded"] {
            serde_json::Value::Null => Ok(None),
            recorded => recorded["text"]
                .as_str()
                .map(|text| Some(text.to_string()))
                .ok_or_else(|| {
                    format!("{PROGRAM} settings --drive {drive} --json answered no recorded text")
                }),
        }
    }

    /// millpond's name of this host, as its status for the drive gives it.
    fn host(&self, drive: &str) -> Result<String, String> {
        let answer = self.run(&["status", "--drive", drive, "--json"])?;
        let read: serde_json::Value = serde_json::from_str(&answer).map_err(|error| {
            format!("{PROGRAM} status --drive {drive} --json answered no JSON: {error}")
        })?;
        read["host"]
            .as_str()
            .filter(|host| !host.is_empty())
            .map(str::to_string)
            .ok_or_else(|| format!("{PROGRAM} status --drive {drive} --json answered no host"))
    }

    /// `text` recorded as the drive's settings, through a file of the
    /// profile's own, removed after the run whatever it answered.
    fn record(&self, drive: &str, text: &str) -> Result<Kept, String> {
        let file = self.file()?;
        std::fs::write(&file, text).map_err(|error| format!("{}: {error}", file.display()))?;
        let set = file.to_string_lossy().into_owned();
        let recorded = self.run(&["settings", "--drive", drive, "--set", &set, "--json"]);
        let _ = std::fs::remove_file(&file);
        recorded.map(|_| Kept::Recorded)
    }

    /// A new file's path under the temporary folder, made empty for this
    /// recording alone.
    fn file(&self) -> Result<PathBuf, String> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = self.temp.join(format!(
                "flume-settings-{}-{}.toml",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(_) => return Ok(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("{}: {error}", path.display())),
            }
        }
    }
}

/// millpond's words of a refusal: the text after `millpond: ` of its last
/// line that has one, else all it said, else its exit.
fn words(errors: &str, code: Option<i32>) -> String {
    let prefix = format!("{PROGRAM}: ");
    if let Some(said) = errors
        .lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix(&prefix))
    {
        return said.trim().to_string();
    }
    if !errors.trim().is_empty() {
        return errors.trim().to_string();
    }
    match code {
        Some(code) => format!("{PROGRAM} exited {code} and said nothing"),
        None => format!("{PROGRAM} was ended by a signal and said nothing"),
    }
}

/// A span in whole seconds, as a person says it.
fn span(bound: Duration) -> String {
    match bound.as_secs() {
        1 => "1 second".into(),
        seconds => format!("{seconds} seconds"),
    }
}

/// The entries `follows` give: one for each repository of each follow, in
/// order.
fn entries(follows: &[Follow]) -> Vec<(String, String, Vec<String>)> {
    follows
        .iter()
        .flat_map(|follow| {
            follow.repositories.iter().map(|repository| {
                (
                    follow.id.clone(),
                    repository.name.clone(),
                    repository.packages.clone(),
                )
            })
        })
        .collect()
}

/// The entries as a set.
fn as_set(entries: &[(String, String, Vec<String>)]) -> BTreeSet<Entry> {
    entries
        .iter()
        .map(|(follow, repository, packages)| {
            (
                follow.clone(),
                repository.clone(),
                packages.iter().cloned().collect(),
            )
        })
        .collect()
}

/// The entries a source's `config.follows` names, as a set, an entry
/// that names no follow, repository or packages as written read as
/// differing from every entry flume writes.
fn standing(source: &dyn toml_edit::TableLike) -> BTreeSet<Entry> {
    let Some(follows) = source
        .get(SOURCE.config)
        .and_then(Item::as_table_like)
        .and_then(|config| config.get(SOURCE.follows))
    else {
        return BTreeSet::new();
    };
    let tables: Vec<&dyn toml_edit::TableLike> = match follows {
        Item::ArrayOfTables(tables) => tables
            .iter()
            .map(|table| table as &dyn toml_edit::TableLike)
            .collect(),
        Item::Value(toml_edit::Value::Array(array)) => array
            .iter()
            .filter_map(|value| value.as_inline_table())
            .map(|table| table as &dyn toml_edit::TableLike)
            .collect(),
        _ => vec![],
    };
    tables
        .into_iter()
        .map(|entry| {
            let text = |key: &str| {
                entry
                    .get(key)
                    .and_then(Item::as_str)
                    .unwrap_or_default()
                    .to_string()
            };
            let packages = entry
                .get(SOURCE.packages)
                .and_then(Item::as_array)
                .map(|packages| {
                    packages
                        .iter()
                        .filter_map(|package| package.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            (text(SOURCE.follow), text(SOURCE.repository), packages)
        })
        .collect()
}

/// The source's `config.follows` for `entries`, in order.
fn follows_of(entries: &[(String, String, Vec<String>)]) -> ArrayOfTables {
    let mut follows = ArrayOfTables::new();
    for (follow, repository, packages) in entries {
        let mut entry = Table::new();
        entry.insert(SOURCE.follow, toml_edit::value(follow.as_str()));
        entry.insert(SOURCE.repository, toml_edit::value(repository.as_str()));
        let packages: Array = packages.iter().map(String::as_str).collect();
        entry.insert(SOURCE.packages, toml_edit::value(packages));
        follows.push(entry);
    }
    follows
}

/// What the keep does with the drive's settings as recorded.
enum Change {
    /// The settings name the entries already, or none stood and none is
    /// named.
    Alike,
    /// The settings recorded anew, as this text.
    Record(String),
    /// A source made new: the settings recorded anew once the host's name
    /// is read.
    New(DocumentMut),
}

/// The change `entries` make to `recorded`, the drive's settings as
/// recorded, none where none are.
fn change(
    drive: &str,
    recorded: Option<&str>,
    entries: &[(String, String, Vec<String>)],
) -> Result<Change, String> {
    let mut document: DocumentMut = recorded.unwrap_or_default().parse().map_err(|error| {
        format!(
            "the settings of {drive} do not read as TOML, and are not written over: {}",
            one_line(&format!("{error}"))
        )
    })?;
    let wanted = as_set(entries);
    let adapters = document.get(ADAPTERS);
    if adapters.is_some_and(|adapters| !adapters.is_table_like()) {
        return Err(format!(
            "the settings of {drive} hold {ADAPTERS} that is not a table, and are not written over"
        ));
    }
    let source = adapters
        .and_then(Item::as_table_like)
        .and_then(|adapters| adapters.get(SOURCE.adapter));
    let Some(source) = source else {
        if wanted.is_empty() {
            return Ok(Change::Alike);
        }
        return Ok(Change::New(document));
    };
    let Some(source) = source.as_table_like() else {
        return Err(format!(
            "the settings of {drive} hold {ADAPTERS}.{} that is not a table, and are not written over",
            SOURCE.adapter
        ));
    };
    if standing(source) == wanted {
        return Ok(Change::Alike);
    }
    let adapters = document
        .get_mut(ADAPTERS)
        .and_then(Item::as_table_like_mut)
        .expect("the adapters, read above");
    if wanted.is_empty() {
        adapters.remove(SOURCE.adapter);
        return Ok(Change::Record(document.to_string()));
    }
    let source = adapters
        .get_mut(SOURCE.adapter)
        .and_then(Item::as_table_like_mut)
        .expect("the source, read above");
    match source
        .get_mut(SOURCE.config)
        .and_then(Item::as_table_like_mut)
    {
        Some(config) => {
            config.insert(SOURCE.follows, Item::ArrayOfTables(follows_of(entries)));
        }
        None => {
            source.insert(SOURCE.config, Item::Table(config_of(entries)));
        }
    }
    Ok(Change::Record(document.to_string()))
}

/// The source's `config`, holding its `follows` alone, written with no
/// header of its own.
fn config_of(entries: &[(String, String, Vec<String>)]) -> Table {
    let mut config = Table::new();
    config.set_implicit(true);
    config.insert(SOURCE.follows, Item::ArrayOfTables(follows_of(entries)));
    config
}

/// `document` with a source made new for `entries`, running on `host`
/// each hour, after every table it holds.
fn with_new_source(
    mut document: DocumentMut,
    host: &str,
    entries: &[(String, String, Vec<String>)],
) -> String {
    let mut source = Table::new();
    source.insert(SOURCE.host, toml_edit::value(host));
    source.insert(SOURCE.schedule, toml_edit::value(SOURCE.each_hour));
    source.insert(SOURCE.config, Item::Table(config_of(entries)));
    if document.get(ADAPTERS).is_none() {
        let mut adapters = Table::new();
        adapters.set_implicit(true);
        document.insert(ADAPTERS, Item::Table(adapters));
    }
    document
        .get_mut(ADAPTERS)
        .and_then(Item::as_table_like_mut)
        .expect("the adapters, a table")
        .insert(SOURCE.adapter, Item::Table(source));
    document.to_string()
}

/// `text` on one line.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Inbox for MillpondInbox {
    fn keep_follows(&self, drive: &str, follows: &[Follow]) -> Result<Kept, String> {
        let recorded = self.recorded(drive)?;
        let entries = entries(follows);
        match change(drive, recorded.as_deref(), &entries)? {
            Change::Alike => Ok(Kept::Alike),
            Change::Record(text) => self.record(drive, &text),
            Change::New(document) => {
                let host = self.host(drive)?;
                self.record(drive, &with_new_source(document, &host, &entries))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::FollowedRepository;

    /// A scratch folder of this test's own under the system's temporary
    /// folder, emptied.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("flume-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the scratch folder");
        dir
    }

    /// inbox-profile's "A run that hangs": a stand-in millpond that sleeps
    /// at `--set`, under a bound of 1 second, is ended, and the keep is
    /// refused naming `millpond settings` and the bound
    /// (a-leaked-child-fails-its-test).
    #[test]
    fn a_run_of_millpond_stops_at_its_bound() {
        let dir = scratch("millpond-bound");
        let bin = dir.join("bin");
        let temp = dir.join("temp");
        std::fs::create_dir_all(&bin).expect("bin");
        std::fs::create_dir_all(&temp).expect("temp");
        let pid = dir.join("pid");
        let script = format!(
            "#!/bin/sh\n\
             case \"$*\" in\n\
             *--set*) echo $$ > '{}'; exec sleep 30 ;;\n\
             status*) echo '{{\"host\": \"deneb\"}}' ;;\n\
             *) echo '{{\"drive\": \"atlas\", \"recorded\": null}}' ;;\n\
             esac\n",
            pid.display()
        );
        let program = bin.join(PROGRAM);
        std::fs::write(&program, script).expect("the stand-in");
        let mut permissions = std::fs::metadata(&program)
            .expect("the stand-in")
            .permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
        std::fs::set_permissions(&program, permissions).expect("the stand-in runs");

        let inbox = MillpondInbox::new()
            .on_path(format!("{}:/usr/bin:/bin", bin.display()))
            .with_temp(&temp)
            .with_bound(Duration::from_secs(1));
        let follow = Follow {
            id: "4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60".into(),
            channel: "stable".into(),
            repositories: vec![FollowedRepository {
                name: "madswan/web".into(),
                packages: vec!["pkg:github/madswan/web".into()],
            }],
        };
        let refused = inbox
            .keep_follows("atlas", &[follow])
            .expect_err("a run past its bound is refused");
        assert!(
            refused.contains("millpond settings") && refused.contains("1 second"),
            "{refused}"
        );

        let pid: libc::pid_t = std::fs::read_to_string(&pid)
            .expect("the stand-in wrote its id")
            .trim()
            .parse()
            .expect("an id");
        // SAFETY: a signal of 0 asks only whether the process stands.
        let stands = unsafe { libc::kill(pid, 0) } == 0;
        assert!(!stands, "the stand-in's process outlived the keep");
        assert_eq!(
            std::fs::read_dir(&temp).expect("temp").count(),
            0,
            "a file of the profile's stayed in the temporary folder"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
