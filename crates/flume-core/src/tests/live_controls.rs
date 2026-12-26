//! A live control of a place as its events make it: done, changing nothing,
//! refused, and not answered while a store cannot be read.

use super::*;
use crate::telemetry::tests::World;

/// The place `fix--one`, with its id in the store.
fn placed(world: &World) -> (PlaceId, String) {
    let place = world.launch("one");
    let id = world.engine().store.id_of(&place).expect("its id");
    (place, id)
}

/// A member asks the control `id` of `act`.
fn ask(world: &World, id: &str, act: ControlActFacts) {
    let asked = ControlFacts {
        id: id.into(),
        act,
        at: "2026-12-11T08:00:00Z".into(),
        answers: vec![],
    };
    let taken = world.drive.commit(&[asked.asked_event()]);
    taken.expect("the store takes the ask");
}

fn reprioritise(place: &str, priority: i64) -> ControlActFacts {
    ControlActFacts::Reprioritise {
        place: place.into(),
        priority,
    }
}

/// Each control that one run answers, with whether it was done and its
/// words.
fn answered(world: &World) -> Vec<(String, bool, String)> {
    let done = world.engine().answer_controls(LOCAL_DRIVE, None);
    let done = done.expect("the controls are read");
    assert_eq!(done.refused, Vec::<String>::new());
    let answers = done.answered.into_iter();
    answers
        .map(|(id, answer)| (id, answer.done, answer.words.unwrap_or_default()))
        .collect()
}

#[test]
fn a_control_reaches_its_place_and_is_answered_once() {
    let world = World::new();
    let (place, id) = placed(&world);
    ask(&world, "ctl-1", reprioritise(&id, 5));
    let first = answered(&world);
    assert_eq!((first[0].0.as_str(), first[0].1), ("ctl-1", true));
    let held = world.store.held(&place).expect("the place");
    assert_eq!(held.priority, 5);
    assert!(held.answered_controls["ctl-1"].done, "the place's answer");
    assert_eq!(answered(&world), [], "answered again");
}

#[test]
fn a_control_that_changes_nothing_is_answered_in_the_run_that_finds_it_so() {
    let world = World::new();
    let (place, id) = placed(&world);
    let before = world.store.versioned(&place).expect("the place").state;
    ask(&world, "ctl-same", reprioritise(&id, before.priority));
    let nowhere = ControlActFacts::Move {
        place: id.clone(),
        stream: "nowhere".into(),
    };
    ask(&world, "ctl-nowhere", nowhere);
    let answers = answered(&world);
    let done: Vec<(&str, bool)> = answers.iter().map(|of| (of.0.as_str(), of.1)).collect();
    assert_eq!(done, [("ctl-same", true), ("ctl-nowhere", false)]);
    assert!(answers[0].2.contains("nothing changed"), "{answers:?}");
    assert!(answers[1].2.contains("nowhere"), "{answers:?}");
    let mut after = world.store.held(&place).expect("the place");
    assert_eq!(std::mem::take(&mut after.answered_controls).len(), 2);
    assert_eq!(after, before, "the place, but for its answers");
}

#[test]
fn a_control_of_a_place_that_is_over_is_answered_not_done() {
    let world = World::new();
    let (place, id) = placed(&world);
    let dropped = world.engine().drop_place(&place, true);
    assert!(dropped.refusal().is_none(), "{dropped:?}");
    world.engine().settle(None);
    ask(&world, "ctl-late", reprioritise(&id, 5));
    let answers = answered(&world);
    assert_eq!(answers.len(), 1);
    assert!(
        !answers[0].1 && answers[0].2.contains("is over"),
        "{answers:?}"
    );
}

#[test]
fn a_control_waits_while_its_place_cannot_be_read() {
    let world = World::new();
    let (_, id) = placed(&world);
    ask(&world, "ctl-1", reprioritise(&id, 5));
    world.drives.host().unreadable(Some("the disk is gone"));
    let done = world.engine().answer_controls(LOCAL_DRIVE, None);
    let done = done.expect("the controls are read");
    assert_eq!((done.answered.len(), done.left.len()), (0, 0), "{done:?}");
    assert!(done.refused[0].contains("the disk is gone"), "{done:?}");
    world.drives.host().unreadable(None);
    assert!(answered(&world)[0].1, "done once the place is read");
}
