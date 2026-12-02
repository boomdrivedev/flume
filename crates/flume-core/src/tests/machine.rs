//! The machine, as units over the fakes: a request decided against every
//! event of its place committed before it.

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
    let refused = decide(&state(&store), &stop(2), &Readings::default())
        .err()
        .expect("refused");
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
    let Ok(Decided::Commit(asked)) = decide(&state(&store), &stop(2), &Readings::default()) else {
        panic!("the stop was not taken");
    };
    let asked = event(asked, 1_764_494_500);
    assert_eq!(asked.name(), "v1.StopAsked");
    assert_eq!(asked.json()["request"], json!(format!("{:032x}", 2)));
    store.commit(&[asked]).expect("the stop's request");

    // Asked again under its id, it commits nothing, and answers as the
    // first did.
    assert!(matches!(
        decide(&state(&store), &stop(2), &Readings::default()),
        Ok(Decided::Taken)
    ));
}

/// The request `request` under the id `n`.
fn asked(n: u32, request: Request) -> Asked {
    Asked {
        id: format!("{n:032x}"),
        request,
    }
}

#[test]
fn decide_gives_the_event_of_each_request_its_act_reads_the_world_for() {
    // The units' place, live, its materials read, named by its trace.
    let mut state = held();
    state.phase = Phase::Live;
    state.trace = Some(flume_seams::TraceHeld {
        trace: PLACE.into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    });
    state.stages[0].state = flume_seams::StageState::NotReached;
    state.current = None;
    let place = PlaceId::new("/r/places/fix--one");
    let decided =
        |request: Request, readings: &Readings| decide(&state, &asked(3, request), readings);
    let named = |decided: Result<Decided, Refused>| match decided {
        Ok(Decided::Commit(event)) => Some(event.name()),
        _ => None,
    };

    // A hold on a stage not started: its event, from the place alone.
    let hold = Request::Hold {
        place: place.clone(),
        on: HoldOn::Stage {
            stage: "code".into(),
        },
        words: "later".into(),
        bound: None,
    };
    assert_eq!(
        named(decided(hold, &Readings::default())),
        Some("v1.HoldAsked")
    );

    // A hold on the move the place waits on, which it waits on none of:
    // refused, naming why.
    let waiting = Request::Hold {
        place: place.clone(),
        on: HoldOn::Waiting,
        words: "later".into(),
        bound: Some(60),
    };
    let refused = decided(waiting, &Readings::default())
        .err()
        .expect("refused");
    assert!(refused.0.contains("waits on no move"), "{refused:?}");

    // A priority: its event, and none, taken, where the place holds it.
    let raised = Request::Priority {
        place: place.clone(),
        priority: 2,
    };
    assert_eq!(
        named(decided(raised, &Readings::default())),
        Some("v1.PriorityAsked")
    );
    let same = Request::Priority {
        place: place.clone(),
        priority: state.priority,
    };
    assert!(matches!(
        decided(same, &Readings::default()),
        Ok(Decided::Taken)
    ));

    // An answer to a place that is no statechart's: refused, naming why.
    let answer = Request::Answer {
        place: place.clone(),
        region: "main.review".into(),
        answer: "approve".into(),
        by: "ops".into(),
    };
    let refused = decided(answer, &Readings::default())
        .err()
        .expect("refused");
    assert!(refused.0.contains("no statechart kind"), "{refused:?}");

    // A stop-short of the stage's live agent, from what its act read of
    // the agent; with nothing read of it, its act's.
    let mut working = state.clone();
    working.stages[0].state = flume_seams::StageState::Begun;
    working.current = Some(0);
    let start = crate::telemetry::tests::start(1, 1_764_494_350);
    working.stages[0].start = Some(start.clone());
    let needs = Request::Needs {
        identity: start.identity.to_string(),
        secret: start.secret.0.clone(),
        words: "Which base?".into(),
        kind: flume_seams::StopKind::NeedsAnswer,
        to: None,
    };
    let read = Readings {
        stop_short: Some(StopShortRead {
            live: true,
            made: Vec::new().into(),
            open_until: None,
            record: None,
        }),
        ..Readings::default()
    };
    let said = decide(&working, &asked(4, needs.clone()), &read);
    assert_eq!(named(said), Some("v1.NeedsSaid"));
    assert!(matches!(
        decide(&working, &asked(4, needs), &Readings::default()),
        Ok(Decided::Act)
    ));

    // A launch's request, from the place its act resolved.
    let launch = Request::Launch(Box::default());
    assert_eq!(
        named(decided(launch, &Readings::default())),
        Some("v1.LaunchAsked")
    );
}
