//! The repositories that a client of flume host gives it for each drive
//! that the client links, by the drive's id
//! (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive).
//! A client gives every drive's at once, by the `repositories` ask of flume
//! host's socket, in place of every drive's it gave before, so a drive that
//! an ask leaves out has none. Each drive's names are held each once and
//! sorted, and each drive and its names are checked as a `v2.Repositories`
//! of the socket's schema, so flume host holds nothing that a frame could
//! not carry (each-stores-schema-is-closed-json-schema-one-folder-per-version).
//!
//! What is held is kept in `repositories.json` in flume's state folder, one
//! JSON object of each drive's names, written whole through a temporary
//! file and a rename, only where an ask changes it, and read when the
//! holder is made, so a restart loses none of it
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
//! "Nothing given" differs from "given and empty": with no file, nothing is
//! held, and no socket sends any drive's repositories.
//!
//! What is held goes through a `tokio::sync::watch` channel that each
//! socket to the cloud follows, as the capacity does
//! ([`super::socket`]).

use flume_host_socket::{check, Refused};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use tokio::sync::watch;

/// The file in flume's state folder that keeps what is held.
pub const FILE: &str = "repositories.json";

/// The full name of the message each drive and its names are checked as.
const MESSAGE: &str = "v2.Repositories";

/// Each drive's repositories by the drive's id, each name once and sorted.
pub type Held = BTreeMap<String, Vec<String>>;

/// The repositories a client gave, which each socket follows: none where no
/// ask ever gave any, or each drive's.
pub struct Repositories {
    file: PathBuf,
    sender: watch::Sender<Option<Held>>,
    /// Held while an ask is taken, so asks at once are taken one at a time.
    giving: Mutex<()>,
}

impl Repositories {
    /// The holder over flume's state folder `state`, holding what its
    /// `repositories.json` keeps: none where there is no file, and none
    /// with the words naming the file where it does not read.
    pub fn over(state: &Path) -> (Repositories, Option<String>) {
        let file = state.join(FILE);
        let (held, words) = match read(&file) {
            Ok(held) => (held, None),
            Err(words) => (None, Some(words)),
        };
        let holder = Repositories {
            file,
            sender: watch::Sender::new(held),
            giving: Mutex::new(()),
        };
        (holder, words)
    }

    /// The channel each socket follows.
    pub fn follow(&self) -> watch::Receiver<Option<Held>> {
        self.sender.subscribe()
    }

    /// What is held now.
    pub fn held(&self) -> Option<Held> {
        self.sender.borrow().clone()
    }

    /// Takes an ask's drives whole, in place of every drive's held before:
    /// each drive's names each once and sorted. Where they differ from what
    /// is held, it writes them to the file and then into the channel; where
    /// they are alike, it writes nothing. An ask whose drive or name does
    /// not read, or whose write fails, changes nothing, and gives the words
    /// naming each drive and name that does not read, or the write's.
    pub fn give(&self, drives: BTreeMap<String, Vec<String>>) -> Result<(), String> {
        let _giving = self.giving.lock().unwrap_or_else(PoisonError::into_inner);
        let given = folded(drives);
        let refusals = refusals(&given);
        if !refusals.is_empty() {
            return Err(format!(
                "flume host takes no repositories of this ask, and keeps those it held: {}",
                refusals.join("; ")
            ));
        }
        if self.sender.borrow().as_ref() == Some(&given) {
            return Ok(());
        }
        write(&self.file, &given)?;
        self.sender.send_replace(Some(given));
        Ok(())
    }
}

/// Each drive's names each once and sorted.
fn folded(drives: BTreeMap<String, Vec<String>>) -> Held {
    drives
        .into_iter()
        .map(|(drive, names)| {
            let names: BTreeSet<String> = names.into_iter().collect();
            (drive, names.into_iter().collect())
        })
        .collect()
}

