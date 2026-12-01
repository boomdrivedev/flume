//! The machine, as units over the fakes: a request decided against every
//! event of its place committed before it (design 4, 13).

use super::*;
use crate::telemetry::tests::held;
use flume_fakes::FakeDriveStore;
use flume_seams::{place_event, DriveStore, Event};
use serde_json::json;

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

/// The event `commit` of the units' place at `at`, as the core writes it.
fn event(commit: Commit, at: u64) -> Event {
    let (name, fields, _) = commit.into_parts();
    place_event(name, PLACE, at, fields).expect("an event")
}

/// The launch's request of the telemetry units' place, its trace named.
fn launched() -> Event {
    let state = held();
    let trace = flume_seams::TraceHeld {
        trace: PLACE.into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    };
    event(
        Commit::of("v1.LaunchAsked")
            .with("request", format!("{:032x}", 1))
            .with("by", "launch")
            .with("record", &state.place)
            .with("priority", 0)
            .with("stall_after", 300)
            .with("trace", trace),
        1_764_494_100,
    )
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

    // With no agent live, no transition takes a stop: refused, naming the
    // place, and no event.
    let refused = decide(&state(&store), &stop(2)).err().expect("refused");
    assert!(refused.0.contains("no live agent"), "{refused:?}");

    // Once an event begins its start, its agent live, the same stop is
    // taken: its request's event, naming its id.
    let start = crate::telemetry::tests::start(1, 1_764_494_350);
    let begun = Commit::of("v1.EffectBegun")
        .with(
            "effect",
            json!({
                "act": "start",
                "key": "start/2",
                "stage": "code",
                "index": 0,
                "identity": start.identity,
                "span": "53995c3f42cd8ad8",
                "account": null,
                "mode": null,
                "effort": null,
                "settings": start.settings.digest(),
            }),
        )
        .with("start", &start)
        .with("starts", 1);
    store
        .commit(&[event(begun, 1_764_494_400)])
        .expect("the start begun");
    let Ok(Decided::Commit(asked)) = decide(&state(&store), &stop(2)) else {
        panic!("the stop was not taken");
    };
    let asked = event(asked, 1_764_494_500);
    assert_eq!(asked.name(), "v1.StopAsked");
    assert_eq!(asked.json()["request"], json!(format!("{:032x}", 2)));
    store.commit(&[asked]).expect("the stop's request");

    // Asked again under its id, it commits nothing, and answers as the
    // first did.
    assert!(matches!(
        decide(&state(&store), &stop(2)),
        Ok(Decided::Taken)
    ));
}
