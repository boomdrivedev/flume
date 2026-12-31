//! A member's move on a question of a place as its events make it.

use super::*;
use crate::telemetry::tests::World;
use crate::Watches;
use std::sync::Arc;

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

/// The place `fix--one`, whose agent stopped short with a question and is kept
/// open for its answer, with its id in the store.
fn asking(world: &World) -> (PlaceId, String) {
    let place = world.launch("one");
    world.engine().settle(None);
    let held = world.store.held(&place).expect("the place");
    let start = held.stages[0].start.as_ref().expect("a start");
    let (identity, secret) = (start.identity.to_string(), &start.secret.0);
    let kind = StopKind::NeedsAnswer;
    let asked = world.engine().needs(&identity, secret, "which way?", kind);
    assert!(asked.refusal().is_none(), "{asked:?}");
    world.engine().settle(None);
    let id = world.engine().store.id_of(&place).expect("its id");
    (place, id)
}

/// A member makes the move `made` on the place's one open question.
fn make(world: &World, id: &str, made: &str) {
    make_with(world, id, made, None);
}

/// A member makes the move `made`, with `words`, on the place's one open
/// question.
fn make_with(world: &World, id: &str, made: &str, words: Option<&str>) {
    let stored = world.drive.place(id).expect("a read").expect("the place");
    let mut open = stored.questions.iter().filter(|of| of.answer.is_none());
    let question = open.next().expect("an open question").id.clone();
    let made = MoveFacts {
        id: MOVE.into(),
        place: id.into(),
        question,
        r#move: made.into(),
        words: words.map(str::to_string),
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

/// A member's `made`, with `words`, on the question of the place that `of`
/// makes, that comes while `hinders` holds in the memory of flume host's run,
/// is not answered and changes nothing; the run of the moves after it, with
/// the memory `after` gives, does it once.
fn waits_for_the_next_run<'a, H>(
    of: fn(&World) -> (PlaceId, String),
    (made, words): (&str, Option<&str>),
    memory: &'a Arc<Watches>,
    hinders: impl FnOnce(&'a Watches, &PlaceId) -> H,
    after: impl FnOnce(H) -> Arc<Watches>,
    says: &str,
) {
    let world = World::new();
    let (place, id) = of(&world);
    make_with(&world, &id, made, words);
    let before = world.store.held(&place);
    let hindered = hinders(memory, &place);
    let engine = world.engine().with_watches(memory.clone());
    let done = engine.answer_moves(LOCAL_DRIVE, None);
    let done = done.expect("the moves are read");
    assert_eq!((done.answered.len(), done.left.len()), (0, 0), "{done:?}");
    let [why] = &done.refused[..] else {
        panic!("one line for the one move: {done:?}");
    };
    assert!(why.contains(MOVE) && why.contains(says), "{why}");
    assert_eq!(world.store.held(&place), before, "the place, {made}");
    let unanswered = world.drive.unanswered().expect("the moves");
    let ids: Vec<&str> = unanswered.iter().map(|made| made.id.as_str()).collect();
    assert_eq!(ids, [MOVE], "the store holds the move with no answer");

    let engine = world.engine().with_watches(after(hindered));
    let done = engine.answer_moves(LOCAL_DRIVE, None);
    let done = done.expect("the moves are read again");
    let answers: Vec<bool> = done.answered.iter().map(|(_, of)| of.done).collect();
    assert_eq!(answers, [true], "{made}: {done:?}");
    let held = world.store.held(&place).expect("the place");
    match words {
        Some(words) => {
            let taken = held.ends[0].answer.as_ref().expect("the answer");
            assert_eq!(taken.words, words, "the member's words");
        }
        None => assert_eq!(held.stages[0].starts, 2, "the retry's start"),
    }
    assert_eq!(answered(&world), [], "answered again");
}

const ANSWER: (&str, Option<&str>) = ("answer", Some("the left one"));

#[test]
fn a_members_words_wait_while_a_retry_that_names_its_question_runs() {
    for (of, made) in [
        (asking as fn(&World) -> _, ANSWER),
        (lost as fn(&World) -> _, ("retry", None)),
    ] {
        let memory = Arc::new(Watches::default());
        waits_for_the_next_run(
            of,
            made,
            &memory,
            |memory, place| memory.retries(place, true).expect("the retry"),
            |retrying| {
                drop(retrying);
                memory.clone()
            },
            "is being taken now",
        );
    }
}

#[test]
fn a_members_words_wait_for_the_next_run_while_flume_host_ends() {
    for (of, made) in [
        (asking as fn(&World) -> _, ANSWER),
        (lost as fn(&World) -> _, ("retry", None)),
    ] {
        waits_for_the_next_run(
            of,
            made,
            &Arc::new(Watches::default()),
            |memory, _| memory.over(),
            |()| Arc::default(),
            "asked to end",
        );
    }
}
