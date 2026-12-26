//! What a place's caller hears of an agent that lives and is silent past its
//! stage's time
//! (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
//! a-stuck-stage-ends-short-in-flumes-words-with-one-notice).
//!
//! The settle that reads the stage stuck ends it short in the same settle,
//! so the caller hears of it by that end, and `StageStuck` is written where
//! the store does not take the end alone.

use crate::real_stores::RealStores;
use flume_conformance::engine::world::{launch, launched, World};
use flume_core::{Engine, QUIET_LIMIT};
use flume_seams::{DriveStore, Event, PlaceId, StageState};
use weir_resident::kit::{self, Setup};

/// The events of the one place of `events`' store by their names, and the
/// keys of its deliveries.
fn told(events: &[Event]) -> (Vec<&'static str>, Vec<String>) {
    let names = events.iter().map(Event::name).collect();
    let keys = events.iter().filter_map(|event| match event {
        Event::Delivery(of) => Some(of.key.to_string()),
        _ => None,
    });
    (names, keys.collect())
}

/// The change `one` for `ops`, its first stage's agent begun, then quiet with
/// `commits` commits and nothing delivered until its stage's time is over.
/// Each settle is an engine's that `engine` gives.
fn quiet_past_its_time(world: &World, engine: &dyn Fn() -> Engine, commits: usize) -> PlaceId {
    let mut given = launch("change", "one", Some("x"));
    given.recipients = vec!["ops".into()];
    launched(&engine().launch(&given)).expect("the launch");
    let id = World::id("change", "one");
    engine().settle(Some(&id));
    for _ in 0..commits {
        world.commit("change/one", &["notes.md"]);
    }
    world.agent.no_send_back();
    engine().settle(Some(&id));
    assert_eq!(state(&engine(), &id), StageState::Begun, "before its time");
    world.host.advance(QUIET_LIMIT);
    engine().settle(Some(&id));
    id
}

fn state(engine: &Engine, id: &PlaceId) -> StageState {
    engine.held(id).expect("the place").state.stages[0].state
}

/// Over the stores that flume host opens: the caller of a place whose agent
/// is stuck is told so once, by the stage's end, whose reason names the
/// silence. No `StageStuck` is written beside that end.
fn the_caller_hears_of_it(commits: usize) {
    kit::run(Setup::default(), move |kit| async move {
        let real = RealStores::open(&kit).await;
        let (names, keys, state) = kit
            .tasks()
            .core(move |_| {
                let id = quiet_past_its_time(&real.world, &|| real.engine(), commits);
                let store = real.engine().places_of_drive(flume_seams::LOCAL_DRIVE);
                let place = store.expect("the places").remove(0);
                let events = real.drive.events_of(&place).expect("the events");
                let deliveries = real.drive.deliveries(0).expect("the deliveries");
                let keys: Vec<String> = deliveries
                    .events
                    .into_iter()
                    .filter_map(|of| match of.event {
                        weir_delivery::Event::Delivery(of) => Some(of.key().to_string()),
                        _ => None,
                    })
                    .collect();
                (told(&events).0, keys, state(&real.restarted(), &id))
            })
            .await;
        assert_eq!(state, StageState::EndedShort, "the events: {names:?}");
        assert!(names.contains(&"v10.StageEnded"), "{names:?}");
        assert!(!names.contains(&"v10.StageStuck"), "{names:?}");
        assert_eq!(keys.len(), 1, "the deliveries: {keys:?}");
        assert!(keys[0].ends_with("/ended-short"), "{keys:?}");
    });
}

#[test]
fn the_caller_of_a_stuck_agent_hears_of_it_by_its_stages_end() {
    the_caller_hears_of_it(3);
}

/// The same of an agent that made more commits than the 500 that a
/// `StageEnded` holds.
#[test]
fn the_caller_of_a_stuck_agent_with_501_commits_hears_of_it() {
    the_caller_hears_of_it(501);
}

/// Where the store does not take the stage's end, `StageStuck` stands in the
/// store, and its caller is told of it.
#[test]
fn a_stage_that_stays_stuck_is_told_as_stuck() {
    let world = World::new();
    world
        .drive
        .refuse_holding("v10.StageEnded", Some("refused by the test"));
    let id = quiet_past_its_time(&world, &|| world.engine(), 3);
    let events = world.drive.events();
    let (names, keys) = told(&events);
    assert_eq!(state(&world.engine(), &id), StageState::Stuck);
    assert!(names.contains(&"v10.StageStuck"), "the events: {names:?}");
    assert_eq!(keys.len(), 1, "the deliveries: {keys:?}");
    assert!(keys[0].contains("/stuck"), "{keys:?}");
}
