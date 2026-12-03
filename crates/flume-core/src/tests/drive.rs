//! The core's reading of flume's store, as units over the fakes: a place's
//! id, its facts, and the events between the store and the held state.

use super::*;
use crate::telemetry::tests::held;

/// A trace for the held state of telemetry's units.
fn a_trace(trace: &str) -> TraceHeld {
    TraceHeld {
        trace: trace.into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    }
}

#[test]
fn a_place_is_named_by_its_trace_alone() {
    // A document that names no trace has no id in the store, and the
    // store holds nothing of it.
    let mut document = held();
    assert_eq!(document.trace, None);
    assert_eq!(store_id(None), None);
    assert_eq!(facts_of_held(&document), None);

    // A document naming its trace is named by it, wherever it is kept.
    let trace = "0af7651916cd43dd8448eb211c80319c";
    document.trace = Some(a_trace(trace));
    let facts = facts_of_held(&document).expect("a place with a trace");
    assert_eq!(facts.id, trace);
    document.place.id = PlaceId::new(format!("{}@1764494200", document.place.location));
    assert_eq!(
        facts_of_held(&document).map(|facts| facts.id),
        Some(trace.into())
    );
    assert_eq!(facts.launch.at, "2025-11-30T09:15:00Z");

    // Every place goes to the host's own drive, whose store is flume_local.
    assert_eq!(store_id_of(drive_of(&document.place)), "flume_local");
}

#[test]
fn a_places_facts_are_its_held_states() {
    let mut document = held();
    document.place.address = Some("madswan/atlas".into());
    document.trace = Some(a_trace("0af7651916cd43dd8448eb211c80319c"));
    let facts = facts_of_held(&document).expect("a place with a trace");
    assert_eq!(facts.launch.repository.as_deref(), Some("madswan/atlas"));
    assert_eq!(
        (facts.launch.name.as_str(), facts.launch.branch.as_str()),
        (document.place.name.as_str(), document.place.branch.as_str())
    );
    assert_eq!(facts.ended, None);
    assert_eq!(facts.stages.len(), 1);
    assert_eq!(facts.stages[0].state, "not-reached");
    assert!(facts.questions.is_empty() && facts.ends.is_empty());

    // The kind is named by its identity as its source spells it, where
    // the launch read where the kind came from, and by its name where not.
    assert_eq!(facts.launch.kind, "fix");
    document.place.kind_from = Some(KindFrom {
        identity: KindIdentity {
            source: "flume".into(),
            name: "fix".into(),
            version: 2,
            spelled: "flume/fix@2".into(),
        },
        source: "flume".into(),
        source_file: None,
        kind_dir: None,
        declaration_file: None,
        revision: None,
        hash: None,
        lock_file: None,
    });
    let facts = facts_of_held(&document).expect("a place with a trace");
    assert_eq!(facts.launch.kind, "flume/fix@2");

    // A place whose work is over gives its end: its word, and its commit
    // where it landed.
    document.phase = Phase::Over {
        over: Over::Landed {
            commit: Revision("3213e81e".into()),
        },
        kept: None,
    };
    let ended = facts_of_held(&document).and_then(|facts| facts.ended);
    assert_eq!(
        ended.map(|ended| (ended.word, ended.commit)),
        Some(("landed".to_string(), Some("3213e81e".to_string())))
    );
}

/// Every event that makes `place` in a store: its launch, its end, its
/// stages, its questions with their answers, and its ends.
fn events_of(place: &PlaceFacts) -> Vec<Event> {
    let mut events = vec![place.launched_event()];
    events.extend(place.ended_event());
    events.extend((0..place.stages.len()).map(|index| place.stage_event(index)));
    for question in &place.questions {
        events.push(place.asked_event(question));
        events.extend(place.answered_event(question));
    }
    events.extend(place.ends.iter().map(|end| place.end_event(end)));
    events
}

/// A place's facts as the held state gives them, from the place of
/// telemetry's units, under the trace `trace`.
fn facts(trace: &str) -> PlaceFacts {
    let mut document = held();
    document.place.address = Some("madswan/atlas".into());
    document.trace = Some(a_trace(trace));
    facts_of_held(&document).expect("a place with a trace")
}

/// The held state's places, each live.
fn live(places: Vec<PlaceFacts>) -> BTreeMap<String, PlaceFacts> {
    held_places(places.into_iter().map(|place| (&Phase::Live, place)))
}

/// A change of a place's facts, by what it changes.
type Change = Box<dyn Fn(&mut PlaceFacts)>;

const ONE: &str = "0af7651916cd43dd8448eb211c80319c";
const TWO: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