/// The words naming each drive and each name of `held` that does not read
/// as a `v2.Repositories`, none where all read.
fn refusals(held: &Held) -> Vec<String> {
    let mut words = vec![];
    for (drive, names) in held {
        let args = json!({ "drive": drive, "repositories": names });
        match check(MESSAGE, &args) {
            Ok(()) => {}
            Err(Refused::Unknown { name }) => {
                words.push(format!("the socket's schema holds no message {name}"));
            }
            Err(refused @ (Refused::Unbuilt { .. } | Refused::Unread { .. })) => {
                words.push(format!("a fault of the socket's schema: {refused}"));
            }
            Err(Refused::Failed { failures, .. }) => {
                for failure in failures {
                    let at = failure.at.as_str();
                    let name = at
                        .strip_prefix("/repositories/")
                        .and_then(|index| index.parse::<usize>().ok())
                        .and_then(|index| names.get(index));
                    words.push(match (at, name) {
                        ("/drive", _) => format!(
                            "the drive {drive:?} is no drive's id, which is 1 to 128 characters"
                        ),
                        (_, Some(name)) => format!(
                            "the drive {drive:?} gives {name:?}, which is no <owner>/<name>"
                        ),
                        ("/repositories", None) => format!(
                            "the drive {drive:?} gives {} repositories, and a drive has at most 512",
                            names.len()
                        ),
                        _ => format!(
                            "the drive {drive:?} does not read: {} fails `{}`",
                            if at.is_empty() { "its root" } else { at },
                            failure.keyword
                        ),
                    });
                }
            }
        }
    }
    words
}

/// What the file at `path` keeps: none where there is no file, or the words
/// naming it where it does not read.
fn read(path: &Path) -> Result<Option<Held>, String> {
    let unread = |why: String| {
        format!(
            "{} does not read, so flume host holds no repositories until a client gives them again: {why}",
            path.display()
        )
    };
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(unread(error.to_string())),
    };
    let kept: BTreeMap<String, Vec<String>> =
        serde_json::from_slice(&bytes).map_err(|error| unread(error.to_string()))?;
    let held = folded(kept);
    let refusals = refusals(&held);
    if refusals.is_empty() {
        Ok(Some(held))
    } else {
        Err(unread(refusals.join("; ")))
    }
}

