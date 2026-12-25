//! The store profile over the host's state directory: the store seam's
//! scenarios against it over a scratch state directory, two processes
//! writing at one version, and a restart while a code stage works, which
//! loses nothing, with the store the engine's
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).

use crate::common::*;
use flume::profiles::store::state_dir::StateDir;
use flume_conformance::engine::world::{launch, launched, World};
use flume_conformance::scenario::{pass_all, sample_held};
use flume_conformance::seams::store::{self, StoreHarness};
use flume_core::Engine;
use flume_seams::*;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Harness {
    scratch: Scratch,
    seam: StateDir,
}

impl Harness {
    fn new() -> Harness {
        let scratch = Scratch::new("store");
        let seam = StateDir::at(scratch.path("state/flume"));
        Harness { scratch, seam }
    }
}

impl StoreHarness for Harness {
    type Seam = StateDir;

    fn seam(&self) -> &StateDir {
        &self.seam
    }

    fn another(&self) -> Arc<dyn Store> {
        Arc::new(StateDir::at(self.scratch.path("state/flume")))
    }

    fn repository(&self) -> String {
        self.scratch
            .path("repository")
            .to_string_lossy()
            .into_owned()
    }

    fn record_made(&self, place: &PlaceId, line: &str) {
        use std::io::Write;
        let path = Path::new(&self.seam.folder(place)).join(MADE);
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("made.jsonl");
        writeln!(file, "{line}").expect("a line of made.jsonl");
    }
}

#[test]
fn the_store_profile_passes_the_store_scenarios() {
    pass_all("store", &store::scenarios(), Harness::new);
}

#[test]
fn a_removed_place_leaves_nothing_in_the_state_directory() {
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--gone");
    let held = sample_held(&id, "/repository");
    let Written::Written { version } = harness.seam.write(&id, None, Some(&held)) else {
        panic!("the first write was refused");
    };
    let folder = harness.seam.folder(&id);
    assert!(
        Path::new(&folder).is_dir(),
        "the place's folder is not made"
    );
    std::fs::write(Path::new(&folder).join("mark"), "").unwrap();
    assert!(matches!(
        harness.seam.write(&id, Some(version), None),
        Written::Written { .. }
    ));
    let left: Vec<String> = std::fs::read_dir(harness.seam.places())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(left.is_empty(), "the state directory keeps {left:?}");
    let Written::Written { version: again } = harness.seam.write(&id, None, Some(&held)) else {
        panic!("a place made again was refused");
    };
    assert!(
        again > version,
        "a place made again reused the version {version}"
    );
}

/// Waits until every file written before now has stood unchanged long
/// enough for the store to trust its identity, two seconds.
fn settled() {
    std::thread::sleep(Duration::from_millis(2_100));
}

/// The file of the place `id` in the store `store`.
fn file_of(store: &StateDir, id: &PlaceId) -> std::path::PathBuf {
    let folder = store.folder(id);
    let name = Path::new(&folder).file_name().expect("a name");
    store
        .places()
        .join(format!("{}.json", name.to_string_lossy()))
}

#[test]
fn the_stores_of_one_process_parse_a_document_once_while_its_file_stands() {
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--one");
    let held = sample_held(&id, "/repository");
    let one = &harness.seam;
    let two = StateDir::at(harness.scratch.path("state/flume"));
    assert!(matches!(
        one.write(&id, None, Some(&held)),
        Written::Written { .. }
    ));
    settled();
    let first = one.read(&id).expect("the document");
    let parses = one.parses();
    let second = two.read(&id).expect("the document");
    let every = two.read_every();
    assert!(first.document.is_shared_with(&second.document));
    assert!(first.document.is_shared_with(&every[0].document));
    assert_eq!(two.parses(), parses, "a file that did not change");

    // Another process writes a document of the same length over it.
    let file = file_of(one, &id);
    let text = std::fs::read_to_string(&file).unwrap();
    let version = first.version.to_string();
    let next = (first.version + 1).to_string();
    assert_eq!(version.len(), next.len());
    std::fs::write(&file, text.replace(&version, &next)).unwrap();
    assert_eq!(
        two.read(&id).map(|read| read.version),
        Some(first.version + 1)
    );
}

#[test]
fn a_write_through_the_store_is_read_back_at_once_and_a_removal_reads_as_none() {
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--one");
    let mut held = sample_held(&id, "/repository");
    let store = &harness.seam;
    let another = StateDir::at(harness.scratch.path("state/flume"));
    let Written::Written { version } = store.write(&id, None, Some(&held)) else {
        panic!("the first write was refused");
    };
    settled();
    assert_eq!(another.read(&id).map(|read| read.version), Some(version));
    held.phase = Phase::Live;
    held.place.address = Some("madswan/atlas".into());
    let Written::Written { version } = store.write(&id, Some(version), Some(&held)) else {
        panic!("the write was refused");
    };
    let read = another.read(&id).expect("the document");
    assert_eq!(read.version, version);
    assert_eq!(read.document, HeldDocument::of(&held));
    settled();
    assert!(another.read(&id).is_some());
    assert!(matches!(
        store.write(&id, Some(version), None),
        Written::Written { .. }
    ));
    assert_eq!(another.read(&id), None);
    assert!(another.read_every().is_empty());
}

