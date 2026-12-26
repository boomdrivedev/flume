//! The answers of a member's move and of a live control, over the queues that
//! flume host gives the places of a drive. While a place stands, its queue
//! alone writes them, so with the queues shut and the store open none is
//! written. Once the host let the place go, no queue has a turn of it, and
//! the answer goes beside
//! (flume-host-decides-each-places-events-in-turn).

use super::act_limits::Queued;
use flume_conformance::engine::world::{launch, launched, World};
use flume_core::{ControlsDone, MovesDone};
use flume_seams::*;
use weir_resident::kit::{self, Setup};

const PRIORITY_CHANGED: &str = "v10.PlacePriorityChanged";
const MOVE_ANSWERED: &str = "v1.MoveAnswered";
const CONTROL_ANSWERED: &str = "v1.LiveControlAnswered";

/// One run of the moves and of the controls.
async fn answers(queued: &Queued) -> (MovesDone, ControlsDone) {
    let run = queued.core(|_, engine| {
        let moves = engine().answer_moves(LOCAL_DRIVE, None);
        let controls = engine().answer_controls(LOCAL_DRIVE, None);
        (moves.expect("the moves"), controls.expect("the controls"))
    });
    run.await
}

/// A member's `hold`, the move numbered `n`, on the one question of `place`,
/// and a reprioritise `control` of it.
async fn ask(queued: &Queued, place: &str, n: u8, control: &str) {
    let drive = queued.drive.clone();
    let (place, control) = (place.to_string(), control.to_string());
    let asked = queued.core(move |_, _| {
        let stored = drive.place(&place).expect("a read").expect("the place");
        let made = MoveFacts {
            id: format!("019ad3b0-1a00-7b11-8c22-3d44e55f60{n:02x}"),
            place: place.clone(),
            question: stored.questions.first().expect("a question").id.clone(),
            r#move: "hold".into(),
            words: None,
            by: "member-7f3a".into(),
            made_at: "2026-11-30T09:30:00Z".into(),
            answer: None,
        };
        let control = ControlFacts {
            id: control,
            act: ControlActFacts::Reprioritise { place, priority: 5 },
            at: "2026-12-11T08:00:00Z".into(),
            answers: vec![],
        };
        let events = [stored.made_event(&made), control.asked_event()];
        drive.commit(&events).expect("the store takes both");
    });
    asked.await
}

/// The names of the place's events, in order.
async fn names(queued: &Queued, place: &str) -> Vec<String> {
    let (drive, place) = (queued.drive.clone(), place.to_string());
    let read = queued.core(move |_, _| {
        let events = drive.events_of(&place).expect("the events");
        events
            .iter()
            .map(|event| event.name().to_string())
            .collect()
    });
    read.await
}

#[test]
fn a_standing_places_queue_answers_its_moves_and_controls_and_none_does_once_it_is_let_go() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let place = queued.core(|of, engine| {
            let id = World::id("fix", "one");
            launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            engine().settle(Some(&id));
            of.terminal.kill(&World::identity("fix", "one", "code", 1));
            engine().settle(Some(&id));
            let places = engine().places_of_drive(LOCAL_DRIVE).expect("the places");
            places.into_iter().next().expect("the place")
        });
        let place = place.await;
        ask(&queued, &place, 1, "ctl-1").await;
        let before = names(&queued, &place).await;

        // The store is open, and no queue is.
        queued.queues.shut(LOCAL_DRIVE).await;
        let (moves, controls) = answers(&queued).await;
        assert_eq!((moves.answered.len(), controls.answered.len()), (0, 0));
        for refused in [moves.refused, controls.refused] {
            assert!(
                refused.len() == 1 && refused[0].contains("is not open"),
                "{refused:?}"
            );
        }
        assert_eq!(names(&queued, &place).await, before, "written beside");

        queued.open_queues().await;
        let (moves, controls) = answers(&queued).await;
        assert_eq!(moves.refused, Vec::<String>::new());
        assert_eq!(controls.refused, Vec::<String>::new());
        assert!(!moves.answered[0].1.done && controls.answered[0].1.done);
        let after = names(&queued, &place).await;
        assert_eq!(
            after[before.len()..],
            [MOVE_ANSWERED, PRIORITY_CHANGED, CONTROL_ANSWERED],
            "the events of the two answers"
        );
        let (moves, controls) = answers(&queued).await;
        assert_eq!((moves.answered.len(), controls.answered.len()), (0, 0));

        // The host lets the place go, and no queue is open.
        let dropped = queued.core(|_, engine| {
            let dropped = engine().drop_place(&World::id("fix", "one"), true);
            assert!(dropped.refusal().is_none(), "{dropped:?}");
            engine().settle(None);
            engine().inbox("caller", None, true);
            engine().settle(None);
            engine().places_of_drive(LOCAL_DRIVE).expect("the places")
        });
        assert_eq!(dropped.await, Vec::<String>::new(), "the places");
        ask(&queued, &place, 2, "ctl-2").await;
        queued.queues.shut(LOCAL_DRIVE).await;
        let (moves, controls) = answers(&queued).await;
        assert!(!moves.answered[0].1.done, "{moves:?}");
        assert!(!controls.answered[0].1.done, "{controls:?}");
        queued.shut().await;
    });
}