/// Writes `held` to the file at `path` whole: to a temporary file in its
/// folder, then by a rename over it.
fn write(path: &Path, held: &Held) -> Result<(), String> {
    let failed = |error: std::io::Error| {
        format!(
            "flume host could not keep the repositories in {}, and keeps those it held: {error}",
            path.display()
        )
    };
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    let bytes = serde_json::to_vec_pretty(held)
        .unwrap_or_else(|error| unreachable!("names always write as JSON: {error}"));
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, bytes).map_err(failed)?;
    std::fs::rename(&temporary, path).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fhr-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the test's scratch");
        dir
    }

    /// An ask's drives, each with its names.
    fn ask(drives: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        drives
            .iter()
            .map(|(drive, names)| {
                (
                    drive.to_string(),
                    names.iter().map(|name| name.to_string()).collect(),
                )
            })
            .collect()
    }

    /// What `drives` hold, as a holder holds it.
    fn holding(drives: &[(&str, &[&str])]) -> Option<Held> {
        Some(ask(drives))
    }

    #[test]
    fn the_repositories_given_stand_in_place_of_the_earlier() {
        let (holder, words) = Repositories::over(&scratch("in-place"));
        assert_eq!(words, None);
        assert_eq!(holder.held(), None, "nothing given");

        holder
            .give(ask(&[
                ("drv-a", &["boomdrivedev/flume"]),
                ("drv-b", &["boomdrivedev/boom"]),
            ]))
            .expect("taken");
        holder
            .give(ask(&[("drv-b", &["boomdrivedev/weir"])]))
            .expect("taken");
        assert_eq!(
            holder.held(),
            holding(&[("drv-b", &["boomdrivedev/weir"])]),
            "the later ask stands in place of the earlier"
        );

        // A name given twice is held once, sorted.
        holder
            .give(ask(&[(
                "drv-a",
                &[
                    "boomdrivedev/flume",
                    "boomdrivedev/boom",
                    "boomdrivedev/flume",
                ],
            )]))
            .expect("taken");
        assert_eq!(
            holder.held(),
            holding(&[("drv-a", &["boomdrivedev/boom", "boomdrivedev/flume"])])
        );

        // An ask that gives no drive holds none for every drive.
        holder.give(ask(&[])).expect("taken");
        assert_eq!(holder.held(), holding(&[]), "given and empty");
    }

    #[test]
    fn repositories_that_do_not_read_are_refused_whole() {
        let (holder, _) = Repositories::over(&scratch("refused"));
        holder
            .give(ask(&[("drv-a", &["boomdrivedev/flume"])]))
            .expect("taken");
        let before = holder.held();
        let mut following = holder.follow();
        following.borrow_and_update();

        let words = holder
            .give(ask(&[("drv-a", &["flume", "boomdrivedev/boom"])]))
            .expect_err("a name that does not read");
        assert!(
            words.contains("\"drv-a\"") && words.contains("\"flume\""),
            "{words}"
        );
        assert!(!words.contains("boomdrivedev/boom"), "{words}");

        let words = holder
            .give(ask(&[("", &["boomdrivedev/flume"])]))
            .expect_err("an empty drive");
        assert!(words.contains("the drive \"\""), "{words}");

        let many: Vec<String> = (0..513).map(|n| format!("owner/repository-{n}")).collect();
        let words = holder
            .give(BTreeMap::from([("drv-a".to_string(), many)]))
            .expect_err("513 names");
        assert!(
            words.contains("\"drv-a\"") && words.contains("513"),
            "{words}"
        );

        // Each refused ask is refused whole, and the earlier repositories
        // stand, with nothing sent.
        let words = holder
            .give(ask(&[
                ("drv-b", &["boomdrivedev/boom"]),
                ("drv-c", &["-c/d"]),
            ]))
            .expect_err("one drive that does not read");
        assert!(
            words.contains("\"drv-c\"") && words.contains("\"-c/d\""),
            "{words}"
        );
        assert_eq!(holder.held(), before);
        assert!(
            !following.has_changed().expect("the channel"),
            "nothing sent"
        );
    }

    #[test]
    fn the_repositories_are_kept_across_a_restart() {
        let state = scratch("restart");
        let file = state.join(FILE);
        let given = ask(&[
            ("drv-a", &["boomdrivedev/flume", "boomdrivedev/boom"]),
            ("drv-b", &[]),
        ]);
        {
            let (holder, _) = Repositories::over(&state);
            holder.give(given.clone()).expect("taken");
        }
        let (holder, words) = Repositories::over(&state);
        assert_eq!(words, None);
        assert_eq!(
            holder.held(),
            holding(&[
                ("drv-a", &["boomdrivedev/boom", "boomdrivedev/flume"]),
                ("drv-b", &[]),
            ]),
            "a holder made again holds the same"
        );

        // The same ask again writes nothing and sends nothing.
        let written = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let mut following = holder.follow();
        following.borrow_and_update();
        holder.give(given.clone()).expect("taken");
        assert_eq!(
            std::fs::metadata(&file).and_then(|m| m.modified()).ok(),
            written,
            "the file is not written again"
        );
        assert!(
            !following.has_changed().expect("the channel"),
            "nothing sent"
        );

        // A file that is not JSON gives the words naming it and holds none,
        // and the next ask writes it again whole.
        std::fs::write(&file, "not json").expect("a file that does not read");
        let (holder, words) = Repositories::over(&state);
        let words = words.expect("words naming the file");
        assert!(words.contains(&file.display().to_string()), "{words}");
        assert_eq!(holder.held(), None);
        holder.give(given).expect("taken");
        let kept: Held =
            serde_json::from_slice(&std::fs::read(&file).expect("the file")).expect("JSON");
        assert_eq!(Some(kept), holder.held(), "the file written again whole");
        assert!(!state.join("repositories.json.tmp").exists());
    }
}