#[test]
fn a_settle_round_parses_no_more_documents_than_changed() {
    const PLACES: usize = 50;
    let scratch = Scratch::new("round");
    let root = scratch.path("state/flume");
    let world = World::new();
    // A core for each act, as flume host builds one.
    let core = || {
        Engine::new(
            world.resolver.clone(),
            world.terminal.clone(),
            Arc::new(StateDir::at(&root)),
            world.drives.clone(),
            world.history.clone(),
            world.host.clone(),
            world.defaults.clone(),
        )
        .with_fetcher(world.fetcher.clone())
    };
    let names: Vec<String> = (0..PLACES).map(|n| format!("n{n}")).collect();
    for name in &names {
        launched(&world.engine.launch(&launch("fix", name, Some("x")))).expect("the launch");
    }
    world.engine.settle(None);
    // The places as they stand in the world's store, each written once here,
    // since each write of a launch waits on the disk.
    let store = StateDir::at(&root);
    for held in world.store.every_versioned() {
        assert!(matches!(
            store.write(&held.state.place.id, None, Some(&held.state)),
            Written::Written { .. }
        ));
    }
    core().settle(None);
    settled();
    assert_eq!(store.read_every().len(), PLACES);

    let before = store.parses();
    core().settle(None);
    assert_eq!(store.parses() - before, 0, "a round over what stands");

    // Another process writes three of the documents.
    let changed = &names[..3];
    for name in changed {
        let file = file_of(&store, &World::id("fix", name));
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, text).unwrap();
    }
    settled();
    let before = store.parses();
    core().settle(None);
    assert_eq!(
        store.parses() - before,
        changed.len() as u64,
        "a round over three documents changed"
    );
}

#[test]
fn a_written_document_holds_no_launch_or_end() {
    // A landed place's held state, written through the profile: its file
    // holds none of the facts flume's store holds of its launch and its
    // end, and holds the rest of the place.
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--landed");
    let mut held = sample_held(&id, "/repository");
    held.place.address = Some("madswan/atlas".into());
    held.trace = Some(TraceHeld {
        trace: "0af7651916cd43dd8448eb211c80319c".into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    });
    held.phase = Phase::Over {
        over: Over::Landed {
            commit: Revision::new("3213e81e"),
        },
        kept: None,
    };
    let Written::Written { .. } = harness.seam.write(&id, None, Some(&held)) else {
        panic!("the first write was refused");
    };
    let file = harness
        .seam
        .places()
        .join("repository%places%fix--landed.json");
    let text = std::fs::read_to_string(&file).expect("the place's file");
    let document: serde_json::Value = serde_json::from_str(&text).expect("the file is JSON");
    let state = &document["state"];
    for gone in [
        "/place/name",
        "/place/branch",
        "/place/base",
        "/place/address",
        "/trace/from",
        "/phase/over/over",
    ] {
        assert!(state.pointer(gone).is_none(), "{gone} in {text}");
    }
    for word in ["fix/one", "madswan/atlas", "3213e81e"] {
        assert!(!text.contains(word), "{word} in {text}");
    }
    for kept in [
        "/phase/over",
        "/stages/0/name",
        "/ends",
        "/submission",
        "/place/settings",
        "/trace/trace",
    ] {
        assert!(state.pointer(kept).is_some(), "{kept} not in {text}");
    }
    let read = harness.seam.read(&id).expect("the place reads");
    assert_eq!(read.document, HeldDocument::of(&held));
}

/// An end of the stage `stage`'s start `start`, read at `read_at`.
fn an_end(stage: &str, start: u32, state: StageState, read_at: Seconds) -> EndHeld {
    EndHeld {
        of: EndOf::Stage {
            stage: stage.into(),
            start,
            state,
            quiet_from: (state == StageState::Stuck).then_some(read_at - 60),
            answered: 0,
            end: Box::default(),
        },
        read_at,
        delivery_recorded: false,
        answer: None,
        claim: None,
    }
}

