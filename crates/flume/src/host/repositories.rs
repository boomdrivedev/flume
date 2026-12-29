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
//! nothing is held. A computer with no runner is such a one, and no client
//! ever says there which repositories it has. So while nothing was given,
//! [`finder`] finds them: of the repositories registered to each drive in
//! the accounts' `host.toml` files, those whose clone stands under `[host]
//! clones`, where flume finds an offer's repository, each by the name the
//! drive knows it by and with no path. They are held in memory alone, and a
//! client's first ask stands in their place.
//!
//! What is given and what is found go through one `tokio::sync::watch`
//! channel that each socket to the cloud follows, as the capacity does
//! ([`super::socket`]).

use super::{attach, clones, socket};
use crate::resident::{subject, Say};
use flume_host_socket::{check, Refused};
use flume_seams::host_store::{v1, Event};
use flume_seams::{rfc3339_of, HostRecords};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{watch, Notify};
use tokio::time::{sleep_until, Instant};
use weir_resident::tasks::Tasks;

/// The full name of the message each drive and its names are checked as.
const MESSAGE: &str = "v2.Repositories";

/// Each drive's repositories by the drive's id, each name once and sorted; a
/// drive that has none is left out.
pub type Held = BTreeMap<String, Vec<String>>;

/// How long [`finder`] waits after the start of one read before the next,
/// where no write of a `host.toml` stirs it: a clone made or removed is
/// told of by nothing
/// (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
pub const EVERY: Duration = Duration::from_secs(60);

/// What [`finder`] reads at each read: the root of the host's clones, as the
/// host's configuration names it then, or none, and the accounts' folder;
/// or why the configuration does not read.
pub type ReadRoots = Arc<dyn Fn() -> Result<(Option<PathBuf>, PathBuf), String> + Send + Sync>;

/// What each socket tells the cloud of: the repositories a client gave,
/// none where no ask ever gave any, and those found on the computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tells {
    given: Option<Held>,
    /// Each drive whose registered repositories are known, one that has no
    /// clone of them among them, with none.
    found: Held,
}

impl Tells {
    /// The repositories to tell the drive `drive` of: once a client gave
    /// any, those it gave the drive, or none; before, those found for it.
    /// `None` where nothing is known, so nothing is told: an empty list
    /// would end the computer's registration of each repository it has.
    pub fn of(&self, drive: &str) -> Option<Vec<String>> {
        match &self.given {
            Some(given) => Some(given.get(drive).cloned().unwrap_or_default()),
            None => self.found.get(drive).cloned(),
        }
    }
}

/// The repositories of the computer's drives, which each socket follows:
/// those a client gave, and those found while none gave any.
pub struct Repositories {
    records: Arc<dyn HostRecords>,
    sender: watch::Sender<Tells>,
    /// Told of each write of a `host.toml` that flume host makes.
    stirs: Arc<Notify>,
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
            sender: watch::Sender::new(Tells {
                given: held,
                found: Held::new(),
            }),
            stirs: Arc::default(),
            giving: Mutex::new(()),
        };
        (holder, words)
    }

    /// The channel each socket follows.
    pub fn follow(&self) -> watch::Receiver<Tells> {
        self.sender.subscribe()
    }

    /// What a client gave, as it is held now.
    pub fn held(&self) -> Option<Held> {
        self.sender.borrow().given.clone()
    }

    /// What a socket tells once flume host wrote a `host.toml`, so that
    /// [`finder`] reads it at once.
    pub fn stirs(&self) -> Arc<Notify> {
        self.stirs.clone()
    }

    /// Holds `found` in place of what was found before; the channel moves
    /// only where they differ.
    pub fn find(&self, found: Held) {
        self.sender.send_if_modified(|tells| {
            let moves = tells.found != found;
            tells.found = found;
            moves
        });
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
        self.sender.send_if_modified(|tells| {
            let moves = tells.given != next;
            tells.given = next;
            moves
        });
        Ok(())
    }
}

/// Starts the finder on `tasks`, so it ends with them: while no client gave
/// `holder` any repositories, it holds there what [`found`] finds, by the
/// root of the clones and the accounts' folder that `read` gives, at its
/// start, at each write of a `host.toml` by flume host and [`EVERY`] after
/// each read. Each line goes through [`subject`] to `lines`, once while its
/// words stand. What cannot be read leaves what was found before.
pub fn finder(holder: Arc<Repositories>, read: ReadRoots, tasks: &Tasks, lines: Say) {
    let say = subject(lines);
    let on = tasks.clone();
    tasks.spawn(move |stop| async move {
        let mut said: BTreeSet<String> = BTreeSet::new();
        loop {
            let next = Instant::now() + EVERY;
            if holder.held().is_none() {
                let reading = read.clone();
                let read = crate::resident::core(&on, move || {
                    let (root, accounts) = reading()?;
                    found(root.as_deref(), &accounts)
                })
                .await
                .and_then(|read| read);
                let words = match read {
                    Ok((found, words)) => {
                        holder.find(found);
                        words
                    }
                    Err(why) => vec![format!(
                        "the repositories this computer has are not read, so its drives are told of no change: {why}"
                    )],
                };
                for words in words.iter().filter(|words| !said.contains(*words)) {
                    say(words);
                }
                said = words.into_iter().collect();
            }
            tokio::select! {
                biased;
                () = stop.cancelled() => return,
                () = holder.stirs.notified() => {}
                () = sleep_until(next) => {}
            }
        }
    });
}

