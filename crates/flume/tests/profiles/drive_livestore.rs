//! The drive store's profile through LiveStore's Rust client
//! (each-tool-keeps-its-own-store-for-each-drive): the drive store seam's
//! scenarios against it over a scratch state directory, a store's folder
//! with no backend, a store opened again, a second leader refused, the
//! store's task ended by its token, and its tables held to the fold of the
//! same events.

use crate::common::*;
use flume::profiles::drive::livestore::{LiveStoreDrive, CLIENT_ID, LEADER_LOCK, STORES};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::drive::{self, DriveStoreHarness};
use flume_seams::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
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
    /// Stops the open store's task, as flume host's stop does.
    stop: Mutex<CancellationToken>,
}

impl Harness {
    fn new(runtime: &Handle, tasks: &TaskTracker) -> Harness {
        let scratch = Scratch::new("drive-livestore");
        let state = scratch.path("state/flume");
        let stop = CancellationToken::new();
        let drive = runtime
            .block_on(open(&state, tasks, stop.clone()))
            .expect("the store opens");
        Harness {
            _scratch: scratch,
            state,
            runtime: runtime.clone(),
            tasks: tasks.clone(),
            drive: Mutex::new(Some(drive)),
            stop: Mutex::new(stop),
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

    /// A store of LiveStore's refuses every commit once its task is
    /// stopped, as flume host's stop stops it, and takes them again once
    /// it is opened again; the profile has no mode for a test.
    fn refuse_commits(&self, refuse: bool) -> bool {
        if refuse {
            self.stop.lock().expect("the store's stop").cancel();
        } else {
            self.open_again();
        }
        true
    }

    fn open_again(&self) {
        let mut held = self.drive.lock().expect("the store");
        let drive = held.take().expect("the store is open");
        self.runtime.block_on(close(drive));
        // The closed store let its lock go; a process another test forks
        // holds the lock's descriptor until it runs its program, so the
        // store opens again within moments. It fails only at a limit that
        // no load reaches (a-gate-test-asserts-no-real-time-bound).
        let until = std::time::Instant::now() + std::time::Duration::from_secs(600);
        let stop = CancellationToken::new();
        *self.stop.lock().expect("the store's stop") = stop.clone();
        let opened = loop {
            match self
                .runtime
                .block_on(open(&self.state, &self.tasks, stop.clone()))
            {
                Err(why) if why.contains("another leader") && std::time::Instant::now() < until => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                opened => break opened,
            }
        };
        *held = Some(opened.expect("the store opens again"));
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        let held = self
            .drive
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(drive) = held {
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
    // On the paused clock, a store some handle still holds open fails the
    // test at once, never hangs it.
    tokio::time::timeout(std::time::Duration::from_secs(600), tasks.wait())
        .await
        .expect("each store closed and its task ended");
}

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

/// The launch's request of the place `PLACE`.
fn a_place() -> Event {
    drive::launched(PLACE, None)
}

#[tokio::test(start_paused = true)]
async fn a_drives_store_is_a_folder_with_no_backend() {
    let scratch = Scratch::new("drive-folder");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let drive = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens");
    asked(&drive, |drive| {
        drive.commit(&[a_place()]).expect("the commit")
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
        memchr::memmem::find(&log, b"v1.LaunchAsked").is_some(),
        "the event log holds no LaunchAsked"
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
    let events = [a_place(), drive::make_begun(PLACE), drive::made(PLACE)];
    let committed = events.clone();
    asked(&drive, move |drive| {
        drive.commit(&committed).expect("the commit")
    })
    .await;
    let client = drive.client_id().to_string();
    let read = |drive: &LiveStoreDrive| {
        (
            drive.places().expect("the places"),
            drive.events(PLACE).expect("the events"),
            drive
                .at(&drive.places().expect("the places")[0].place.location_digest)
                .expect("the place at its location"),
        )
    };
    let before = asked(&drive, read).await;
    assert_eq!(before.0, vec![HeldState::of(&events).expect("the place")]);
    assert_eq!(before.1, events.to_vec());
    assert_eq!(before.2.as_deref(), Some(PLACE));
    close(drive).await;
    let again = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens again");
    let after = asked(&again, read).await;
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
        drive.commit(&[a_place()]).expect("the first still commits");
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
        drive.commit(&[a_place()]).expect("the commit")
    })
    .await;
    // The resident's stop: its root token cancelled, and its tracker
    // waited on, while a handle to the store is still held.
    root.cancel();
    tasks.close();
    // On the paused clock, a store some handle still holds open fails the
    // test at once, never hangs it.
    tokio::time::timeout(std::time::Duration::from_secs(600), tasks.wait())
        .await
        .expect("each store closed and its task ended");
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

/// The first example of the event `name` of version 1, with `set` over
/// its fields.
fn example(name: &str, set: Value) -> Event {
    let mut example = flume_events::schema::examples(&format!("v1.{name}"))
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no example of {name}"));
    if let (Some(example), Value::Object(set)) = (example.as_object_mut(), set) {
        example.extend(set);
    }
    Event::read(&format!("v1.{name}"), example).unwrap_or_else(|why| panic!("{name}: {why}"))
}

/// The side effect `act` begun under the key `<act>/1`, its own fields
/// `own`.
fn begun(act: &str, own: Value) -> Event {
    let mut effect = json!({ "act": act, "key": format!("{act}/1") });
    if let (Some(effect), Value::Object(own)) = (effect.as_object_mut(), own) {
        effect.extend(own);
    }
    example("EffectBegun", json!({ "effect": effect }))
}

/// The examples of every event of a place, in an order the machine makes
/// them: its launch's request, its making and its readiness, its agent's
/// start and what is read of it, the requests of its callers, its stage's
/// end handed on, its submission, its fixes and its branch, its ends
/// delivered, a failed effect, its end, its tidy and its removal; each
/// outcome after the effect it ends, naming it.
fn a_places_life() -> Vec<Event> {
    let start = flume_events::schema::examples("v1.EffectBegun")
        .into_iter()
        .find(|example| example["effect"]["act"] == "start")
        .expect("a start's example");
    let mut start = Event::read("v1.EffectBegun", start).expect("the start's example");
    if let Event::EffectBegun(begun) = &mut start {
        let mut json = serde_json::to_value(&*begun).expect("its JSON");
        json["effect"]["key"] = json!("start/1");
        *begun = serde_json::from_value(json).expect("the start begun");
    }
    let ended = |name: &str, act: &str| example(name, json!({ "effect": format!("{act}/1") }));
    let mut life = vec![
        example("LaunchAsked", json!({})),
        begun("make", json!({})),
        ended("PlaceMade", "make"),
        begun("ready", json!({})),
        ended("ReadinessRan", "ready"),
        start,
        ended("AgentStarted", "start"),
    ];
    for name in ["AgentDialog", "AgentReady", "PromptReceived"] {
        life.push(example(name, json!({})));
    }
    // Each outcome after the effect it ends, so its meaning is taken.
    life.extend([
        begun(
            "prompt",
            json!({ "stage": "code", "start": 1, "sending": 0 }),
        ),
        ended("PromptSent", "prompt"),
        begun("trust", json!({ "stage": "code", "start": 1 })),
        ended("TrustAnswered", "trust"),
        begun(
            "batch",
            json!({
                "recipient": "ops",
                "session": "s-ops",
                "claimed": 1764496000,
                "keys": ["fix--one/t/stage/code/1/delivered"],
                "by": "flume",
            }),
        ),
        ended("BatchHanded", "batch"),
    ]);
    for name in [
        "AgentAsking",
        "HeadMoved",
        "AgentQuiet",
        "AgentPastLimit",
        "StageStuck",
        "StageEndRead",
        "RoomRead",
        "RoomCarryCleared",
        "HoldAsked",
        "HoldLifted",
        "PriorityAsked",
        "MessageAsked",
        "MessageOffered",
        "MessageTaken",
        "MessageUntaken",
        "MessageTakenBack",
        "HandingMarked",
        "NeedsSaid",
        "AnswerClaimed",
        "AnswerTaken",
        "AnswerClaimLet",
        "AgentAnswered",
        "WaitingRead",
        "WaitOpened",
        "WaitMarked",
        "WaitEnded",
        "PlaceStalled",
        "RoleUnwoken",
        "AnswerGiven",
        "ChartTicked",
        "ChartWordsRead",
        "ForecastRead",
        "AccountMoved",
        "StartUnsettled",
        "StartUncarried",
        "StageRequeued",
        "StartRefused",
        "RoomAwaited",
        "AgentGone",
        "AgentLost",
        "AgentNeverBegun",
        "AgentNotOpened",
        "StageEnded",
        "StageStopped",
        "StageOnHold",
        "AgentHibernating",
        "HibernationRefused",
        "AgentHibernated",
        "HibernationStopped",
        "SessionLetGo",
        "SessionLeftInPane",
        "SessionEnded",
        "EndRecorded",
    ] {
        life.push(example(name, json!({})));
    }
    life.extend([
        begun(
            "close",
            json!({ "stage": "code", "start": 1, "for": { "is": "delivered" } }),
        ),
        ended("AgentClosed", "close"),
        begun(
            "hand",
            json!({
                "stage": "code",
                "start": 1,
                "end": null,
                "words": "go on",
                "at": 1764496000,
                "until": 1764496600,
                "offered": false,
            }),
        ),
        ended("WordsHanded", "hand"),
        example("RetryAsked", json!({})),
        example("StopAsked", json!({})),
        example("FinishAsked", json!({})),
        example("HibernateAsked", json!({})),
        example("ResumeAsked", json!({})),
        example("StagesUnreached", json!({})),
        example("SentBack", json!({})),
        example("FailureRead", json!({})),
        example("SubmissionDue", json!({})),
        begun("submit", json!({ "submit": 1 })),
        ended("Submitted", "submit"),
        example("SubmissionUnread", json!({})),
        example("SubmissionRead", json!({})),
        example("SubmissionTaken", json!({})),
        example("LandingRefused", json!({})),
        example("LandingRetaken", json!({})),
        example("SubmissionWaits", json!({})),
        example("SubmissionDecided", json!({})),
        begun("confirm", json!({ "submission": "submit/1" })),
        ended("OutcomeConfirmed", "confirm"),
        begun("launch-fix", json!({ "number": 1, "name": "spring-1" })),
        ended("FixLaunched", "launch-fix"),
        example("FixEnded", json!({})),
        example("FixRefused", json!({})),
        begun("open-branch", json!({ "branch": "fix/store-drives" })),
        ended("BranchOpened", "open-branch"),
        example("CheckoutsMoved", json!({})),
        begun("close-branch", json!({ "branch": "fix/store-drives" })),
        ended("BranchClosed", "close-branch"),
        begun("show", json!({})),
        ended("CluesShown", "show"),
        begun(
            "close",
            json!({ "stage": "code", "start": 1, "for": { "is": "stop" } }),
        ),
        ended("EffectFailed", "close"),
        example("DoneAsked", json!({})),
        example("DropAsked", json!({})),
        example("WorkOver", json!({})),
        example("PlaceKept", json!({})),
        example("PlaceGone", json!({})),
        example("TraceEnded", json!({})),
        example("TidyAsked", json!({})),
        begun("tidy", json!({})),
        ended("TidyEnded", "tidy"),
        example("PlaceTidied", json!({})),
        example("TidiedPending", json!({})),
        begun("remove", json!({ "undo": false })),
        ended("PlaceRemoved", "remove"),
    ]);
    life
}

#[tokio::test(start_paused = true)]
async fn the_tables_give_what_the_events_mean() {
    // Each event committed through the profile, and the place's
    // state its tables give held equal to the fold's of the events so far.
    let scratch = Scratch::new("drive-tables");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let drive = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens");
    let life = a_places_life();
    let names: Vec<&str> = life.iter().map(Event::name).collect();
    for name in flume_events::schema::FILES
        .iter()
        .filter(|file| file.version == 1 && file.file != "shared.schema.json")
        .map(|file| format!("v1.{}", file.file.trim_end_matches(".schema.json")))
        .filter(|name| {
            ![
                "v1.LaunchOffered",
                "v1.LeaseTaken",
                "v1.LaunchDeclined",
                "v1.LiveControlAsked",
                "v1.LiveControlAnswered",
            ]
            .contains(&name.as_str())
        })
    {
        assert!(names.contains(&name.as_str()), "the life holds no {name}");
    }
    let each = life.clone();
    asked(&drive, move |drive| {
        for (n, event) in each.iter().enumerate() {
            drive
                .commit(std::slice::from_ref(event))
                .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
            let tables = drive.place(PLACE).expect("the place's tables");
            assert_eq!(
                tables.is_some(),
                n + 1 < each.len(),
                "the place after {}",
                event.name()
            );
            assert_eq!(
                tables,
                HeldState::of(&each[..=n]),
                "the tables and the fold after {}",
                event.name()
            );
        }
        assert_eq!(
            drive.events(PLACE).expect("the place's events"),
            each,
            "the place's events in the order committed"
        );
        assert_eq!(drive.places().expect("the places"), vec![]);
    })
    .await;
    close(drive).await;
}

#[tokio::test(start_paused = true)]
async fn a_commit_tells_of_its_place() {
    // Each commit's places, once for each commit, whoever made
    // it; a place no commit touched named in none.
    let scratch = Scratch::new("drive-changes");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let drive = open(&state, &tasks, CancellationToken::new())
        .await
        .expect("the store opens");
    let mut changes = drive.changes();
    const OTHER: &str = "4bf92f3577b34da6a3ce929d0e0e4736";
    // One commit of an event of each of two places, then one more of the
    // first.
    asked(&drive, |drive| {
        drive
            .commit(&[a_place(), drive::launched(OTHER, None)])
            .expect("the first commit");
        drive
            .commit(&[drive::make_begun(PLACE)])
            .expect("the second commit");
    })
    .await;
    let mut first = changes.recv().await.expect("the first commit's places");
    first.sort();
    let mut both = vec![PLACE.to_string(), OTHER.to_string()];
    both.sort();
    assert_eq!(first, both, "each place's id for the first commit");
    assert_eq!(
        changes.recv().await,
        Some(vec![PLACE.to_string()]),
        "the first place's id for the second"
    );
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    assert!(changes.try_recv().is_err(), "a change told twice");
    drop(changes);
    close(drive).await;
}

/// A store of the profile's in a scratch folder of its own, gone with it.
struct Mirror {
    drive: Arc<LiveStoreDrive>,
    _scratch: Scratch,
}

impl DriveStore for Mirror {
    fn id(&self) -> &str {
        self.drive.id()
    }
    fn commit(&self, events: &[Event]) -> Result<(), String> {
        self.drive.commit(events)
    }
    fn place(&self, place: &str) -> Result<Option<HeldState>, String> {
        self.drive.place(place)
    }
    fn places(&self) -> Result<Vec<HeldState>, String> {
        self.drive.places()
    }
    fn at(&self, location: &str) -> Result<Option<String>, String> {
        self.drive.at(location)
    }
    fn events(&self, place: &str) -> Result<Vec<Event>, String> {
        self.drive.events(place)
    }
    fn asked(&self, request: &str) -> Result<Option<String>, String> {
        self.drive.asked(request)
    }
}

#[tokio::test(start_paused = true)]
async fn the_engines_scenarios_read_the_same_through_the_profile() {
    // Every event the engine commits in its scenarios of a
    // place's machine, its held state and its tidies committed through the
    // profile too, and each place it names read there as the fold reads it.
    use flume_conformance::engine;
    let runtime = Handle::current();
    let tasks = TaskTracker::new();
    let opening = tasks.clone();
    let disagreed = blocking(move || {
        flume_fakes::mirror_with(Some(Arc::new(move || {
            let scratch = Scratch::new("drive-mirror");
            let drive = runtime
                .block_on(open(
                    &scratch.path("state/flume"),
                    &opening,
                    CancellationToken::new(),
                ))
                .expect("the mirror opens");
            Arc::new(Mirror {
                drive,
                _scratch: scratch,
            }) as Arc<dyn DriveStore>
        })));
        for (area, scenarios) in [
            ("place machine", engine::place_machine::scenarios()),
            ("held state", engine::held_state::scenarios()),
            ("tidying", engine::tidying::scenarios()),
            ("batch", engine::batches::scenarios()),
        ] {
            pass_all(area, &scenarios, || ());
        }
        flume_fakes::mirror_with(None);
        flume_fakes::mirrored()
    })
    .await;
    assert!(
        disagreed.is_empty(),
        "{} disagreements:\n{}",
        disagreed.len(),
        disagreed
            .iter()
            .take(20)
            .map(|line| line.chars().take(1500).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    );
    tasks.close();
    // On the paused clock, a store some handle still holds open fails the
    // test at once, never hangs it.
    tokio::time::timeout(std::time::Duration::from_secs(600), tasks.wait())
        .await
        .expect("each store closed and its task ended");
}

/// flume host's machine over the core, holding each place it reacted to.
struct Counted {
    core: flume::resident::CoreMachine,
    reacted: Mutex<Vec<String>>,
}

impl flume::resident::Machine for Counted {
    fn place_of(&self, id: &str) -> Option<String> {
        self.core.place_of(id)
    }

    fn react(&self, place: &str) -> Vec<String> {
        self.reacted.lock().unwrap().push(place.to_string());
        self.core.react(place)
    }

    fn run_effect(&self, place: &str, key: &str) -> Option<flume_core::Outcome> {
        self.core.run_effect(place, key)
    }

    fn conclude(&self, place: &str, outcome: flume_core::Outcome) {
        self.core.conclude(place, outcome);
    }

    fn opened(&self) -> Vec<String> {
        self.core.opened()
    }
}

/// A merge queue's subscription that hears nothing, held until it is
/// stopped.
struct Unheard;

impl flume::resident::Subscribes for Unheard {
    async fn hold(
        &self,
        _follow: tokio::sync::watch::Receiver<std::collections::BTreeSet<String>>,
        _heard: Arc<tokio::sync::Notify>,
        stop: CancellationToken,
    ) -> String {
        stop.cancelled().await;
        "stopped".into()
    }
}

#[tokio::test(start_paused = true)]
async fn a_restart_runs_each_open_effect_again() {
    // place-machine, "Each side effect runs once across restarts": a
    // launch's readiness begun beside its place's task, and flume host
    // stopped before it ran. flume host, `resident::hosting` as `flume
    // host` runs it, starts again over the store: it reacts to the place
    // though nothing of it changes, runs the readiness in a child task,
    // and its conclusion starts the first stage; the test calls no
    // reaction itself.
    use flume_conformance::engine::world::{launch, World};
    let scratch = Scratch::new("drive-restart");
    let state = scratch.path("state/flume");
    let world = World::new();
    let build: flume::commands::Build = {
        let (resolver, terminal, store, history, host, defaults) = (
            world.resolver.clone(),
            world.terminal.clone(),
            world.store.clone(),
            world.history.clone(),
            world.host.clone(),
            world.defaults.clone(),
        );
        Arc::new(move |drive: Arc<dyn DriveStore>| {
            Ok(flume_core::Engine::new(
                resolver.clone(),
                terminal.clone(),
                store.clone(),
                drive,
                history.clone(),
                host.clone(),
                defaults.clone(),
            ))
        })
    };
    let one = World::id("fix", "one");
    // The first flume: the launch awaits its readiness, left open, and the
    // store is closed.
    {
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let drive = open(&state, &tasks, stop.child_token())
            .await
            .expect("the store opens");
        let launching = build.clone();
        let answer = blocking(move || {
            launching(drive)
                .expect("the core")
                .launch(&launch("fix", "one", Some("x")))
        })
        .await;
        assert!(
            matches!(answer, flume_core::Answer::Awaiting { .. }),
            "the launch did not await its readiness: {answer:?}"
        );
        stop.cancel();
        tasks.close();
        tasks.wait().await;
    }
    assert_eq!(world.terminal.log.count("open"), 0, "agents opened before");
    // flume host starts again over the store.
    let socket = scratch.path("flume.sock");
    let stop = CancellationToken::new();
    let hosted = tokio::spawn({
        let (build, state, socket, stop) =
            (build.clone(), state.clone(), socket.clone(), stop.clone());
        async move { flume::resident::hosting(build, Unheard, 3600, &state, &socket, stop).await }
    });
    for _ in 0..100 {
        if world.terminal.log.count("open") > 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(world.terminal.log.count("open"), 1, "agents opened");
    stop.cancel();
    hosted
        .await
        .expect("flume host's task")
        .expect("flume host ran");
    // The store opened again holds no effect of the place open.
    let tasks = TaskTracker::new();
    let closing = CancellationToken::new();
    let drive = open(&state, &tasks, closing.child_token())
        .await
        .expect("the store opens again");
    let opened = blocking({
        let build = build.clone();
        move || {
            build(drive)
                .expect("the core")
                .held(&one)
                .map(|held| held.effects)
        }
    })
    .await;
    assert_eq!(
        opened.map(|effects| effects.len()),
        Some(0),
        "an effect left open"
    );
    closing.cancel();
    tasks.close();
    // On the paused clock, a store some handle still holds open fails the
    // test at once, never hangs it.
    tokio::time::timeout(std::time::Duration::from_secs(600), tasks.wait())
        .await
        .expect("each store closed and its task ended");
}

#[tokio::test(start_paused = true)]
async fn a_change_from_elsewhere_wakes_its_place_once() {
    // place-machine, "A change from elsewhere": flume host's tasks over
    // the core and the store's subscription, two places in the store, and
    // an event of one committed to the store outside flume host's acts:
    // flume host reacts to that place once, and to no other.
    use flume_conformance::engine::world::{launch, World};
    let scratch = Scratch::new("drive-elsewhere");
    let state = scratch.path("state/flume");
    let tasks = TaskTracker::new();
    let stop = CancellationToken::new();
    let drive = open(&state, &tasks, stop.child_token())
        .await
        .expect("the store opens");
    let world = World::new();
    let core: flume::resident::Core = {
        let (resolver, terminal, store, history, host, defaults) = (
            world.resolver.clone(),
            world.terminal.clone(),
            world.store.clone(),
            world.history.clone(),
            world.host.clone(),
            world.defaults.clone(),
        );
        let drive: Arc<dyn DriveStore> = drive.clone();
        Arc::new(move || {
            Ok(flume_core::Engine::new(
                resolver.clone(),
                terminal.clone(),
                store.clone(),
                drive.clone(),
                history.clone(),
                host.clone(),
                defaults.clone(),
            ))
        })
    };
    let one = World::id("fix", "one");
    // Two places launched, each driven to rest, so `one`'s clues show `two`
    // running beside it before flume host subscribes.
    let launching = core.clone();
    blocking({
        move || {
            let engine = launching().expect("the core");
            for name in ["one", "two"] {
                let answer = engine.launch(&launch("fix", name, Some("x")));
                assert!(
                    answer.refusal().is_none(),
                    "the launch of {name}: {answer:?}"
                );
            }
            // Each place's reactions, each effect they leave open run
            // beside its task and concluded there, as flume host's tasks
            // run them, until none is open.
            for _ in 0..20 {
                let mut ran = false;
                for name in ["one", "two"] {
                    let id = World::id("fix", name);
                    for key in engine.react(&id) {
                        if let Some(outcome) = engine.run_effect(&id, &key) {
                            engine.conclude(&id, outcome);
                            ran = true;
                        }
                    }
                }
                if !ran {
                    break;
                }
            }
        }
    })
    .await;
    let one_id = asked(&drive, {
        let location = flume_core::location_digest(&one);
        move |drive| drive.at(&location)
    })
    .await
    .expect("the store reads")
    .expect("one in the store");
    let machine = Arc::new(Counted {
        core: flume::resident::CoreMachine(core.clone()),
        reacted: Mutex::default(),
    });
    let lanes = Arc::new(flume::resident::Lanes::new(
        machine.clone(),
        tasks.clone(),
        stop.child_token(),
    ));
    let (moved, _moves) = tokio::sync::watch::channel(0u64);
    tasks.spawn(flume::resident::follow(
        drive.changes(),
        lanes.clone(),
        machine.clone(),
        moved,
        stop.clone(),
    ));
    // A fact of the agent's watch read again from elsewhere, as it
    // stands, so the reaction to it commits nothing that wakes the place
    // again.
    asked(&drive, {
        let one_id = one_id.clone();
        move |drive| {
            let events = drive.events(&one_id).expect("the store reads");
            let started = events
                .iter()
                .rfind(|event| event.name() == "v1.AgentStarted")
                .expect("the agent started")
                .json();
            let read = json!({
                "place": started["place"],
                "lease": started["lease"],
                "at": started["at"],
                "index": started["index"],
                "stage": started["stage"],
                "start": started["start"],
                "past": false,
            });
            drive
                .commit(&[Event::read("v1.AgentPastLimit", read).expect("the event")])
                .expect("the commit from elsewhere");
        }
    })
    .await;
    let before = asked(&drive, {
        let one_id = one_id.clone();
        move |drive| drive.events(&one_id).expect("the store reads").len()
    })
    .await;
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    let after = asked(&drive, {
        let one_id = one_id.clone();
        move |drive| drive.events(&one_id).expect("the store reads").len()
    })
    .await;
    assert_eq!(after, before, "the reaction committed");
    assert_eq!(
        *machine.reacted.lock().unwrap(),
        vec![one.0.clone()],
        "the places flume host reacted to"
    );
    stop.cancel();
    tasks.close();
    // On the paused clock, a store some handle still holds open fails the
    // test at once, never hangs it.
    tokio::time::timeout(std::time::Duration::from_secs(600), tasks.wait())
        .await
        .expect("each store closed and its task ended");
}