#[test]
fn a_written_document_holds_no_run_or_its_end() {
    // A place whose code stage delivered at its second run, and whose
    // verify stage is stuck, written through the profile: its file holds
    // no count of the code stage's starts and no outcome or time of its
    // end, and holds the stuck end whole.
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--runs");
    let mut held = sample_held(&id, "/repository");
    held.stages[0].state = StageState::Delivered;
    held.stages[0].starts = 2;
    let mut verify = held.stages[0].clone();
    verify.name = "verify".into();
    verify.state = StageState::Stuck;
    verify.starts = 1;
    held.stages.push(verify);
    held.ends = vec![
        an_end("code", 2, StageState::Delivered, 1_764_494_400),
        an_end("verify", 1, StageState::Stuck, 1_764_494_500),
    ];
    let Written::Written { .. } = harness.seam.write(&id, None, Some(&held)) else {
        panic!("the first write was refused");
    };
    let file = harness
        .seam
        .places()
        .join("repository%places%fix--runs.json");
    let text = std::fs::read_to_string(&file).expect("the place's file");
    let document: serde_json::Value = serde_json::from_str(&text).expect("the file is JSON");
    let state = &document["state"];
    for gone in [
        "/stages/0/starts",
        "/stages/1/starts",
        "/ends/0/state",
        "/ends/0/read_at",
    ] {
        assert!(state.pointer(gone).is_none(), "{gone} in {text}");
    }
    assert_eq!(state["ends"][0]["stage"], "code");
    assert_eq!(state["ends"][0]["start"], 2);
    assert_eq!(state["ends"][1]["state"], "stuck");
    assert_eq!(state["ends"][1]["read_at"], 1_764_494_500);
    let read = harness.seam.read(&id).expect("the place reads");
    assert_eq!(read.document, HeldDocument::of(&held));
}

/// The variables a child process of this test binary is handed.
const CHILD_ROOT: &str = "FLUME_TEST_STORE_ROOT";
const CHILD_AT: &str = "FLUME_TEST_STORE_AT";
const CHILD_MARK: &str = "FLUME_TEST_STORE_MARK";
const CHILD_GO: &str = "FLUME_TEST_STORE_GO";
const CHILD: &str = "profiles::store_state_dir::a_child_process_writes_at_a_version";

/// The child's half of the two-process write: once the go file stands,
/// one write at the version it is handed, its answer printed. Run by the
/// test below as a process of its own; it does nothing otherwise.
#[test]
fn a_child_process_writes_at_a_version() {
    let Some(root) = std::env::var_os(CHILD_ROOT) else {
        return;
    };
    let at: u64 = std::env::var(CHILD_AT).unwrap().parse().unwrap();
    let mark = std::env::var(CHILD_MARK).unwrap();
    let go = std::env::var_os(CHILD_GO).unwrap();
    let store = StateDir::at(root);
    let id = PlaceId::new("/repository/places/fix--shared");
    let mut held = sample_held(&id, "/repository");
    held.place.mark = Some(mark);
    let deadline = Instant::now() + Duration::from_secs(30);
    while !Path::new(&go).exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    let answer = match store.write(&id, Some(at), Some(&held)) {
        Written::Written { .. } => "written",
        Written::Moved => "moved",
    };
    println!("\nanswer={answer}");
}

