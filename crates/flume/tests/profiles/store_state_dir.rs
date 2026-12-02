//! The store profile over the host's state directory: the store seam's
//! scenarios against it over a scratch state directory, a place's own
//! folder and its materials, a folder that goes with its place, S12 with
//! the store the engine's beside flume's store, and a document of a place
//! written before flume's store held places.

use crate::common::*;
use flume::profiles::store::state_dir::StateDir;
use flume_conformance::engine::world::{launch, launched, World};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::store::{self, StoreHarness};
use flume_core::Engine;
use flume_seams::*;
use std::path::Path;
use std::sync::Arc;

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

    fn record_made(&self, place: &str, line: &str) {
        use std::io::Write;
        let folder = Path::new(&self.seam.folder(place)).to_path_buf();
        std::fs::create_dir_all(&folder).expect("the place's folder");
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join(MADE))
            .expect("made.jsonl");
        writeln!(file, "{line}").expect("a line of made.jsonl");
    }
}

#[test]
fn the_store_profile_passes_the_store_scenarios() {
    pass_all("store", &store::scenarios(), Harness::new);
}

/// A place's id in flume's store.
const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

#[test]
fn a_removed_place_leaves_nothing_in_the_state_directory() {
    // The place's folder, its materials and its files go at its
    // removal from flume's store, and the state folder keeps no document of
    // a place.
    let harness = Harness::new();
    let digest = harness
        .seam
        .write_material(PLACE, b"{\"brief\":\"one\"}")
        .expect("the material");
    let folder = harness.seam.folder(PLACE);
    assert_eq!(folder, harness.seam.places().join(PLACE).to_string_lossy());
    assert!(Path::new(&folder).join("materials").join(&digest).is_file());
    std::fs::write(Path::new(&folder).join("mark"), "").unwrap();
    assert_eq!(harness.seam.remove(PLACE), Ok(()));
    let left: Vec<String> = std::fs::read_dir(harness.seam.places())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(left.is_empty(), "the state directory keeps {left:?}");
    assert_eq!(harness.seam.material(PLACE, &digest), None);
    assert_eq!(harness.seam.remove(PLACE), Ok(()), "a removal again");
}

