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
/// and a reprioritise `control` of it: their events.
async fn ask(queued: &Queued, place: &str, n: u8, control: &str) -> Vec<Event> {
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
            answers: None,
            picked: None,
            said: vec![],
        };
        let control = ControlFacts {
            id: control,
            act: ControlActFacts::Reprioritise { place, priority: 5 },
            at: "2026-12-11T08:00:00Z".into(),
            answers: vec![],
        };
        let events = vec![stored.made_event(&made), control.asked_event()];
        drive.commit(&events).expect("the store takes both");
        events
    });
    asked.await
}

/// The place's events, in order.
async fn events(queued: &Queued, place: &str) -> Vec<Event> {
    let (drive, place) = (queued.drive.clone(), place.to_string());
    let read = queued.core(move |_, _| drive.events_of(&place).expect("the events"));
    read.await
}

/// Their names.
async fn names(queued: &Queued, place: &str) -> Vec<String> {
    let events = events(queued, place).await;
    events
        .iter()
        .map(|event| event.name().to_string())
        .collect()
}

/// The host's store takes `events` of another host's, as the drive's sync
/// brings them.
async fn bring(queued: &Queued, events: Vec<Event>) {
    let drive = queued.drive.clone();
    let brought = queued.core(move |_, _| drive.commit(&events).expect("the store takes them"));
    brought.await;
}

/// The one place of the host, by its id in the stores: a fix whose agent was
/// lost, so that it asks a question.
async fn lost(queued: &Queued) -> String {
    let place = queued.core(|of, engine| {
        let id = World::id("fix", "one");
        launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
        engine().settle(Some(&id));
        of.terminal.kill(&World::identity("fix", "one", "code", 1));
        engine().settle(Some(&id));
        let places = engine().places_of_drive(LOCAL_DRIVE).expect("the places");
        places.into_iter().next().expect("the place")
    });
    place.await
}

/// The host drops its place, and lets it go once its ends are confirmed.
async fn let_go(queued: &Queued) {
    let left = queued.core(|_, engine| {
        let dropped = engine().drop_place(&World::id("fix", "one"), true);
        assert!(dropped.refusal().is_none(), "{dropped:?}");
        engine().settle(None);
        engine().inbox("caller", None, true);
        engine().settle(None);
        engine().places_of_drive(LOCAL_DRIVE).expect("the places")
    });
    assert_eq!(left.await, Vec::<String>::new(), "the places");
}

#[test]
fn a_standing_places_queue_answers_its_moves_and_controls_and_none_does_once_it_is_let_go() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let place = lost(&queued).await;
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
        let_go(&queued).await;
        ask(&queued, &place, 2, "ctl-2").await;
        queued.queues.shut(LOCAL_DRIVE).await;
        let (moves, controls) = answers(&queued).await;
        assert!(!moves.answered[0].1.done, "{moves:?}");
        assert!(!controls.answered[0].1.done, "{controls:?}");
        queued.shut().await;
    });
}

/// question-moves' and live-controls' "An ended place of another host". Each
/// host has its own store of the drive and of the host, and its own queues.
#[test]
fn an_ended_place_of_two_hosts_gets_one_answer_from_the_host_that_registered_it() {
    kit::run(Setup::default(), |kit| async move {
        let first = Queued::open_as(kit.clone(), "first").await;
        let second = Queued::open_as(kit, "second").await;
        let place = lost(&first).await;
        let_go(&first).await;
        let mut ended = events(&first, &place).await;
        ended.extend(ask(&first, &place, 1, "ctl-1").await);
        bring(&second, ended).await;
        let before = events(&first, &place).await;
        assert_eq!(events(&second, &place).await, before, "what was brought");

        for _ in 0..2 {
            let (moves, controls) = answers(&second).await;
            assert_eq!((moves.left.len(), controls.left.len()), (1, 1));
            assert_eq!((moves.answered.len(), controls.answered.len()), (0, 0));
        }
        assert_eq!(events(&second, &place).await, before, "the second host's");

        let (moves, controls) = answers(&first).await;
        assert!(!moves.answered[0].1.done, "{moves:?}");
        assert!(!controls.answered[0].1.done, "{controls:?}");
        let (moves, controls) = answers(&first).await;
        assert_eq!((moves, controls), Default::default(), "answered again");
        let after = events(&first, &place).await;
        let answered = after[before.len()..].to_vec();
        let names: Vec<&str> = answered.iter().map(Event::name).collect();
        assert_eq!(names, [MOVE_ANSWERED, CONTROL_ANSWERED], "the answers");

        // The answers reach the second host, and nothing is left there.
        bring(&second, answered).await;
        assert_eq!(answers(&second).await, Default::default());
        assert_eq!(events(&second, &place).await, after, "the second host's");
        first.shut().await;
        second.shut().await;
    });
}
