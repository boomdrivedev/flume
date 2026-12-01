//! The machine, as units over the fakes: a request decided against every
//! event of its place committed before it (design 4, 13).

use super::*;
use crate::telemetry::tests::held;
use flume_fakes::FakeDriveStore;
use flume_seams::{DriveStore, Parts, StageState};

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

/// The launch's request of the telemetry units' place, its trace named.
fn launched() -> Event {
    let mut state = held();
    state.trace = Some(flume_seams::TraceHeld {
        trace: PLACE.into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    });
    let mut fields = Map::new();
    fields.insert("request".into(), json!(format!("{:032x}", 1)));
    fields.insert("by".into(), json!("launch"));
    fields.insert("record".into(), serde_json::to_value(&state.place).unwrap());
    fields.insert("priority".into(), json!(0));
    fields.insert("stall_after".into(), json!(300));
    place_event(
        "v1.LaunchAsked",
        PLACE,
        1_764_494_100,
        fields,
        &Parts::whole(&state),
    )
    .expect("the launch's request")
}

/// A stop of the place under the id `n`.
fn stop(n: u32) -> Asked {
    Asked {
        id: format!("{n:032x}"),
        request: Request::Stop {
            place: PlaceId::new("/r/places/fix--one"),
            force: false,
        },
    }
}

#[test]
fn a_request_is_decided_against_its_places_events() {
    let store = FakeDriveStore::default();
    store.commit(&[launched()]).expect("the launch");
    let state = |store: &FakeDriveStore| store.place(PLACE).unwrap().expect("the place");

    // With its agent not live, no transition takes a stop: refused, naming
    // the place, and no event.
    let mut idle = state(&store);
    for stage in &mut idle.stages {
        if let Some(start) = stage.start.as_mut() {
            start.live = false;
        }
        if stage.state == StageState::Hibernating {
            stage.state = StageState::Stopped;
        }
    }
    let mut parts = Parts::whole(&idle);
    parts.trace = None;
    let read = place_event("v1.AgentRead", PLACE, 1_764_494_200, Map::new(), &parts).unwrap();
    store.commit(&[read]).expect("the agent read stopped");
    let refused = decide(&state(&store), &stop(2), 1_764_494_300).unwrap_err();
    assert!(refused.0.contains("no live agent"), "{refused:?}");

    // Once an event reads its agent live, the same stop is taken: its
    // request's event, naming its id.
    let mut live = state(&store);
    live.stages[0].start = Some(crate::telemetry::tests::start(1, 1_764_494_350));
    live.stages[0].state = StageState::Begun;
    let mut parts = Parts::whole(&live);
    parts.trace = None;
    let read = place_event("v1.AgentRead", PLACE, 1_764_494_400, Map::new(), &parts).unwrap();
    store.commit(&[read]).expect("the agent read live");
    let events = decide(&state(&store), &stop(2), 1_764_494_500).expect("taken");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].name(), "v1.StopAsked");
    assert_eq!(events[0].json()["request"], json!(format!("{:032x}", 2)));
    store.commit(&events).expect("the stop's request");

    // Asked again under its id, it commits nothing, and answers as the
    // first did.
    assert_eq!(decide(&state(&store), &stop(2), 1_764_494_600), Ok(vec![]));
}