#[test]
fn two_processes_writing_at_one_version_leave_one_write() {
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    let id = PlaceId::new("/repository/places/fix--shared");
    let held = sample_held(&id, "/repository");
    let Written::Written { mut version } = harness.seam.write(&id, None, Some(&held)) else {
        panic!("the first write was refused");
    };
    for round in 0..5 {
        let go = harness.scratch.path(&format!("go-{round}"));
        let children: Vec<_> = ["one", "two"]
            .iter()
            .map(|mark| {
                Command::new(std::env::current_exe().unwrap())
                    .args([CHILD, "--exact", "--nocapture", "--test-threads=1"])
                    .env(CHILD_ROOT, &root)
                    .env(CHILD_AT, version.to_string())
                    .env(CHILD_MARK, format!("{mark}-{round}"))
                    .env(CHILD_GO, &go)
                    .stdout(std::process::Stdio::piped())
                    .spawn()
                    .expect("a child process")
            })
            .collect();
        std::fs::write(&go, "").unwrap();
        let answers: Vec<String> = children
            .into_iter()
            .map(|child| {
                let output = child.wait_with_output().expect("the child's answer");
                assert!(output.status.success(), "a child failed");
                let stdout = String::from_utf8_lossy(&output.stdout);
                stdout
                    .lines()
                    .find_map(|line| line.split("answer=").nth(1).map(str::to_string))
                    .unwrap_or_else(|| panic!("the child gave no answer: {stdout}"))
            })
            .collect();
        let written = answers.iter().filter(|answer| *answer == "written").count();
        assert_eq!(written, 1, "round {round}: {answers:?}");
        let read = harness.seam.read(&id).expect("the held state");
        assert!(read.version > version, "the version did not move");
        let document = serde_json::to_value(&read.document).expect("the document");
        let mark = document["place"]["mark"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        assert!(mark.ends_with(&format!("-{round}")), "the mark {mark}");
        version = read.version;
    }
}

#[test]
fn s12_a_restart_over_the_state_directory_loses_nothing() {
    let scratch = Scratch::new("restart");
    let root = scratch.path("state/flume");
    let world = World::new();
    let over = |store: Arc<dyn Store>| {
        Engine::new(
            world.resolver.clone(),
            world.terminal.clone(),
            store,
            world.drives.clone(),
            world.history.clone(),
            world.host.clone(),
            world.defaults.clone(),
        )
        .with_fetcher(world.fetcher.clone())
    };
    let engine = over(Arc::new(StateDir::at(&root)));
    let id = World::id("fix", "one");
    launched(&engine.launch(&launch("fix", "one", Some("x")))).expect("the launch");
    engine.settle(Some(&id));
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    over(Arc::new(StateDir::at(&root))).settle(Some(&id));
    let before = over(Arc::new(StateDir::at(&root)))
        .held(&id)
        .expect("the place")
        .state;
    assert!(
        before
            .stages
            .iter()
            .any(|stage| stage.name == "code" && stage.state == StageState::Begun),
        "the code stage works: {:?}",
        before.stages
    );

    world.host.restart();
    world.terminal.forget_all();
    let rebuilt = over(Arc::new(StateDir::at(&root)));
    let after = rebuilt
        .held(&id)
        .expect("the place's held state was lost")
        .state;
    assert_eq!(after, before, "the held state after a restart");
    rebuilt.settle(None);
    let state = over(Arc::new(StateDir::at(&root)))
        .held(&id)
        .and_then(|read| {
            read.state
                .stages
                .into_iter()
                .find(|stage| stage.name == "code")
        })
        .map(|stage| stage.state);
    assert_eq!(
        state,
        Some(StageState::Lost),
        "the code stage after a restart"
    );
}

#[test]
fn no_document_of_deliveries_lies_in_the_state_directory() {
    // No host keeps a document of deliveries: one engine over a scratch
    // state directory records a drop's delivery in the store of its drive, a
    // second engine over the same directory gives the drop's end with its
    // key, and the directory holds no `deliveries.json` and no lock of one
    // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    let scratch = Scratch::new("deliveries");
    let root = scratch.path("state/flume");
    let world = World::new();
    let over = |store: Arc<dyn Store>| {
        Engine::new(
            world.resolver.clone(),
            world.terminal.clone(),
            store,
            world.drives.clone(),
            world.history.clone(),
            world.host.clone(),
            world.defaults.clone(),
        )
        .with_fetcher(world.fetcher.clone())
    };
    let engine = over(Arc::new(StateDir::at(&root)));
    let id = World::id("fix", "one");
    launched(&engine.launch(&launch("fix", "one", Some("x")))).expect("the launch");
    engine.settle(Some(&id));
    let dropped = engine.drop_place(&id, true);
    assert!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    assert!(
        world
            .owing()
            .deliveries
            .keys()
            .any(|key| key.starts_with("fix--one/") && key.ends_with("/over/dropped")),
        "no delivery of the drop in the store of its drive"
    );
    let flume_core::Answer::Status { places, .. } =
        over(Arc::new(StateDir::at(&root))).status(Some(&id))
    else {
        panic!("status was refused");
    };
    let end = places[0]
        .ends
        .iter()
        .find(|end| end.key.to_string() == "over/dropped")
        .expect("the drop's end");
    assert!(
        end.delivery.is_some() && end.pending_for == vec![world_caller()],
        "the drop's end as another engine gives it: {end:?}"
    );
    for name in ["deliveries.json", "deliveries.lock"] {
        assert!(!root.join(name).exists(), "{name} in the state directory");
    }
}

/// The recipient the fakes' world names in its calling command's
/// environment, which a launch that names none takes.
fn world_caller() -> String {
    flume_conformance::engine::world::CALLER.to_string()
}

/// The account `work-1` of the pool `work` spent until `until`.
fn spent_until(until: Seconds) -> HostDocument {
    HostDocument::Account(AccountDocument {
        spent: Some(AccountSpent {
            until,
            words: Some("You've hit your session limit · resets 3pm (UTC)".into()),
            recorded_at: until - 3600,
            unread: false,
            again: false,
            window: None,
        }),
        reading: None,
    })
}

fn work_1() -> HostKey {
    HostKey::Account {
        pool: "work".into(),
        account: "work-1".into(),
    }
}

#[test]
fn two_processes_record_one_account_spent() {
    let harness = Harness::new();
    let one = StateDir::at(harness.scratch.path("state/flume"));
    let two = StateDir::at(harness.scratch.path("state/flume"));
    let Written::Written { version } = one.write_host(&work_1(), None, Some(&spent_until(54_000)))
    else {
        panic!("the first write was refused");
    };
    let read = two.read_host(&work_1()).expect("the account's document");
    assert_eq!(read.version, version);
    assert!(matches!(
        one.write_host(&work_1(), Some(version), Some(&spent_until(55_000))),
        Written::Written { .. }
    ));
    assert_eq!(
        two.write_host(&work_1(), Some(read.version), Some(&spent_until(56_000))),
        Written::Moved,
        "the second process's write at the version both read"
    );
    let again = two.read_host(&work_1()).expect("the account's document");
    assert_eq!(again.document, spent_until(55_000));
    assert!(matches!(
        two.write_host(&work_1(), Some(again.version), Some(&spent_until(56_000))),
        Written::Written { .. }
    ));
    assert_eq!(
        one.read_host(&work_1()).map(|read| read.document),
        Some(spent_until(56_000))
    );
}

#[test]
fn a_spent_time_is_seen_by_another_process_and_kept_from_other_users() {
    use std::os::unix::fs::PermissionsExt;
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    assert!(matches!(
        StateDir::at(&root).write_host(&work_1(), None, Some(&spent_until(54_000))),
        Written::Written { .. }
    ));
    assert_eq!(
        StateDir::at(&root)
            .read_host(&work_1())
            .map(|read| read.document),
        Some(spent_until(54_000))
    );
    let file = root.join("accounts/work/work-1.json");
    let mode = std::fs::metadata(&file)
        .unwrap_or_else(|error| panic!("{}: {error}", file.display()))
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600, "the document's mode");
}

