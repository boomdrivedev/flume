//! An event that the cloud orders before a decision's own events, over the
//! fakes: the act that the decision began was done by then, so the event
//! changes no act that was done, and repeats none
//! (every-act-of-flume-is-safe-to-repeat,
//! flume-host-does-a-members-move-once-while-its-question-takes-it). Each
//! scenario cites the clauses of the drop and of the moves it holds.

use super::question_moves::{asking_key, fix_asking};
use super::world::World;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![Scenario {
        name: "cloud order: an_event_of_the_clouds_before_a_sync_repeats_no_act: a member's move that the cloud orders before a drop's own events leaves the place dropped, is answered not done, and closes no agent again",
        cites: &["52", "63", "77"],
        run: an_event_of_the_clouds_before_a_sync_repeats_no_act,
    }]
}

/// The id of the member's move.
const MOVE: &str = "019ad3b0-1a00-7b11-8c22-3d44e55f6001";

/// The one place that the world's store holds.
fn stored(world: &World) -> Result<PlaceFacts, String> {
    let mut places = world.drive.places()?;
    ensure_eq!(places.len(), 1, "the places of the store");
    Ok(places.remove(0))
}

/// The numbers of the store's settled events that are named `name`.
fn numbers(world: &World, name: &str) -> Vec<u64> {
    world
        .drive
        .numbered()
        .into_iter()
        .filter(|(_, event)| event.name() == name)
        .map(|(number, _)| number)
        .collect()
}

/// How many agents were closed, and how many worktrees were removed.
fn acts(world: &World) -> (usize, usize) {
    (
        world.terminal.log.count("close"),
        world.place.log.count("remove"),
    )
}

/// A settle of every place and a run of the moves, each by a core built
/// afresh, as flume host's next looks do them.
fn look_again(world: &World) -> Outcome {
    world.engine().settle(None);
    let done = world.engine().answer_moves(LOCAL_DRIVE, None)?;
    ensure!(
        done.refused.is_empty(),
        "the store refused: {:?}",
        done.refused
    );
    world.engine().settle(None);
    Ok(())
}

/// The place reads dropped, its end written once, and the member's move is
/// answered once as not taken, since the place's work is over.
fn dropped_and_answered(world: &World) -> Outcome {
    let place = stored(world)?;
    ensure_eq!(
        place.ended.map(|ended| ended.outcome),
        Some("dropped".to_string()),
        "the place's end"
    );
    let answer = place
        .moves
        .into_iter()
        .find(|made| made.id == MOVE)
        .and_then(|made| made.answer)
        .ok_or("the store holds no answer of the move")?;
    ensure!(!answer.done, "the move was done: {answer:?}");
    let words = answer.words.unwrap_or_default();
    ensure!(
        words.contains("is over"),
        "the answer does not say that the work is over: {words}"
    );
    ensure_eq!(
        (
            numbers(world, "v10.PlaceEnded").len(),
            numbers(world, "v1.MoveAnswered").len()
        ),
        (1, 1),
        "the ends and the answers written"
    );
    Ok(())
}

fn an_event_of_the_clouds_before_a_sync_repeats_no_act(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let before = stored(&world)?;
    let key = asking_key().to_string();
    let asked = before
        .questions
        .iter()
        .find(|question| question.key == key)
        .ok_or_else(|| format!("the store holds no question {key}"))?;
    let (closed, removed) = acts(&world);

    // The drop is decided and its acts are done. Its events are in the
    // host's own copy, and the cloud has none of them.
    world.drive.hold_settling();
    let answer = world.engine.drop_place(&id, false);
    ensure!(answer.refusal().is_none(), "the drop: {answer:?}");
    ensure!(
        world
            .drive
            .unsettled()
            .iter()
            .any(|event| event.name() == "v10.PlaceEnded"),
        "the drop's end is settled already"
    );
    let done = acts(&world);
    ensure_eq!(done.0, closed + 1, "the agents that the drop closed");
    ensure!(done.1 <= removed + 1, "the drop removed two worktrees");

    // The cloud took a member's retry first, so it stands before the end.
    let made = before.made_event(&MoveFacts {
        id: MOVE.into(),
        place: before.id.clone(),
        question: asked.id.clone(),
        r#move: "retry".into(),
        words: None,
        by: "member-7f3a".into(),
        made_at: "2026-11-30T09:30:00Z".into(),
        answer: None,
        answers: None,
        picked: None,
        said: vec![],
    });
    world.drive.commit_as_another_host(&[made]);
    world.drive.settle();
    let (moves, ends) = (
        numbers(&world, "v1.MoveMade"),
        numbers(&world, "v10.PlaceEnded"),
    );
    ensure!(
        moves.len() == 1 && ends.len() == 1 && moves[0] < ends[0],
        "the move is not ordered before the end: {moves:?} and {ends:?}"
    );

    look_again(&world)?;
    dropped_and_answered(&world)?;
    let looked = acts(&world);
    ensure_eq!(looked.0, closed + 1, "the agents closed after the sync");
    ensure!(looked.1 <= removed + 1, "a worktree was removed again");

    // A flume host that starts again reads the same order, and does nothing.
    world.restart();
    look_again(&world)?;
    dropped_and_answered(&world)?;
    ensure_eq!(acts(&world), looked, "the acts done after a restart");
    Ok(())
}
