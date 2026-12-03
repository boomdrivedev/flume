//! The drive store's profile through LiveStore's Rust client
//! (each-tool-keeps-its-own-store-for-each-drive): the drive store seam's
//! scenarios against it, a store's folder with no backend, a store opened
//! again, a second leader refused, the store ended by its token, a store
//! opened again right after its shut while forked children hold its
//! locks, and its tables held to the fold of the same events.
//!
//! Each test runs through weir-resident's kit, on a runtime of one thread
//! with its clock paused: the store opened by `profiles::drive_store` in
//! the kit's state folder on the kit's tasks, and each call of the seam on
//! the kit's blocking pool through `Tasks::core`, as flume host's core
//! calls run (weir-residents-kit-makes-a-unit-test-the-easy-test,
//! the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock).

use flume::profiles::drive::livestore::LiveStoreDrive;
use flume::profiles::drive_store;
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::drive::{self, DriveStoreHarness};
use flume_seams::*;
use serde_json::Value;
use std::io::{PipeWriter, Read as _, Write as _};
use std::os::fd::AsRawFd as _;
use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::task::JoinHandle;
use weir_resident::kit::{self, Setup};
use weir_resident::store::{CLIENT_ID, EVENT_LOG_LOCK, LEADER_LOCK, STORES};
use weir_resident::sync::Backend;
use weir_resident::tasks::Tasks;

/// The conformance suite's harness, on a thread of the kit's blocking
/// pool: each opens flume's store in a folder of its own in the kit's
/// state folder, on the kit's tasks, through the kit's runtime.
struct Harness {
    state: PathBuf,
    runtime: Handle,
    tasks: Tasks,
    drive: Mutex<Option<Arc<LiveStoreDrive>>>,
}

impl DriveStoreHarness for Harness {
    fn seam(&self) -> Arc<dyn DriveStore> {
        self.drive
            .lock()
            .expect("the store")
            .clone()
            .expect("the store is open")
    }

    /// A store of LiveStore's refuses no commit its schema takes, and the
    /// profile has no mode that refuses one for a test.
    fn refuse_commits(&self, _refuse: bool) -> bool {
        false
    }

    fn open_again(&self) {
        let mut held = self.drive.lock().expect("the store");
        let drive = held.take().expect("the store is open");
        self.runtime
            .block_on(drive.open_store().shut())
            .expect("the store shuts with its locks let go");
        drop(drive);
        let again = self
            .runtime
            .block_on(drive_store(&self.state, &self.tasks))
            .expect("the store opens again");
        *held = Some(Arc::new(again));
    }
}

#[test]
fn the_drive_store_profile_passes_the_drive_store_scenarios() {
    kit::run(Setup::default(), |kit| async move {
        let runtime = Handle::current();
        let tasks = kit.tasks().clone();
        let state = kit.state().to_path_buf();
        let made = AtomicUsize::new(0);
        kit.tasks()
            .core(move || {
                pass_all("drive store", &drive::scenarios(), || {
                    let state =
                        state.join(format!("harness-{}", made.fetch_add(1, Ordering::Relaxed)));
                    let drive = runtime
                        .block_on(drive_store(&state, &tasks))
                        .expect("the store opens");
                    Harness {
                        state,
                        runtime: runtime.clone(),
                        tasks: tasks.clone(),
                        drive: Mutex::new(Some(Arc::new(drive))),
                    }
                })
            })
            .await;
    });
}

/// A place launched, as `PlaceFacts` gives it.
fn a_place(id: &str) -> PlaceFacts {
    PlaceFacts::launched(
        id,
        None,
        LaunchFacts {
            name: "store-drives".into(),
            kind: "fix".into(),
            version: 2,
            identity: None,
            repository: Some("madswan/atlas".into()),
            branch: "fix/store-drives".into(),
            base: "main".into(),
            lands: true,
            stream: "default".into(),
            mark: None,
            stages: vec!["code".into()],
            launched_at: None,
        },
    )
}

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

#[test]
fn a_drives_store_is_a_folder_with_no_backend() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(kit.state(), kit.tasks())
                .await
                .expect("the store opens"),
        );
        let committing = drive.clone();
        kit.tasks()
            .core(move || {
                committing
                    .commit(&[a_place(PLACE).launched_event()])
                    .expect("the commit")
            })
            .await;
        let folder = kit.state().join(STORES).join("flume_local");
        assert_eq!(drive.open_store().folder(), folder);
        assert_eq!(drive.open_store().backend(), &Backend::None);
        let mut files: Vec<String> = std::fs::read_dir(&folder)
            .expect("the store's folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        files.sort();
        assert!(files.contains(&"eventlog.db".to_string()), "{files:?}");
        assert!(
            files
                .iter()
                .any(|file| file.starts_with("state") && file.ends_with(".db")),
            "{files:?}"
        );
        assert!(files.contains(&LEADER_LOCK.to_string()), "{files:?}");
        assert!(files.contains(&CLIENT_ID.to_string()), "{files:?}");
        // No backend: nothing of the store is anywhere but its folder, and
        // the event it took is in its event log.
        drive
            .open_store()
            .shut()
            .await
            .expect("the store shuts with its locks let go");
        let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
        assert!(
            memchr::memmem::find(&log, b"v1.PlaceLaunched").is_some(),
            "the event log holds no PlaceLaunched"
        );
    });
}