/// A reading of work-1 taken at 14:02 from a fix's code agent: its
/// 5-hour window 42% used resetting at 17:00, and its 7-day window 23.5%
/// with no reset
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
fn a_reading() -> AccountReading {
    AccountReading {
        taken_at: 1_793_887_320,
        agent: "flume:r:fix--one:code:1".into(),
        session: Some("s-1".into()),
        windows: vec![
            UsageWindow {
                name: "five_hour".into(),
                used: 4_200,
                resets_at: Some(1_793_898_000),
            },
            UsageWindow {
                name: "seven_day".into(),
                used: 2_350,
                resets_at: None,
            },
        ],
    }
}

/// An account's reading written beside its spent time in the host's own
/// document of the account, for the host's user alone, and read back whole
/// by a second store.
#[test]
fn an_accounts_reading_beside_its_spent_time() {
    use std::os::unix::fs::PermissionsExt;
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    let HostDocument::Account(spent) = spent_until(1_793_890_800) else {
        unreachable!("an account's document");
    };
    let document = HostDocument::Account(AccountDocument {
        reading: Some(a_reading()),
        ..spent
    });
    assert!(matches!(
        StateDir::at(&root).write_host(&work_1(), None, Some(&document)),
        Written::Written { .. }
    ));
    let file = root.join("accounts/work/work-1.json");
    let text = std::fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    let written: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let held = &written["document"];
    assert_eq!(held["until"], serde_json::json!(1_793_890_800), "{text}");
    assert_eq!(
        held["reading"],
        serde_json::json!({
            "taken_at": "2026-11-05T14:02:00Z",
            "agent": "flume:r:fix--one:code:1",
            "session": "s-1",
            "windows": [
                {"name": "five_hour", "used": 42, "resets_at": "2026-11-05T17:00:00Z"},
                {"name": "seven_day", "used": 23.5},
            ],
        }),
        "{text}"
    );
    let mode = std::fs::metadata(&file)
        .expect("the document")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600, "the document's mode");
    assert_eq!(
        StateDir::at(&root)
            .read_host(&work_1())
            .map(|read| read.document),
        Some(document),
        "a second store's read"
    );
}

/// An account's document that an earlier release wrote, with no reading:
/// read at its version, and written with a reading over it, its spent time
/// kept.
#[test]
fn an_accounts_document_an_earlier_release_wrote() {
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    let file = root.join("accounts/work/work-1.json");
    std::fs::create_dir_all(file.parent().expect("the accounts directory")).expect("made");
    let before = serde_json::json!({
        "version": 3,
        "document": {
            "of": "account",
            "until": 54_000,
            "words": "You've hit your session limit",
            "recorded_at": 47_400,
        },
    });
    std::fs::write(&file, before.to_string()).expect("written");
    let read = StateDir::at(&root)
        .read_host(&work_1())
        .expect("the document");
    assert_eq!(read.version, 3);
    let HostDocument::Account(document) = read.document else {
        panic!("an account's document read as another's");
    };
    assert_eq!(
        document,
        AccountDocument {
            spent: Some(AccountSpent {
                until: 54_000,
                words: Some("You've hit your session limit".into()),
                recorded_at: 47_400,
                unread: false,
                again: false,
                window: None,
            }),
            reading: None,
        }
    );
    let next = HostDocument::Account(AccountDocument {
        reading: Some(a_reading()),
        ..document
    });
    assert!(matches!(
        StateDir::at(&root).write_host(&work_1(), Some(3), Some(&next)),
        Written::Written { .. }
    ));
    let text = std::fs::read_to_string(&file).expect("read");
    let written: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let held = &written["document"];
    for (key, value) in [
        ("until", serde_json::json!(54_000)),
        ("words", serde_json::json!("You've hit your session limit")),
        ("recorded_at", serde_json::json!(47_400)),
    ] {
        assert_eq!(held[key], value, "{key} in {text}");
    }
    assert_eq!(
        held["reading"]["taken_at"],
        serde_json::json!("2026-11-05T14:02:00Z"),
        "{text}"
    );
}

