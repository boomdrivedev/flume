//! The launch owed for notes, over places as their events make them.

use super::*;
use crate::telemetry::tests::{World, REPOSITORY};

const ORIGIN: &str = "elaboration:acme/fix--first";
const ENTRY: u64 = 3712;

/// The notes of `local` owe the launch of `fix--one` for the notes that
/// were sent in `ENTRY`.
fn owe(world: &World) {
    let kept = OriginKept {
        profile: "claims".into(),
        repository: REPOSITORY.into(),
        address: None,
        place: PlaceId::new(flume_fakes::place_location(REPOSITORY, "fix--first")),
        source: "repo".into(),
        kind: "fix".into(),
        declaration: None,
        name: "first".into(),
        stem: "first".into(),
        base: "main".into(),
        priority: 0,
        recipients: vec![],
        intent: None,
        launched_at: world.host.now(),
    };
    let owed = NotesLaunch {
        entry: ENTRY,
        person: "ada".into(),
        at: 3712,
        origin: ORIGIN.into(),
        name: "one".into(),
        notes: vec![],
        refused: None,
    };
    let notes = world.engine().drive_notes(LOCAL_DRIVE);
    let mut notes = notes.unwrap_or_default();
    notes.origins.insert(ORIGIN.into(), kept);
    notes.launches = vec![owed];
    let key = notes_key(LOCAL_DRIVE);
    world.store.put_host(&key, HostDocument::Notes(notes));
}

/// Each launch that the notes hold, as whether it was refused.
fn owed(world: &World) -> Vec<bool> {
    let notes = world.engine().drive_notes(LOCAL_DRIVE).expect("the notes");
    let launches = notes.launches.iter();
    launches.map(|launch| launch.refused.is_some()).collect()
}

fn launches(world: &World) -> usize {
    let events = world.drive.events();
    events
        .iter()
        .filter(|event| event.launch().is_some())
        .count()
}

#[test]
fn a_launch_for_notes_that_was_made_is_not_made_again() {
    let world = World::new();
    let place = world.launch("one");
    owe(&world);
    world.engine().launch_notes(LOCAL_DRIVE, ENTRY, ORIGIN);
    assert_eq!((owed(&world), launches(&world)), (vec![], 1), "it stands");
    // Its launch is found in the drive's store once its place is gone.
    let dropped = world.engine().drop_place(&place, true);
    assert!(dropped.refusal().is_none(), "{dropped:?}");
    world.engine().settle(None);
    assert_eq!(world.store.held(&place), None, "the place is gone");
    owe(&world);
    world.engine().launch_notes(LOCAL_DRIVE, ENTRY, ORIGIN);
    assert_eq!((owed(&world), launches(&world)), (vec![], 1), "it is gone");
}

#[test]
fn a_launch_for_notes_stays_owed_while_a_store_cannot_be_read() {
    let world = World::new();
    world.launch("one");
    owe(&world);
    for store in [world.drive.clone(), world.drives.host()] {
        store.unreadable(Some("the disk is gone"));
        world.engine().launch_notes(LOCAL_DRIVE, ENTRY, ORIGIN);
        store.unreadable(None);
        assert_eq!(owed(&world), [false], "owed, and not refused");
    }
    world.engine().launch_notes(LOCAL_DRIVE, ENTRY, ORIGIN);
    assert_eq!((owed(&world), launches(&world)), (vec![], 1));
}

/// Each published example of an elaboration's start, by a yes, by an intent and
/// by a send, holds the id of its launch, all in one drive.
#[test]
fn an_elaborations_launch_id_is_the_published_one() {
    let pinned = std::env::var_os("FLUME_PUBLISHED_SCHEMAS")
        .expect("FLUME_PUBLISHED_SCHEMAS names the pinned schemas: run this in the devenv shell");
    let file =
        std::path::Path::new(&pinned).join("stores/rollway/v1/ElaborationStarted.schema.json");
    let text = std::fs::read_to_string(&file).expect("the published schema");
    let schema: serde_json::Value = serde_json::from_str(&text).expect("the schema's JSON");
    let drive = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
    let starts = schema["examples"].as_array().expect("the examples");
    let mut acts = vec![];
    for start in starts {
        let cause = &start["cause"];
        let act = cause["type"].as_str().expect("the cause's type");
        let of = match act {
            "yes" => cause["act"].as_str().expect("a yes").to_string(),
            "intent" => cause["intent"].as_str().expect("an intent").to_string(),
            _ => cause["entry"].as_u64().expect("an entry").to_string(),
        };
        let elaboration = start["elaboration"].as_str().expect("an elaboration");
        assert_eq!(
            elaborations_launch_id(drive, elaboration, &format!("{act}:{of}")),
            start["launch"].as_str().expect("a launch"),
            "{act}"
        );
        acts.push(act);
    }
    assert!(
        acts.contains(&"send"),
        "no example starts by a send: {acts:?}"
    );
}