#[test]
fn a_store_opened_again_keeps_its_places_and_its_client_id() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(kit.state(), kit.tasks())
                .await
                .expect("the store opens"),
        );
        let mut place = a_place(PLACE);
        place.phase = "live".into();
        let events = [place.launched_event(), place.phase_event()];
        let asked = drive.clone();
        let before = kit
            .tasks()
            .core(move || {
                asked.commit(&events).expect("the commit");
                asked.places().expect("the places")
            })
            .await;
        assert_eq!(before, vec![place]);
        let client = drive.open_store().client_id().to_string();
        drive
            .open_store()
            .shut()
            .await
            .expect("the store shuts with its locks let go");
        let again = Arc::new(
            drive_store(kit.state(), kit.tasks())
                .await
                .expect("the store opens again"),
        );
        let asked = again.clone();
        let after = kit
            .tasks()
            .core(move || asked.places().expect("the places again"))
            .await;
        assert_eq!(after, before);
        assert_eq!(again.open_store().client_id(), client);
    });
}

#[test]
fn a_second_leader_is_refused() {
    kit::run(Setup::default(), |kit| async move {
        let first = Arc::new(
            drive_store(kit.state(), kit.tasks())
                .await
                .expect("the store opens"),
        );
        let refused = drive_store(kit.state(), kit.tasks())
            .await
            .err()
            .expect("a second leader is refused");
        let folder = kit.state().join(STORES).join("flume_local");
        assert!(refused.contains(&folder.display().to_string()), "{refused}");
        let asked = first.clone();
        let places = kit
            .tasks()
            .core(move || {
                asked
                    .commit(&[a_place(PLACE).launched_event()])
                    .expect("the first still commits");
                asked.places().expect("the places")
            })
            .await;
        assert_eq!(places.len(), 1);
    });
}

#[test]
fn the_store_ends_with_its_token_and_lets_its_lock_go() {
    kit::run(Setup::default(), |kit| async move {
        // The store opened under a scope of the kit's tasks, so that its
        // token ends this store alone.
        let opened = kit.tasks().scope();
        let drive = Arc::new(
            drive_store(kit.state(), &opened)
                .await
                .expect("the store opens"),
        );
        let asked = drive.clone();
        kit.tasks()
            .core(move || {
                asked
                    .commit(&[a_place(PLACE).launched_event()])
                    .expect("the commit")
            })
            .await;
        // The resident's stop: the token cancelled, and the tracker waited
        // on, while a handle to the store is still held.
        opened.token().cancel();
        let tracker = kit.tasks().tracker();
        tracker.close();
        tracker.wait().await;
        tracker.reopen();
        let asked = drive.clone();
        let shut = kit.tasks().core(move || asked.places()).await;
        assert!(
            shut.as_ref().is_err_and(|why| why.contains("is shut")),
            "{shut:?}"
        );
        // Its lock went with it, and the store opened again holds the
        // place.
        let again = Arc::new(
            drive_store(kit.state(), kit.tasks())
                .await
                .expect("the store opens again once its end ran"),
        );
        let places = kit
            .tasks()
            .core(move || again.places().expect("the places"))
            .await;
        assert_eq!(places.len(), 1);
    });
}

/// A child forked from the test's process and held between its fork and
/// the start of its program. Until then, it holds a copy of each
/// descriptor this process had open when it forked, the locks of an open
/// store among them, as each child that the host or another test starts
/// does for a moment. Its wait runs on the kit's blocking pool, so the
/// paused clock stands still while it holds its copies, as it does while
/// any real child runs, and the test moves it.
struct Forked {
    go: PipeWriter,
    status: Option<JoinHandle<std::io::Result<ExitStatus>>>,
}

impl Forked {
    /// Forks the child, and returns once it holds its copies.
    async fn hold() -> Forked {
        let (mut held, holds) = std::io::pipe().expect("a pipe");
        let (waits, go) = std::io::pipe().expect("a pipe");
        let (holds_fd, waits_fd, go_fd) = (holds.as_raw_fd(), waits.as_raw_fd(), go.as_raw_fd());
        let status = tokio::task::spawn_blocking(move || {
            let mut command = Command::new("true");
            // SAFETY: between its fork and its exec the child calls only
            // close, write and read, each async-signal-safe.
            unsafe {
                command.pre_exec(move || {
                    libc::close(go_fd);
                    let byte = 1u8;
                    libc::write(holds_fd, (&raw const byte).cast(), 1);
                    let mut byte = 0u8;
                    libc::read(waits_fd, (&raw mut byte).cast(), 1);
                    Ok(())
                });
            }
            let status = command.status();
            drop((holds, waits));
            status
        });
        tokio::task::spawn_blocking(move || held.read_exact(&mut [0u8; 1]))
            .await
            .expect("the read's task")
            .expect("the child forked");
        Forked {
            go,
            status: Some(status),
        }
    }