/// The store-profile spec's scenario "An intent's document an earlier
/// release wrote": no key reaches `intents/`, so the file stays as it
/// stood while the store writes and reads the host's other documents
/// (an-upgrade-of-flume-or-sluice-starts-with-no-state,
/// a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
#[test]
fn an_intents_document_an_earlier_release_wrote_is_read_by_nothing() {
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    let file = root.join("intents/0f1e2d.json");
    std::fs::create_dir_all(file.parent().expect("the intents directory")).expect("made");
    let before = br#"{"version":3,"document":{"of":"intent","stream":"work","accounts":{"agent":{"pool":"work","account":"agent-2"},"other":{"pool":"work","account":"other-1"}},"moves":[{"on":"intent","program":"agent","from":"agent-1","to":"agent-2","why":"spent","at":47400}],"gone":null,"last":"agent"}}"#;
    std::fs::write(&file, before).expect("written");
    let watch = HostDocument::Watch(Watched {
        began: 47_400,
        bound: 120,
        by: None,
        ended: None,
    });
    for (key, document) in [(work_1(), spent_until(54_000)), (HostKey::Watch, watch)] {
        assert!(matches!(
            StateDir::at(&root).write_host(&key, None, Some(&document)),
            Written::Written { .. }
        ));
        assert_eq!(
            StateDir::at(&root)
                .read_host(&key)
                .map(|read| read.document),
            Some(document),
            "{key} read back"
        );
    }
    assert_eq!(
        std::fs::read(&file).expect("read"),
        before.to_vec(),
        "the intent's file as it stood"
    );
}

#[test]
fn a_name_reaches_nothing_outside_its_directory() {
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    let key = HostKey::Account {
        pool: "../out".into(),
        account: ".hidden".into(),
    };
    assert!(matches!(
        StateDir::at(&root).write_host(&key, None, Some(&spent_until(54_000))),
        Written::Written { .. }
    ));
    assert!(root.join("accounts/%2E.%2Fout/%2Ehidden.json").is_file());
    assert_eq!(
        StateDir::at(&root)
            .read_host(&key)
            .map(|read| read.document),
        Some(spent_until(54_000))
    );
}

#[test]
fn a_material_is_written_once_for_its_user_alone() {
    // One text written two times is one file, named by its fingerprint and
    // readable by the host's user alone, which gives that fingerprint. One
    // with a secret starts with a random line. One that is not text is
    // refused, neither taken as absent nor written over.
    use flume_core::machine::materials;
    use std::os::unix::fs::PermissionsExt;
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--own");
    let held = sample_held(&id, "/repository");
    assert!(matches!(
        harness.seam.write(&id, None, Some(&held)),
        Written::Written { .. }
    ));
    let words = "the whole text of a question\n";
    let fingerprint = materials::write(&harness.seam, &id, words).expect("written");
    assert_eq!(
        materials::write(&harness.seam, &id, words),
        Ok(fingerprint.clone())
    );
    let path = materials::path_of(&harness.seam, &id, &fingerprint);
    let folder = Path::new(&path).parent().expect("the materials' folder");
    let standing = || -> Vec<String> {
        std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    };
    assert_eq!(standing(), vec![fingerprint.clone()]);
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600, "the material's mode");
    let content = std::fs::read_to_string(&path).unwrap();
    assert_eq!(content, words);
    assert_eq!(materials::fingerprint(&content), fingerprint);

    let state = std::env::temp_dir().display().to_string();
    let host = flume::host::RealHost::new(state, Default::default(), None);
    let hidden = materials::write_hidden(&harness.seam, &id, "s3cret", &host.secret())
        .expect("the secret written");
    let kept = std::fs::read_to_string(materials::path_of(&harness.seam, &id, &hidden)).unwrap();
    let (random, secret) = kept.split_once('\n').expect("a random line");
    assert_eq!(
        (random.len(), secret),
        ("random ".len() + 64, "s3cret"),
        "32 bytes, then the secret"
    );
    assert_eq!(
        materials::read(&harness.seam, &id, &hidden),
        Ok(Some("s3cret".into()))
    );

    std::fs::write(&path, [0xff, 0xfe]).unwrap();
    for refused in [
        materials::read(&harness.seam, &id, &fingerprint).map(|_| ()),
        materials::write(&harness.seam, &id, words).map(|_| ()),
    ] {
        let refused = refused.expect_err("a damaged material is refused");
        assert!(refused.contains(&path), "{refused}");
    }
    assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xfe], "left as it is");
}