/// The repositories the computer can work in: for each drive that a
/// `host.toml` under `accounts` names and holds registered repositories
/// for, those with a clone under `root`, each by the name the file gives,
/// once and sorted; with the words of each file that does not read and of
/// each drive whose list is no `v2.Repositories`. Such a drive is left out,
/// as is every drive where no root is named or its folder is not there, so
/// nothing is told of it
/// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository,
/// flume-host-keeps-each-drives-registered-repositories-in-host-toml).
fn found(root: Option<&Path>, accounts: &Path) -> Result<(Held, Vec<String>), String> {
    let (mut found, mut words) = (Held::new(), vec![]);
    let Some(root) = root.filter(|root| root.is_dir()) else {
        return Ok((found, words));
    };
    let files = attach::account_files(accounts).map_err(|error| {
        format!(
            "the accounts folder {} cannot be read: {error}",
            accounts.display()
        )
    })?;
    for file in files {
        let attachment = match weir_attach::read_attachment(&file) {
            Ok(Some(attachment)) => attachment,
            Ok(None) => continue,
            Err(error) => {
                words.push(format!(
                    "the drives of {} are told of no repository of this computer: {error}",
                    file.display()
                ));
                continue;
            }
        };
        for drive in attachment.drives {
            if drive.id == flume_seams::HOST_STORE || found.contains_key(&drive.id) {
                continue;
            }
            let Some(names) = socket::registered_names(&attachment.tools, &drive.id) else {
                continue;
            };
            let names: BTreeSet<String> = names
                .into_iter()
                .filter(|name| clones::clone_of(root, name).is_some())
                .collect();
            let one = Held::from([(drive.id, names.into_iter().collect())]);
            let refused = refusals(&one);
            if refused.is_empty() {
                found.extend(one);
            } else {
                words.push(format!(
                    "a drive is told of no repository of this computer: {}",
                    refused.join("; ")
                ));
            }
        }
    }
    Ok((found, words))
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

    /// drive-repositories' "A computer with no runner", "A registered
    /// repository with no clone" and "A drive whose repositories the cloud
    /// has not sent": what is found is each drive's registered repositories
    /// that have a clone, by the drive's names; and a client's ask stands
    /// in its place.
    #[test]
    fn the_repositories_found_are_the_registered_ones_with_a_clone() {
        let scratch = std::env::temp_dir().join(format!("flume-found-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let (root, accounts) = (scratch.join("clones"), scratch.join("accounts"));
        for name in ["atlas", "unregistered"] {
            let bare = root.join(format!("example/{name}/{name}.git"));
            std::fs::create_dir_all(bare.join("objects")).expect("objects");
            std::fs::create_dir_all(bare.join("refs")).expect("refs");
            std::fs::write(bare.join("HEAD"), "ref: refs/heads/main\n").expect("HEAD");
        }
        let drive = |id: &str| weir_attach::Drive {
            id: id.into(),
            name: None,
            stores: vec![],
        };
        let tools = toml::from_str(
            "[registered_repositories]\ndrv-a = [\"example/tools\", \"example/atlas\"]\ndrv-b = [\"example/tools\"]\n",
        )
        .expect("the tools' keys");
        let file = accounts.join("acct-1").join("host.toml");
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("the account's folder");
        weir_attach::write_attachment(
            &file,
            &weir_attach::Attachment {
                host_id: "hst-0123456789abcdef0123456789abcdef".into(),
                account_id: "acct-1".into(),
                cloud_origin: weir_attach::Origin::read("https://cloud.example")
                    .expect("an origin"),
                drives: vec![drive("drv-a"), drive("drv-b"), drive("drv-c")],
                tools,
            },
        )
        .expect("host.toml written");

        let (held, words) = found(Some(&root), &accounts).expect("found");
        assert_eq!(words, Vec::<String>::new());
        assert_eq!(
            Some(held.clone()),
            holding(&[("drv-a", &["example/atlas"]), ("drv-b", &[])])
        );
        let nothing = Ok((Held::new(), vec![]));
        assert_eq!(found(None, &accounts), nothing, "no root named");
        assert_eq!(found(Some(&scratch.join("gone")), &accounts), nothing);

        let (holder, _) = Repositories::over(Arc::new(FakeDriveStore::default()));
        let mut following = holder.follow();
        holder.find(held.clone());
        let tells = following.borrow_and_update().clone();
        assert_eq!(tells.of("drv-a"), Some(vec!["example/atlas".to_string()]));
        assert_eq!(tells.of("drv-b"), Some(vec![]), "no clone of its own");
        assert_eq!(tells.of("drv-c"), None, "not known");
        assert_eq!(holder.held(), None, "found, and given by none");
        holder.find(held);
        assert!(!following.has_changed().expect("the channel"), "alike");

        holder
            .give(ask(&[("drv-b", &["example/tools"])]))
            .expect("taken");
        let tells = following.borrow_and_update().clone();
        assert_eq!(tells.of("drv-a"), Some(vec![]));
        assert_eq!(tells.of("drv-b"), Some(vec!["example/tools".to_string()]));

        // A file that does not read is said, and tells no drive anything.
        std::fs::write(&file, "format = 3\n").expect("a file that does not read");
        let (held, words) = found(Some(&root), &accounts).expect("found");
        assert_eq!(held, Held::new());
        assert!(
            words.len() == 1 && words[0].contains("host.toml"),
            "{words:?}"
        );
        let _ = std::fs::remove_dir_all(&scratch);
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
