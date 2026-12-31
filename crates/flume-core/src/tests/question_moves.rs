//! A member's move on a question of a place as its events make it.

use super::*;
use crate::telemetry::tests::World;

const MOVE: &str = "019ad3b0-1a00-7b11-8c22-3d44e55f6001";

/// The place `fix--one`, whose agent was lost, with its id in the store.
fn lost(world: &World) -> (PlaceId, String) {
    let place = world.launch("one");
    world.engine().settle(None);
    let held = world.store.held(&place).expect("the place");
    let start = held.stages[0].start.as_ref().expect("a start");
    world.terminal.kill(&start.identity);
    world.engine().settle(None);
    let held = world.store.held(&place).expect("the place");
    assert_eq!(held.stages[0].state, StageState::Lost);
    let id = world.engine().store.id_of(&place).expect("its id");
    (place, id)
}

/// A member makes the move `made` on the place's one open question.
fn make(world: &World, id: &str, made: &str) {
    let stored = world.drive.place(id).expect("a read").expect("the place");
    let mut open = stored.questions.iter().filter(|of| of.answer.is_none());
    let question = open.next().expect("an open question").id.clone();
    let made = MoveFacts {
        id: MOVE.into(),
        place: id.into(),
        question,
        r#move: made.into(),
        words: None,
        by: "member-7f3a".into(),
        made_at: "2026-11-30T09:30:00Z".into(),
        answer: None,
        answers: None,
        picked: None,
        said: vec![],
    };
    let taken = world.drive.commit(&[stored.made_event(&made)]);
    taken.expect("the store takes the move");
}

fn answered(world: &World) -> Vec<(String, bool)> {
    let done = world.engine().answer_moves(LOCAL_DRIVE, None);
    let done = done.expect("the moves are read");
    assert_eq!(done.refused, Vec::<String>::new());
    let answers = done.answered.into_iter();
    answers.map(|(id, answer)| (id, answer.done)).collect()
}

#[test]
fn a_members_retry_reaches_its_place_and_is_answered_once() {
    let world = World::new();
    let (place, id) = lost(&world);
    make(&world, &id, "retry");
    assert_eq!(answered(&world), [(MOVE.to_string(), true)]);
    let held = world.store.held(&place).expect("the place");
    assert_eq!(held.stages[0].starts, 2, "the retry's start");
    assert_eq!(held.done_moves, [], "its record goes with the answer");
    assert_eq!(answered(&world), [], "answered again");
}

#[test]
fn a_move_that_work_does_not_take_is_answered_not_done_and_changes_nothing() {
    let world = World::new();
    let (place, id) = lost(&world);
    let before = world.store.held(&place);
    make(&world, &id, "hold");
    assert_eq!(answered(&world), [(MOVE.to_string(), false)]);
    assert_eq!(world.store.held(&place), before);
}

#[test]
fn a_move_waits_while_its_place_cannot_be_read() {
    let world = World::new();
    let (_, id) = lost(&world);
    make(&world, &id, "retry");
    world.drives.host().unreadable(Some("the disk is gone"));
    let done = world.engine().answer_moves(LOCAL_DRIVE, None);
    let done = done.expect("the moves are read");
    assert_eq!((done.answered.len(), done.left.len()), (0, 0), "{done:?}");
    assert!(done.refused[0].contains("the disk is gone"), "{done:?}");
    world.drives.host().unreadable(None);
    assert_eq!(answered(&world), [(MOVE.to_string(), true)]);
}