#[test]
fn a_file_of_a_places_folder_is_written_whole_for_the_hosts_user_alone() {
    use std::os::unix::fs::PermissionsExt;
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--own");
    let held = sample_held(&id, "/repository");
    assert!(matches!(
        harness.seam.write(&id, None, Some(&held)),
        Written::Written { .. }
    ));
    let folder = harness.seam.folder(&id);
    let path = format!("{folder}/agent/flume%r%fix--own%code%1/own.json");
    assert_eq!(harness.seam.write_file(&id, &path, "{\"a\":1}"), Ok(()));
    assert_eq!(harness.seam.write_file(&id, &path, "{\"a\":2}"), Ok(()));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"a\":2}");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600, "the file's mode");
    let beside: Vec<_> = std::fs::read_dir(Path::new(&path).parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(beside, vec!["own.json"], "nothing left beside it");
    for outside in [
        harness
            .scratch
            .path("elsewhere.json")
            .to_string_lossy()
            .into_owned(),
        format!("{folder}/../escape.json"),
        folder.clone(),
    ] {
        let refused = harness.seam.write_file(&id, &outside, "x").unwrap_err();
        assert!(refused.contains("outside the place's folder"), "{refused}");
    }
    assert!(!harness.scratch.path("elsewhere.json").exists());
    assert!(matches!(
        harness
            .seam
            .write(&id, Some(read_version(&harness, &id)), None),
        Written::Written { .. }
    ));
    assert!(!Path::new(&path).exists(), "the file went with the folder");
}

fn read_version(harness: &Harness, id: &PlaceId) -> u64 {
    harness.seam.read(id).expect("held state").version
}

/// A drive's notes holding one origin, read as of `position`.
fn notes_of(position: u64) -> HostDocument {
    HostDocument::Notes(DriveNotes {
        origins: std::collections::BTreeMap::from([(
            "elaboration:acme/study--cache".into(),
            OriginKept {
                profile: "boom".into(),
                repository: "/r".into(),
                address: None,
                place: PlaceId::new("/r/places/study--cache"),
                source: "repo".into(),
                kind: "study".into(),
                declaration: None,
                name: "cache".into(),
                stem: "cache".into(),
                base: "main".into(),
                priority: 3,
                recipients: vec!["ops".into()],
                intent: None,
                launched_at: 1_796_600_000,
            },
        )]),
        reads: std::collections::BTreeMap::from([(
            "boom".into(),
            NotesRead {
                position: Some(position),
                unread: None,
                read_at: 1_796_641_260,
            },
        )]),
        launches: vec![],
    })
}

/// The design's decision 3: each drive's notes lie in a file of their
/// own under `notes/`, the drive's id escaped as an intent's digest is,
/// written by compare-and-set and read by another process's store
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
#[test]
fn a_drives_notes_lie_in_their_own_file() {
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    for (drive, file) in [("local", "local.json"), ("drv/a", "drv%2Fa.json")] {
        let key = HostKey::Notes {
            drive: drive.into(),
        };
        let Written::Written { version } = harness.seam.write_host(&key, None, Some(&notes_of(0)))
        else {
            panic!("the first write of {drive}'s notes moved");
        };
        assert_eq!(
            harness.seam.write_host(&key, None, Some(&notes_of(1))),
            Written::Moved,
            "a first write over {drive}'s notes"
        );
        assert!(matches!(
            harness
                .seam
                .write_host(&key, Some(version), Some(&notes_of(3720))),
            Written::Written { .. }
        ));
        assert_eq!(
            harness
                .seam
                .write_host(&key, Some(version), Some(&notes_of(1))),
            Written::Moved,
            "a write at {drive}'s notes' earlier version"
        );
        assert_eq!(
            harness.another().read_host(&key).map(|read| read.document),
            Some(notes_of(3720)),
            "{drive}'s notes through another process's store"
        );
        assert!(
            root.join("notes").join(file).is_file(),
            "{drive}'s notes at notes/{file}"
        );
        assert!(
            root.join("notes")
                .join(file.replace(".json", ".lock"))
                .is_file(),
            "{drive}'s lock beside its notes"
        );
    }
    let mut files: Vec<String> = std::fs::read_dir(root.join("notes"))
        .expect("the notes' directory")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".json"))
        .collect();
    files.sort();
    assert_eq!(files, vec!["drv%2Fa.json", "local.json"], "one file each");
}

/// The record of the branch `fix/one` of `repository`, kept at `head`.
fn kept_of(repository: &str, head: &str) -> HostDocument {
    HostDocument::Kept(KeptBranch {
        kind: "fix".into(),
        name: "one".into(),
        place: PlaceId::new(format!("{repository}/places/fix--one")),
        head: Revision::new(head),
        kept_at: 1_796_641_200,
    })
}