#[test]
fn the_events_between_take_the_store_to_the_held_state() {
    let base = facts(ONE);
    let changes: Vec<(&str, Change)> = vec![
        ("nothing", Box::new(|_| {})),
        (
            "a stage's start",
            Box::new(|place| {
                place.stages[0].state = "begun".into();
                place.stages[0].starts = 1;
            }),
        ),
        (
            "a stage entered",
            Box::new(|place| {
                place.stages.push(StageFacts {
                    name: "stages.test#1/1".into(),
                    state: "starting".into(),
                    starts: 1,
                    since: Some("2026-11-30T09:20:00Z".into()),
                })
            }),
        ),
        (
            "a question asked",
            Box::new(|place| {
                place.questions.push(QuestionFacts {
                    key: "stage/code/1/ended-short".into(),
                    stage: Some("code".into()),
                    words: Some("Which drive?".into()),
                    addressee: None,
                    answer: None,
                })
            }),
        ),
        (
            "a question answered",
            Box::new(|place| {
                place.questions.push(QuestionFacts {
                    key: "stages#1".into(),
                    stage: None,
                    words: None,
                    addressee: None,
                    answer: Some(AnswerFacts {
                        words: "retry".into(),
                        by: Some("design".into()),
                        at: "2026-11-30T09:31:00Z".into(),
                    }),
                })
            }),
        ),
        (
            "an end",
            Box::new(|place| {
                place.ends.push(EndFacts {
                    key: "submission/1/landed".into(),
                    of: "submission".into(),
                    stage: None,
                    start: None,
                    word: "landed".into(),
                    read_at: "2026-11-30T09:50:00Z".into(),
                })
            }),
        ),
    ];
    let other = facts(TWO);
    for (from_name, from_change) in &changes {
        for (to_name, to_change) in &changes {
            let mut from = base.clone();
            from_change(&mut from);
            let mut to = base.clone();
            to_change(&mut to);
            // The store holds `from` and the other place, which the held
            // state lacks; the held state holds `to` and a place the store
            // lacks.
            let mut events = events_of(&from);
            events.extend(events_of(&other));
            let store = Places::of(&events).places();
            let held = live(vec![to.clone(), facts("ffffffffffffffffffffffffffffffff")]);
            let between = events_between(&store, &held);
            assert!(
                between
                    .iter()
                    .flatten()
                    .all(|event| event.place() == Some(ONE)),
                "from {from_name} to {to_name}: {between:?}"
            );
            assert!(
                between
                    .iter()
                    .flatten()
                    .all(|event| !matches!(event, Event::PlaceLaunched(_) | Event::PlaceEnded(_))),
                "from {from_name} to {to_name}: {between:?}"
            );
            let after = Places::of(events.iter().chain(between.iter().flatten()));
            // The store keeps what the held state no longer holds, and
            // gains each fact the held state holds.
            if from_name == to_name || *from_name == "nothing" {
                assert_eq!(after.places(), vec![to.clone(), other.clone()]);
            }
            let kept = after.get(ONE).expect("the place stays");
            assert!(
                to.stages.iter().all(|stage| kept.stages.contains(stage))
                    && to
                        .questions
                        .iter()
                        .all(|question| kept.questions.contains(question))
                    && to.ends.iter().all(|end| kept.ends.contains(end)),
                "from {from_name} to {to_name}"
            );
            assert_eq!(
                events_between(&after.places(), &held),
                Vec::<Vec<Event>>::new(),
                "a second run from {from_name} to {to_name}"
            );
        }
    }
}

#[test]
fn the_lead_makes_nothing_for_a_place_the_store_lacks() {
    // The held state gives a place, with stages and an end, whose id the
    // store holds no launch of: the lead makes nothing of it, neither its
    // launch nor its end.
    let mut place = facts(ONE);
    place.stages[0].state = "begun".into();
    place.ended = Some(EndedFacts {
        word: "dropped".into(),
        commit: None,
        at: String::new(),
    });
    let held = live(vec![place]);
    assert_eq!(events_between(&[], &held), Vec::<Vec<Event>>::new());
    let store = Places::of(&events_of(&facts(TWO))).places();
    assert_eq!(events_between(&store, &held), Vec::<Vec<Event>>::new());
}

#[test]
fn of_two_documents_with_one_id_the_furthest_on_is_followed() {
    let live = facts(ONE);
    let mut tidied = live.clone();
    tidied.ended = Some(EndedFacts {
        word: "done".into(),
        commit: None,
        at: String::new(),
    });
    let tidied_phase = Phase::Tidied {
        over: Over::Done,
        at: 1_764_500_000,
        pending_for: vec![],
    };
    for documents in [
        vec![
            (&Phase::Live, live.clone()),
            (&tidied_phase, tidied.clone()),
        ],
        vec![
            (&tidied_phase, tidied.clone()),
            (&Phase::Live, live.clone()),
        ],
    ] {
        assert_eq!(held_places(documents)[ONE], tidied);
    }
}
