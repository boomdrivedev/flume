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
//! What is held is built from the `RepositoriesChanged` events of the
//! computer's own store, the one record of it: each gives one drive's names
//! whole, and an empty list says that the drive has none
//! (a-hosts-own-bookkeeping-stays-apart-from-every-drive). An ask writes one
//! event for each drive whose names it changes, all or none, and the holder
//! reads them when it is made, so a restart loses none of it
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
//! "Nothing given" differs from "given and empty": with no such event,
//! nothing is held, and no socket sends any drive's repositories.
//!
//! What is held goes through a `tokio::sync::watch` channel that each
//! socket to the cloud follows, as the capacity does
//! ([`super::socket`]).

use flume_host_socket::{check, Refused};
use flume_seams::host_store::{v1, Event};
use flume_seams::{rfc3339_of, HostRecords};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::watch;

/// The full name of the message each drive and its names are checked as.
const MESSAGE: &str = "v2.Repositories";

/// Each drive's repositories by the drive's id, each name once and sorted; a
/// drive that has none is left out.
pub type Held = BTreeMap<String, Vec<String>>;

/// The repositories a client gave, which each socket follows: none where no
/// ask ever gave any, or each drive's.
pub struct Repositories {
    records: Arc<dyn HostRecords>,
    sender: watch::Sender<Option<Held>>,
    /// Held while an ask is taken, so asks at once are taken one at a time.
    giving: Mutex<()>,
}

impl Repositories {
    /// The holder over the computer's own store `records`, holding what its
    /// events give: none where no client gave any, and none with the words
    /// that say why where the store cannot be read.
    pub fn over(records: Arc<dyn HostRecords>) -> (Repositories, Option<String>) {
        let (held, words) = match read(&*records) {
            Ok(held) => (held, None),
            Err(why) => (
                None,
                Some(format!(
                    "the repositories of this computer's drives cannot be read, so flume host holds none until a client gives them again: {why}"
                )),
            ),
        };
        let holder = Repositories {
            records,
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
    /// each drive's names each once and sorted. It writes one event for each
    /// drive whose names differ from what the store gives, and then gives
    /// them to the channel; where they are alike, it writes nothing. An ask
    /// whose drive or name does not read, or whose write fails, changes
    /// nothing, and gives the words naming each drive and name that does not
    /// read, or why nothing was written.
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
        let kept = |why: String| {
            format!("flume host could not keep the repositories, and keeps those it held: {why}")
        };
        let stood = read(&*self.records).map_err(kept)?;
        self.records
            .record(&changes(stood.as_ref(), &given))
            .map_err(kept)?;
        let next = Some(some_named(given));
        if *self.sender.borrow() != next {
            self.sender.send_replace(next);
        }
        Ok(())
    }
}

/// The events that make `given` stand where `stood` does: one for each drive
/// whose names differ, and for each drive given where none was ever given.
fn changes(stood: Option<&Held>, given: &Held) -> Vec<Event> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = rfc3339_of(since.map_or(0, |since| since.as_secs()));
    let cause = uuid::Uuid::new_v4().simple().to_string();
    let names = |held: &Held, drive: &String| held.get(drive).cloned().unwrap_or_default();
    let drives: BTreeSet<&String> = given
        .keys()
        .chain(stood.into_iter().flat_map(BTreeMap::keys))
        .collect();
    drives
        .into_iter()
        .filter(|drive| stood.is_none_or(|stood| names(stood, drive) != names(given, drive)))
        .map(|drive| {
            let repositories = names(given, drive).into_iter();
            Event::from(v1::RepositoriesChanged {
                at: now.clone().into(),
                cause: cause.clone().into(),
                drive_id: drive.clone().into(),
                repositories: repositories.map(Into::into).collect(),
            })
        })
        .collect()
}

/// `held` without each drive that has no repository.
fn some_named(mut held: Held) -> Held {
    held.retain(|_, names| !names.is_empty());
    held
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
            Err(
                refused @ (Refused::Lacking { .. }
                | Refused::Unbuilt { .. }
                | Refused::Unread { .. }),
            ) => {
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

/// What the events of `records` give: none where no client gave any, or why
/// the store cannot be read.
fn read(records: &dyn HostRecords) -> Result<Option<Held>, String> {
    let mut held: Option<Held> = None;
    for (_, event) in records.own_records(0)? {
        if let Event::RepositoriesChanged(of) = event {
            let names = of.repositories.into_iter().map(|name| name.0).collect();
            held.get_or_insert_default().insert(of.drive_id.0, names);
        }
    }
    Ok(held.map(folded).map(some_named))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_fakes::FakeDriveStore;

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
        let (holder, words) = Repositories::over(Arc::new(FakeDriveStore::default()));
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
        let (holder, _) = Repositories::over(Arc::new(FakeDriveStore::default()));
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
        let store = Arc::new(FakeDriveStore::default());
        let given = ask(&[
            ("drv-a", &["boomdrivedev/flume", "boomdrivedev/boom"]),
            ("drv-b", &[]),
        ]);
        let (first, _) = Repositories::over(store.clone());
        first.give(given.clone()).expect("taken");
        let (holder, words) = Repositories::over(store.clone());
        assert_eq!(words, None);
        assert_eq!(
            holder.held(),
            holding(&[("drv-a", &["boomdrivedev/boom", "boomdrivedev/flume"])]),
            "a holder made again holds the same"
        );
        assert_eq!(holder.held(), first.held());

        // The same ask again writes nothing and sends nothing.
        let written = store.records().len();
        let mut following = holder.follow();
        following.borrow_and_update();
        holder.give(given.clone()).expect("taken");
        assert_eq!(store.records().len(), written, "nothing is written again");
        assert!(
            !following.has_changed().expect("the channel"),
            "nothing sent"
        );

        // A drive that an ask leaves out has none after a restart too.
        holder
            .give(ask(&[("drv-b", &["boomdrivedev/weir"])]))
            .expect("taken");
        assert_eq!(store.records().len(), written + 2, "one for each drive");
        let left = holding(&[("drv-b", &["boomdrivedev/weir"])]);
        assert_eq!(Repositories::over(store.clone()).0.held(), left);
        holder.give(ask(&[])).expect("taken");
        let (empty, _) = Repositories::over(store);
        assert_eq!(empty.held(), holding(&[]), "given and empty");
    }

    #[test]
    fn a_store_that_cannot_be_read_or_written_changes_nothing() {
        let store = Arc::new(FakeDriveStore::default());
        let given = ask(&[("drv-a", &["boomdrivedev/flume"])]);
        Repositories::over(store.clone())
            .0
            .give(given.clone())
            .expect("taken");

        // It gives the words that say why and holds none, and the next ask
        // that the store takes stands whole.
        store.unreadable(Some("the disk is gone"));
        let (holder, words) = Repositories::over(store.clone());
        let words = words.expect("words that say why");
        assert!(words.contains("the disk is gone"), "{words}");
        assert_eq!(holder.held(), None);
        assert!(holder.give(given.clone()).is_err());
        assert_eq!(holder.held(), None);
        store.unreadable(None);
        holder.give(given.clone()).expect("taken");
        assert_eq!(holder.held(), Some(given.clone()));

        store.refuse_next_record("the disk is full");
        let words = holder
            .give(ask(&[("drv-a", &["boomdrivedev/boom"])]))
            .expect_err("a write that failed");
        assert!(words.contains("the disk is full"), "{words}");
        assert_eq!(holder.held(), Some(given.clone()));
        assert_eq!(Repositories::over(store).0.held(), Some(given));
    }
}