/// The design's first decision: each kept branch's record lies in a file
/// of its own under `kept/`, named for its repository and its branch, each
/// escaped as a drive's id is, so one branch name in two repositories is
/// two files, written by compare-and-set, read by another process's store
/// and readable by the host's user alone
/// (one-live-place-for-each-repository-kind-and-name).
#[test]
fn a_kept_branchs_record_lies_in_its_own_file() {
    use std::os::unix::fs::PermissionsExt;
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    for (repository, file) in [
        ("/r/one", "%2Fr%2Fone%3Afix%2Fone.json"),
        ("/r/two", "%2Fr%2Ftwo%3Afix%2Fone.json"),
    ] {
        let key = HostKey::Kept {
            repository: repository.into(),
            branch: "fix/one".into(),
        };
        let Written::Written { version } =
            harness
                .seam
                .write_host(&key, None, Some(&kept_of(repository, "c1")))
        else {
            panic!("the first write of {repository}'s record moved");
        };
        assert_eq!(
            harness
                .seam
                .write_host(&key, None, Some(&kept_of(repository, "c0"))),
            Written::Moved,
            "a first write over {repository}'s record"
        );
        assert!(matches!(
            harness
                .seam
                .write_host(&key, Some(version), Some(&kept_of(repository, "c2"))),
            Written::Written { .. }
        ));
        assert_eq!(
            harness.another().read_host(&key).map(|read| read.document),
            Some(kept_of(repository, "c2")),
            "{repository}'s record through another process's store"
        );
        let path = root.join("kept").join(file);
        assert!(path.is_file(), "{repository}'s record at kept/{file}");
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{repository}'s record's mode");
    }
    let mut files: Vec<String> = std::fs::read_dir(root.join("kept"))
        .expect("the kept records' directory")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".json"))
        .collect();
    files.sort();
    assert_eq!(
        files,
        vec!["%2Fr%2Fone%3Afix%2Fone.json", "%2Fr%2Ftwo%3Afix%2Fone.json"],
        "one file each"
    );
}

/// A drive's live controls with `work` paused by `ctl-pause` at `at` and
/// that control recorded.
fn controls_of(at: Seconds) -> HostDocument {
    HostDocument::Controls(DriveControls {
        streams: std::collections::BTreeMap::from([(
            "work".to_string(),
            StreamMarks {
                paused: Some(ControlMark {
                    control: "ctl-pause".into(),
                    at,
                }),
                draining: None,
            },
        )]),
        done: vec![ControlDone {
            id: "ctl-pause".into(),
            words: "the stream work is paused for the drive's places on this host".into(),
        }],
    })
}

/// The design's fourth decision: each drive's live controls lie in a file
/// of their own under `controls/`, the drive's id escaped as an intent's
/// digest is, written by compare-and-set and read by another process's
/// store, and their JSON names the marks and the records
/// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
#[test]
fn a_drives_controls_lie_in_their_own_file() {
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    for (drive, file) in [("local", "local.json"), ("drv/a", "drv%2Fa.json")] {
        let key = HostKey::Controls {
            drive: drive.into(),
        };
        let Written::Written { version } =
            harness
                .seam
                .write_host(&key, None, Some(&controls_of(1_796_641_200)))
        else {
            panic!("the first write of {drive}'s controls moved");
        };
        assert_eq!(
            harness.seam.write_host(&key, None, Some(&controls_of(1))),
            Written::Moved,
            "a first write over {drive}'s controls"
        );
        assert!(matches!(
            harness
                .seam
                .write_host(&key, Some(version), Some(&controls_of(1_796_641_260))),
            Written::Written { .. }
        ));
        assert_eq!(
            harness
                .seam
                .write_host(&key, Some(version), Some(&controls_of(1))),
            Written::Moved,
            "a write at {drive}'s controls' earlier version"
        );
        assert_eq!(
            harness.another().read_host(&key).map(|read| read.document),
            Some(controls_of(1_796_641_260)),
            "{drive}'s controls through another process's store"
        );
        let path = root.join("controls").join(file);
        assert!(path.is_file(), "{drive}'s controls at controls/{file}");
        let written: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("the file"))
                .expect("its JSON");
        assert_eq!(
            written["document"],
            serde_json::json!({
                "of": "controls",
                "streams": {"work": {"paused": {"control": "ctl-pause", "at": 1_796_641_260}}},
                "done": [{
                    "id": "ctl-pause",
                    "words": "the stream work is paused for the drive's places on this host"
                }]
            }),
            "{drive}'s controls as written"
        );
    }
    let mut files: Vec<String> = std::fs::read_dir(root.join("controls"))
        .expect("the controls' directory")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".json"))
        .collect();
    files.sort();
    assert_eq!(files, vec!["drv%2Fa.json", "local.json"], "one file each");
}
