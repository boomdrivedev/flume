//! The drive store's profile through LiveStore's Rust client
//! (each-tool-keeps-its-own-store-for-each-drive): the drive store seam's
//! scenarios against it over a scratch state directory, a store's folder
//! with no backend, a store opened again, a second leader refused, the
//! store's task ended by its token, a store opened again right after its
//! shut while forked children hold its locks, and its tables held to the
//! fold of the same events.

use crate::common::*;
use flume::profiles::drive::livestore::{
    LiveStoreDrive, CLIENT_ID, EVENT_LOG_LOCK, LEADER_LOCK, STORES,
};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::drive::{self, DriveStoreHarness};
use flume_seams::*;
use serde_json::Value;
use std::io::{PipeWriter, Read as _, Write as _};
use std::os::fd::AsRawFd as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

// Each test runs on tokio's test runtime, one thread with its clock
// paused, which runs the store's task while the test's calls wait on a
// thread of its blocking pool, as the core's calls do under flume host
// (the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock).

/// The store `flume_local` opened over `state` on the current runtime,
/// its task on `tasks`, ended once `stop` is cancelled.
async fn open(
    state: &Path,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<Arc<LiveStoreDrive>, String> {
    LiveStoreDrive::open(state, "flume_local", tasks, stop)
        .await
        .map(Arc::new)
}

/// `call` run on a thread of the runtime's blocking pool, as the core
/// runs, its panic the test's.
async fn blocking<T: Send + 'static>(call: impl FnOnce() -> T + Send + 'static) -> T {
    match tokio::task::spawn_blocking(call).await {
        Ok(answer) => answer,
        Err(error) => std::panic::resume_unwind(error.into_panic()),
    }
}

/// The store's seam call `call`, from a thread of the blocking pool.
async fn asked<T: Send + 'static>(
    drive: &Arc<LiveStoreDrive>,
    call: impl FnOnce(&LiveStoreDrive) -> T + Send + 'static,
) -> T {
    let drive = drive.clone();
    blocking(move || call(&drive)).await
}

/// Closes the store, which no call holds.
async fn close(drive: Arc<LiveStoreDrive>) {
    Arc::try_unwrap(drive)
        .unwrap_or_else(|_| panic!("the store is still asked of"))
        .close()
        .await;
}

/// The conformance suite's harness, on a thread of the blocking pool: it
/// opens and closes the store on the test's runtime through `runtime`.
struct Harness {
    _scratch: Scratch,
    state: PathBuf,
    runtime: Handle,
    tasks: TaskTracker,
    drive: Mutex<Option<Arc<LiveStoreDrive>>>,
}

impl Harness {
    fn new(runtime: &Handle, tasks: &TaskTracker) -> Harness {
        let scratch = Scratch::new("drive-livestore");
        let state = scratch.path("state/flume");
        let drive = runtime
            .block_on(open(&state, tasks, CancellationToken::new()))
            .expect("the store opens");
        Harness {
            _scratch: scratch,
            state,
            runtime: runtime.clone(),
            tasks: tasks.clone(),
            drive: Mutex::new(Some(drive)),
        }
    }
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
        self.runtime.block_on(close(drive));
        *held = Some(
            self.runtime
                .block_on(open(&self.state, &self.tasks, CancellationToken::new()))
                .expect("the store opens again"),
        );
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        if let Some(drive) = self.drive.lock().expect("the store").take() {
            if let Ok(drive) = Arc::try_unwrap(drive) {
                self.runtime.block_on(drive.close());
            }
        }
    }
}

