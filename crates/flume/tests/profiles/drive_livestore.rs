//! The drive store's profile through LiveStore's Rust client
//! (each-tool-keeps-its-own-store-for-each-drive): the drive store seam's
//! scenarios against it over a scratch state directory, a store's folder
//! with no backend, a store opened again, a second leader refused, and
//! its tables held to the fold of the same events.

use crate::common::*;
use flume::profiles::drive::livestore::{LiveStoreDrive, CLIENT_ID, LEADER_LOCK, STORES};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::drive::{self, DriveStoreHarness};
use flume_seams::*;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A runtime of the test's own, on whose tasks LiveStore's store runs:
/// its threads drive the store's leader while the test's thread asks.
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime")
}

/// The store `flume_local` opened over `state` on `runtime`.
fn open(runtime: &tokio::runtime::Runtime, state: &Path) -> Result<LiveStoreDrive, String> {
    runtime.block_on(LiveStoreDrive::open(state, "flume_local"))
}

struct Harness {
    _scratch: Scratch,
    state: PathBuf,
    runtime: tokio::runtime::Runtime,
    drive: Mutex<Option<Arc<LiveStoreDrive>>>,
}

impl Harness {
    fn new() -> Harness {
        let scratch = Scratch::new("drive-livestore");
        let state = scratch.path("state/flume");
        let runtime = runtime();
        let drive = open(&runtime, &state).expect("the store opens");
        Harness {
            _scratch: scratch,
            state,
            runtime,
            drive: Mutex::new(Some(Arc::new(drive))),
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

    /// A store of LiveStore's refuses no commit it can encode, and the
    /// profile has no mode that refuses one for a test.
    fn refuse_commits(&self, _refuse: bool) -> bool {
        false
    }

    fn open_again(&self) {
        let mut held = self.drive.lock().expect("the store");
        let drive = Arc::try_unwrap(held.take().expect("the store is open"))
            .unwrap_or_else(|_| panic!("the store is still asked of"));
        self.runtime.block_on(drive.close());
        *held = Some(Arc::new(
            open(&self.runtime, &self.state).expect("the store opens again"),
        ));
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

#[test]
fn the_drive_store_profile_passes_the_drive_store_scenarios() {
    pass_all("drive store", &drive::scenarios(), Harness::new);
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
    let scratch = Scratch::new("drive-folder");
    let state = scratch.path("state/flume");
    let runtime = runtime();
    let drive = open(&runtime, &state).expect("the store opens");
    drive
        .commit(&[a_place(PLACE).launched_event()])
        .expect("the commit");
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
    runtime.block_on(drive.close());
    let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
    assert!(
        memchr::memmem::find(&log, b"v1.PlaceLaunched").is_some(),
        "the event log holds no PlaceLaunched"
    );
}

#[test]
fn a_store_opened_again_keeps_its_places_and_its_client_id() {
    let scratch = Scratch::new("drive-again");
    let state = scratch.path("state/flume");
    let runtime = runtime();
    let drive = open(&runtime, &state).expect("the store opens");
    let mut place = a_place(PLACE);
    place.phase = "live".into();
    drive
        .commit(&[place.launched_event(), place.phase_event()])
        .expect("the commit");
    let client = drive.client_id().to_string();
    let before = drive.places().expect("the places");
    assert_eq!(before, vec![place]);
    runtime.block_on(drive.close());
    let again = open(&runtime, &state).expect("the store opens again");
    assert_eq!(again.places().expect("the places again"), before);
    assert_eq!(again.client_id(), client);
    runtime.block_on(again.close());
}

#[test]
fn a_second_leader_is_refused() {
    let scratch = Scratch::new("drive-leader");
    let state = scratch.path("state/flume");
    let runtime = runtime();
    let first = open(&runtime, &state).expect("the store opens");
    let refused = open(&runtime, &state)
        .err()
        .expect("a second leader is refused");
    let folder = state.join(STORES).join("flume_local");
    assert!(refused.contains(&folder.display().to_string()), "{refused}");
    first
        .commit(&[a_place(PLACE).launched_event()])
        .expect("the first still commits");
    assert_eq!(first.places().expect("the places").len(), 1);
    runtime.block_on(first.close());
}

/// The examples of each event of version 1, by its name.
fn examples(event: &str) -> Vec<Value> {
    let file = flume_events::schema::event_schema(&format!("v1.{event}")).expect("its file");
    let schema: Value = serde_json::from_str(file.text).expect("its JSON");
    schema["examples"].as_array().cloned().unwrap_or_default()
}

#[test]
fn the_tables_give_what_the_events_mean() {
    let scratch = Scratch::new("drive-tables");
    let state = scratch.path("state/flume");
    let runtime = runtime();
    let drive = open(&runtime, &state).expect("the store opens");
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
    for event in &events {
        drive
            .commit(std::slice::from_ref(event))
            .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
    }
    assert_eq!(
        drive.places().expect("the places"),
        Places::of(&events).places(),
        "the tables and the fold"
    );
    let removed = Event::read("v1.PlaceRemoved", examples("PlaceRemoved").remove(0)).unwrap();
    drive
        .commit(std::slice::from_ref(&removed))
        .expect("the removal");
    events.push(removed);
    assert_eq!(
        drive.places().expect("the places"),
        Places::of(&events).places(),
        "the tables and the fold once a place is removed"
    );
    runtime.block_on(drive.close());
}