    /// Lets the child go on to its exec, and waits on it.
    async fn release(mut self) {
        self.go.write_all(&[1]).expect("the child let go");
        let status = self.status.take().expect("the child's wait");
        let status = status.await.expect("the wait's task").expect("the child");
        assert!(status.success(), "{status}");
    }
}

impl Drop for Forked {
    /// A child its test did not let go, as where the test failed, goes on
    /// to its exec all the same.
    fn drop(&mut self) {
        if self.status.is_some() {
            let _ = self.go.write_all(&[1]);
        }
    }
}

/// Moves the paused clock on by at most `span`, 10 milliseconds at a time,
/// and stops once `task` has ended.
async fn moved<T>(task: &JoinHandle<T>, span: Duration) {
    let step = Duration::from_millis(10);
    let mut moved = Duration::ZERO;
    while moved < span && !task.is_finished() {
        tokio::time::advance(step).await;
        tokio::task::yield_now().await;
        moved += step;
    }
}

#[test]
fn a_store_opens_again_right_after_its_shut_while_forked_children_hold_its_locks() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(kit.state(), kit.tasks())
                .await
                .expect("the store opens"),
        );
        let asked = drive.clone();
        kit.tasks()
            .core(move || {
                asked
                    .commit(&[a_place(PLACE).launched_event()])
                    .expect("the commit")
            })
            .await;
        let folder = kit.state().join(STORES).join("flume_local");
        assert!(folder.join(EVENT_LOG_LOCK).exists(), "LiveStore's lock");
        // A child forked while the store is open holds a copy of each of
        // its locks, and the shut waits until LiveStore's is let go.
        let first = Forked::hold().await;
        let shutting = drive.clone();
        let closing = tokio::spawn(async move { shutting.open_store().shut().await });
        moved(&closing, Duration::from_secs(1)).await;
        assert!(
            !closing.is_finished(),
            "the shut returned while a child held LiveStore's lock"
        );
        // A child forked while the shut waits holds a copy of the store's
        // own lock, which the shut lets go of for each copy.
        let second = Forked::hold().await;
        first.release().await;
        closing
            .await
            .expect("the shut's task")
            .expect("the store shuts with its locks let go");
        let again = Arc::new(
            drive_store(kit.state(), kit.tasks())
                .await
                .expect("the store opens again right after its shut"),
        );
        let places = kit
            .tasks()
            .core(move || again.places().expect("the places"))
            .await;
        assert_eq!(places.len(), 1);
        second.release().await;
    });
}

/// The examples of each event of version 1, by its name.
fn examples(event: &str) -> Vec<Value> {
    let file = flume_events::schema::event_schema(&format!("v1.{event}")).expect("its file");
    let schema: Value = serde_json::from_str(file.text).expect("its JSON");
    schema["examples"].as_array().cloned().unwrap_or_default()
}

#[test]
fn the_tables_give_what_the_events_mean() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(kit.state(), kit.tasks())
                .await
                .expect("the store opens"),
        );
        // The examples of each event, in an order the fold reads: the
        // places launched first, then what changes them, and the place
        // removed last.
        let mut events = vec![];
        for event in [
            "PlaceLaunched",
            "PlacePhaseChanged",
            "StageChanged",
            "QuestionAsked",
            "QuestionAnswered",
            "EndRecorded",
            "LaunchOffered",
            "LeaseTaken",
            "LiveControlAsked",
            "LiveControlAnswered",
        ] {
            for example in examples(event) {
                events.push(Event::read(&format!("v1.{event}"), example).expect("an example"));
            }
        }
        // A stage past the last held, and an answer to a question never
        // asked.
        let mut second = a_place("4bf92f3577b34da6a3ce929d0e0e4736");
        second.stages.push(StageFacts {
            name: "stages.test#1/1".into(),
            state: "starting".into(),
            starts: 1,
            since: None,
        });
        events.push(second.stage_event(1));
        events.push(
            Event::read(
                "v1.QuestionAnswered",
                serde_json::json!({
                    "place": PLACE, "lease": null, "question": "never#1", "words": "retry",
                    "by": null, "at": "2026-11-30T09:31:00Z"
                }),
            )
            .expect("an answer"),
        );
        let each = events.clone();
        let asked = drive.clone();
        let places = kit
            .tasks()
            .core(move || {
                for event in &each {
                    asked
                        .commit(std::slice::from_ref(event))
                        .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
                }
                asked.places().expect("the places")
            })
            .await;
        assert_eq!(
            places,
            Places::of(&events).places(),
            "the tables and the fold"
        );
        let removed = Event::read("v1.PlaceRemoved", examples("PlaceRemoved").remove(0)).unwrap();
        let removal = removed.clone();
        let asked = drive.clone();
        let places = kit
            .tasks()
            .core(move || {
                asked
                    .commit(std::slice::from_ref(&removal))
                    .expect("the removal");
                asked.places().expect("the places")
            })
            .await;
        events.push(removed);
        assert_eq!(
            places,
            Places::of(&events).places(),
            "the tables and the fold once a place is removed"
        );
    });
}
