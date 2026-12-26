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