#[test]
fn a_material_is_its_bytes_named_by_their_digest_for_the_hosts_user_alone() {
    // Written beside and renamed over, its folder and its
    // file the host's user's alone, and read back only where its bytes give
    // its digest.
    use std::os::unix::fs::PermissionsExt;
    let harness = Harness::new();
    let bytes = b"the brief of fix--one";
    let digest = harness.seam.write_material(PLACE, bytes).expect("written");
    assert_eq!(digest, digest_of(bytes));
    assert_eq!(
        harness.seam.write_material(PLACE, bytes),
        Ok(digest.clone()),
        "written again"
    );
    assert_eq!(harness.seam.material(PLACE, &digest), Some(bytes.to_vec()));
    let folder = Path::new(&harness.seam.folder(PLACE)).to_path_buf();
    let file = folder.join("materials").join(&digest);
    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&folder), 0o700, "the place's folder's mode");
    assert_eq!(mode(&file), 0o600, "the material's mode");
    let beside: Vec<_> = std::fs::read_dir(folder.join("materials"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(
        beside,
        vec![std::ffi::OsString::from(&digest)],
        "nothing left beside it"
    );
    let documents: Vec<_> = std::fs::read_dir(harness.scratch.path("state/flume/places"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
        .collect();
    assert!(
        documents.is_empty(),
        "places/ holds a document: {documents:?}"
    );
    std::fs::write(&file, b"changed since").unwrap();
    assert_eq!(
        harness.seam.material(PLACE, &digest),
        None,
        "bytes that do not give their digest"
    );
    assert_eq!(harness.seam.material(PLACE, "../../etc"), None);
    assert_eq!(
        harness
            .seam
            .material("4bf92f3577b34da6a3ce929d0e0e4736", &digest),
        None
    );
}

#[test]
fn a_document_from_before_reads_as_no_place() {
    // held-state, store-profile: a document of a place a release before
    // flume's store held places wrote, `places/<flat>.json`, gives no
    // place, and nothing reads or writes it.
    let scratch = Scratch::new("before");
    let root = scratch.path("state/flume");
    let places = root.join("places");
    std::fs::create_dir_all(&places).unwrap();
    let document = places.join("repository%places%fix--before.json");
    let text =
        r#"{"version": 7, "state": {"place": {"location": "/repository/places/fix--before"}}}"#;
    std::fs::write(&document, text).unwrap();
    let world = World::new();
    let engine = Engine::new(
        world.resolver.clone(),
        world.terminal.clone(),
        Arc::new(StateDir::at(&root)),
        world.drive.clone(),
        world.history.clone(),
        world.host.clone(),
        world.defaults.clone(),
    )
    .with_effects(std::sync::Arc::new(
        flume_conformance::engine::world::AtOnce,
    ));
    // A place of flume's store beside the document.
    let answer = engine.launch(&launch("fix", "one", Some("x")));
    assert!(answer.refusal().is_none(), "the launch: {answer:?}");
    let flume_core::Answer::Status { places: listed, .. } = engine.status(None) else {
        panic!("status was refused");
    };
    let listed: Vec<String> = listed.iter().map(|status| status.place.0.clone()).collect();
    assert_eq!(
        listed,
        vec![World::id("fix", "one").0],
        "the places status gives: the store's alone"
    );
    let named = PlaceId::new("/repository/places/fix--before");
    assert!(engine.held(&named).is_none());
    assert!(engine.status(Some(&named)).refusal().is_some());
    engine.settle(None);
    assert_eq!(
        std::fs::read_to_string(&document).unwrap(),
        text,
        "the document as written"
    );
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
            world.drive.clone(),
            world.history.clone(),
            world.host.clone(),
            world.defaults.clone(),
        )
        .with_effects(std::sync::Arc::new(
            flume_conformance::engine::world::AtOnce,
        ))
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
        .expect("the place");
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
    let after = rebuilt.held(&id).expect("the place's held state was lost");
    assert_eq!(after, before, "the held state after a restart");
    assert!(after.place.materials.is_read(), "its materials read again");
    rebuilt.settle(None);
    let state = over(Arc::new(StateDir::at(&root)))
        .held(&id)
        .and_then(|read| read.stages.into_iter().find(|stage| stage.name == "code"))
        .map(|stage| stage.state);
    assert_eq!(
        state,
        Some(StageState::Lost),
        "the code stage after a restart"
    );
}

#[test]
fn the_hosts_deliveries_are_seen_by_another_process() {
    // C.7; weir 112: the store-profile spec's "Seen by another process":
    // one engine over a scratch state directory records an end's
    // delivery, a second engine over the same directory reads it as
    // written, and `deliveries.json` is readable by the host's user alone.
    use flume_core::deliveries::{owing, read};
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new("deliveries");
    let root = scratch.path("state/flume");
    let world = World::new();
    let over = |store: Arc<dyn Store>| {
        Engine::new(
            world.resolver.clone(),
            world.terminal.clone(),
            store,
            world.drive.clone(),
            world.history.clone(),
            world.host.clone(),
            world.defaults.clone(),
        )
        .with_effects(std::sync::Arc::new(
            flume_conformance::engine::world::AtOnce,
        ))
    };
    let one = StateDir::at(&root);
    let engine = over(Arc::new(StateDir::at(&root)));
    let id = World::id("fix", "one");
    launched(&engine.launch(&launch("fix", "one", Some("x")))).expect("the launch");
    engine.settle(Some(&id));
    let dropped = engine.drop_place(&id, true);
    assert!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    let (version, written) = read(&one).expect("the deliveries read");
    let recorded = owing(&written, world.host.now());
    assert!(
        recorded
            .deliveries
            .keys()
            .any(|key| key.starts_with("fix--one/") && key.ends_with("/over/dropped")),
        "no delivery of the drop recorded: {recorded:?}"
    );
    let two = StateDir::at(&root);
    assert_eq!(
        read(&two).expect("the deliveries read again"),
        (version, written),
        "the deliveries another process reads"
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
    let file = root.join("deliveries.json");
    let mode = std::fs::metadata(&file)
        .unwrap_or_else(|error| panic!("{}: {error}", file.display()))
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600, "the deliveries' mode");
}

/// The recipient the fakes' world names in its calling command's
/// environment, which a launch that names none takes (7).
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
    let intent = HostKey::Intent {
        digest: "0f1e2d".into(),
    };
    assert!(matches!(
        StateDir::at(&root).write_host(&intent, None, Some(&two_programs())),
        Written::Written { .. }
    ));
    assert!(root.join("intents/0f1e2d.json").is_file());
}

/// A reading of work-1 taken at 14:02 from a fix's code agent: its
/// 5-hour window 42% used resetting at 17:00, and its 7-day window 23.5%
/// with no reset (184, C.7).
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

/// The store-profile spec's scenario "A reading beside a spent time"
/// (153, 184, C.7).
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

/// The store-profile spec's scenario "An account's document an earlier
/// release wrote" (153).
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

/// An intent's affinity holding an account for `agent` and one for
/// `other` (147).
fn two_programs() -> HostDocument {
    let kept = |account: &str| AffinityAccount {
        pool: "work".into(),
        account: account.into(),
    };
    HostDocument::Intent(Affinity {
        stream: "work".into(),
        accounts: [("agent", "agent-1"), ("other", "other-1")]
            .into_iter()
            .map(|(program, account)| (program.to_string(), kept(account)))
            .collect(),
        moves: vec![],
        gone: None,
        pool: None,
        account: None,
    })
}

#[test]
fn an_intents_document_an_earlier_release_wrote() {
    let harness = Harness::new();
    let root = harness.scratch.path("state/flume");
    let file = root.join("intents/0f1e2d.json");
    std::fs::create_dir_all(file.parent().expect("the intents directory")).expect("made");
    let before = serde_json::json!({
        "version": 3,
        "document": {
            "of": "intent",
            "stream": "work",
            "pool": "work",
            "account": "work-2",
            "moves": [{
                "on": "intent",
                "from": "work-1",
                "to": "work-2",
                "why": "spent",
                "at": 47_400,
            }],
            "gone": null,
        },
    });
    std::fs::write(&file, before.to_string()).expect("written");
    let intent = HostKey::Intent {
        digest: "0f1e2d".into(),
    };
    let read = StateDir::at(&root)
        .read_host(&intent)
        .expect("the document");
    assert_eq!(read.version, 3);
    let HostDocument::Intent(affinity) = read.document else {
        panic!("an intent's document read as an account's");
    };
    assert_eq!(affinity.pool.as_deref(), Some("work"));
    assert_eq!(affinity.account.as_deref(), Some("work-2"));
    assert!(affinity.accounts.is_empty());
    assert_eq!(affinity.moves[0].on, MoveOn::Intent { program: None });
    assert!(matches!(
        StateDir::at(&root).write_host(&intent, Some(3), Some(&two_programs())),
        Written::Written { .. }
    ));
    let text = std::fs::read_to_string(&file).expect("read");
    let written: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let document = &written["document"];
    assert!(document["accounts"]["agent"].is_object(), "{text}");
    assert!(document["accounts"]["other"].is_object(), "{text}");
    assert!(
        document.get("pool").is_none() && document.get("account").is_none(),
        "{text}"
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
fn a_file_of_a_places_folder_is_written_whole_for_the_hosts_user_alone() {
    use std::os::unix::fs::PermissionsExt;
    let harness = Harness::new();
    let id = PLACE;
    let folder = harness.seam.folder(id);
    let path = format!("{folder}/agent/flume%r%fix--own%code%1/own.json");
    assert_eq!(harness.seam.write_file(id, &path, "{\"a\":1}"), Ok(()));
    assert_eq!(harness.seam.write_file(id, &path, "{\"a\":2}"), Ok(()));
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
        let refused = harness.seam.write_file(id, &outside, "x").unwrap_err();
        assert!(refused.contains("outside the place's folder"), "{refused}");
    }
    assert!(!harness.scratch.path("elsewhere.json").exists());
    assert_eq!(harness.seam.remove(id), Ok(()));
    assert!(!Path::new(&path).exists(), "the file went with the folder");
}
