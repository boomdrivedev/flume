//! The store profile over the host's state directory: the store seam's
//! scenarios against it over a scratch state directory, and a restart while a
//! code stage works, which loses nothing, with the store the engine's
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).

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

    fn record_made(&self, place: &PlaceId, line: &str) {
        use std::io::Write;
        let folder = self.seam.folder(place);
        std::fs::create_dir_all(&folder).expect("the place's folder");
        let path = Path::new(&folder).join(MADE);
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

/// The names of what lies in the state directory's `places/`, in order.
fn standing(store: &StateDir) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(store.places())
        .expect("the places' directory")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_removed_place_leaves_nothing_in_the_state_directory() {
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--gone");
    let other = PlaceId::new("/repository/places/fix--gone-not");
    for place in [&id, &other] {
        let folder = harness.seam.folder(place);
        for file in ["mark", "ran/one/exit.json"] {
            let path = format!("{folder}/{file}");
            assert_eq!(harness.seam.write_file(place, &path, "x"), Ok(()));
        }
    }
    harness.record_made(&id, "{}");
    harness.seam.remove(&id);
    assert_eq!(standing(&harness.seam), ["repository%places%fix--gone-not"]);
    let kept = format!("{}/ran/one/exit.json", harness.seam.folder(&other));
    assert_eq!(harness.seam.read_file(&other, &kept), Some("x".into()));
    // A place removed already, and one never made, remove nothing.
    harness.seam.remove(&id);
    harness
        .seam
        .remove(&PlaceId::new("/repository/places/fix--never"));
    harness.seam.remove(&other);
    assert_eq!(standing(&harness.seam), Vec::<String>::new());
}

#[test]
fn a_removal_reaches_nothing_but_the_places_own_folder() {
    let harness = Harness::new();
    let id = PlaceId::new("/repository/places/fix--stands");
    let file = format!("{}/mark", harness.seam.folder(&id));
    assert_eq!(harness.seam.write_file(&id, &file, "x"), Ok(()));
    let of_flume = harness.scratch.path("state/flume/host.json");
    std::fs::write(&of_flume, "x").expect("a file of flume's state");
    let beside = harness.scratch.path("beside");
    std::fs::create_dir_all(&beside).expect("a folder beside the store");
    std::fs::write(beside.join("mark"), "x").expect("its file");
    for outside in [
        "",
        "/",
        ".",
        "/.",
        "..",
        "/..",
        "../..",
        "/../../../beside",
        "../../beside",
    ] {
        harness.seam.remove(&PlaceId::new(outside));
        assert!(
            Path::new(&file).is_file(),
            "`{outside}` took a place's file"
        );
        assert!(
            of_flume.is_file(),
            "`{outside}` took a file of flume's state"
        );
        assert!(
            beside.join("mark").is_file(),
            "`{outside}` reached outside the store"
        );
    }
    // A link in the stead of a place's folder goes, and what it leads to
    // stays.
    let linked = PlaceId::new("/repository/places/fix--linked");
    std::os::unix::fs::symlink(&beside, harness.seam.folder(&linked)).expect("the link");
    harness.seam.remove(&linked);
    assert_eq!(standing(&harness.seam), ["repository%places%fix--stands"]);
    assert!(beside.join("mark").is_file(), "the link was followed");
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
    harness.seam.remove(&id);
    assert!(!Path::new(&path).exists(), "the file went with the folder");
}