#[tokio::test(start_paused = true)]
async fn the_drive_store_profile_passes_the_drive_store_scenarios() {
    let runtime = Handle::current();
    let tasks = TaskTracker::new();
    let harness_tasks = tasks.clone();
    blocking(move || {
        pass_all("drive store", &drive::scenarios(), || {
            Harness::new(&runtime, &harness_tasks)
        })
    })
    .await;
    tasks.close();
    tasks.wait().await;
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

#[tokio::test(start_paused = true)]
async fn a_drives_store_is_a_folder_with_no_backend() {
    let scratch = Scratch::new("drive-folder");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let drive = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens");
    asked(&drive, |drive| {
        drive
            .commit(&[a_place(PLACE).launched_event()])
            .expect("the commit")
    })
    .await;
    let folder = state.join(STORES).join("flume_local");
    assert_eq!(drive.folder(), folder);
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
    // No backend: nothing of the store is anywhere but its folder, and the
    // event it took is in its event log.
    close(drive).await;
    let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
    assert!(
        memchr::memmem::find(&log, b"v1.PlaceLaunched").is_some(),
        "the event log holds no PlaceLaunched"
    );
}

#[tokio::test(start_paused = true)]
async fn a_store_opened_again_keeps_its_places_and_its_client_id() {
    let scratch = Scratch::new("drive-again");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let drive = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens");
    let mut place = a_place(PLACE);
    place.phase = "live".into();
    let events = [place.launched_event(), place.phase_event()];
    asked(&drive, move |drive| {
        drive.commit(&events).expect("the commit")
    })
    .await;
    let client = drive.client_id().to_string();
    let before = asked(&drive, |drive| drive.places().expect("the places")).await;
    assert_eq!(before, vec![place]);
    close(drive).await;
    let again = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens again");
    let after = asked(&again, |drive| drive.places().expect("the places again")).await;
    assert_eq!(after, before);
    assert_eq!(again.client_id(), client);
    close(again).await;
}

#[tokio::test(start_paused = true)]
async fn a_second_leader_is_refused() {
    let scratch = Scratch::new("drive-leader");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let first = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens");
    let refused = open(&state, &tasks, CancellationToken::new())
        .await
        .err()
        .expect("a second leader is refused");
    let folder = state.join(STORES).join("flume_local");
    assert!(refused.contains(&folder.display().to_string()), "{refused}");
    let places = asked(&first, |drive| {
        drive
            .commit(&[a_place(PLACE).launched_event()])
            .expect("the first still commits");
        drive.places().expect("the places")
    })
    .await;
    assert_eq!(places.len(), 1);
    close(first).await;
}

#[tokio::test(start_paused = true)]
async fn the_stores_task_ends_with_its_token_and_lets_its_lock_go() {
    let scratch = Scratch::new("drive-token");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let root = CancellationToken::new();
    let drive = open(&state, &tasks, root.child_token())
        .await
        .expect("the store opens");
    asked(&drive, |drive| {
        drive
            .commit(&[a_place(PLACE).launched_event()])
            .expect("the commit")
    })
    .await;
    // The resident's stop: its root token cancelled, and its tracker
    // waited on, while a handle to the store is still held.
    root.cancel();
    tasks.close();
    tasks.wait().await;
    let closed = asked(&drive, |drive| drive.places()).await;
    assert!(
        closed.as_ref().is_err_and(|why| why.contains("closed")),
        "{closed:?}"
    );
    // Its lock went with it, and the store opened again holds the place.
    let tasks = TaskTracker::new();
    let again = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens again once its task ended");
    let places = asked(&again, |drive| drive.places().expect("the places")).await;
    assert_eq!(places.len(), 1);
    close(again).await;
}

/// A child forked from this process and held between its fork and its
/// exec. Until it execs, it holds a copy of each descriptor this process
/// had open when it forked, the locks of an open store among them, as
/// each child that the host or another test starts does for a moment.
struct Forked {
    go: PipeWriter,
    child: JoinHandle<std::io::Result<ExitStatus>>,
}

impl Forked {
    /// Forks the child, and returns once it holds its copies.
    fn hold() -> Forked {
        let (mut held, holds) = std::io::pipe().expect("a pipe");
        let (waits, go) = std::io::pipe().expect("a pipe");
        let (holds_fd, waits_fd, go_fd) = (holds.as_raw_fd(), waits.as_raw_fd(), go.as_raw_fd());
        let child = std::thread::spawn(move || {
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
        held.read_exact(&mut [0u8; 1]).expect("the child forked");
        Forked { go, child }
    }

    /// Lets the child go on to its exec, and waits on it.
    fn release(mut self) {
        self.go.write_all(&[1]).expect("the child let go");
        drop(self.go);
        let status = self.child.join().expect("its thread").expect("the child");
        assert!(status.success(), "{status}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_store_opens_again_right_after_its_shut_while_forked_children_hold_its_locks() {
    let scratch = Scratch::new("drive-forked");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let drive = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens");
    asked(&drive, |drive| {
        drive
            .commit(&[a_place(PLACE).launched_event()])
            .expect("the commit")
    })
    .await;
    let folder = state.join(STORES).join("flume_local");
    assert!(folder.join(EVENT_LOG_LOCK).exists(), "LiveStore's lock");
    // A child forked while the store is open holds a copy of each of its
    // locks, and the shut waits until LiveStore's is let go: it has not
    // returned once the paused clock ran a minute on.
    let first = blocking(Forked::hold).await;
    let closing = tokio::spawn(close(drive));
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert!(
        !closing.is_finished(),
        "the shut returned while a child held LiveStore's lock"
    );
    // A child forked while the shut waits holds a copy of flume's lock
    // alone, which the shut lets go of for each copy.
    let second = blocking(Forked::hold).await;
    blocking(move || first.release()).await;
    closing.await.expect("the shut");
    let again = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens again right after its shut");
    let places = asked(&again, |drive| drive.places().expect("the places")).await;
    assert_eq!(places.len(), 1);
    close(again).await;
    blocking(move || second.release()).await;
}

/// The examples of each event of version 1, by its name.
fn examples(event: &str) -> Vec<Value> {
    let file = flume_events::schema::event_schema(&format!("v1.{event}")).expect("its file");
    let schema: Value = serde_json::from_str(file.text).expect("its JSON");
    schema["examples"].as_array().cloned().unwrap_or_default()
}

#[tokio::test(start_paused = true)]
async fn the_tables_give_what_the_events_mean() {
    let scratch = Scratch::new("drive-tables");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let drive = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens");
    // The examples of each event, in an order the fold reads: the places
    // launched first, then what changes them, and the place removed last.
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
    // A stage past the last held, and an answer to a question never asked.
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
    let places = asked(&drive, move |drive| {
        for event in &each {
            drive
                .commit(std::slice::from_ref(event))
                .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
        }
        drive.places().expect("the places")
    })
    .await;
    assert_eq!(
        places,
        Places::of(&events).places(),
        "the tables and the fold"
    );
    let removed = Event::read("v1.PlaceRemoved", examples("PlaceRemoved").remove(0)).unwrap();
    let removal = removed.clone();
    let places = asked(&drive, move |drive| {
        drive
            .commit(std::slice::from_ref(&removal))
            .expect("the removal");
        drive.places().expect("the places")
    })
    .await;
    events.push(removed);
    assert_eq!(
        places,
        Places::of(&events).places(),
        "the tables and the fold once a place is removed"
    );
    close(drive).await;
}
