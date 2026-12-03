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
    assert_eq!(facts.launch.launched_at, "2025-11-30T09:15:00Z");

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
    assert!(facts.stages.is_empty() && facts.questions.is_empty());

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
        ended.map(|ended| (ended.outcome, ended.commit)),
        Some(("landed".to_string(), Some("3213e81e".to_string())))
    );
}

/// Every event that makes `place` in a store: its launch, its end, its
/// stages' runs with their ends, and its questions with their answers.
fn events_of(place: &PlaceFacts) -> Vec<Event> {
    let mut events = vec![place.launched_event()];
    events.extend(place.ended_event());
    for stage in &place.stages {
        for run in &stage.runs {
            events.push(place.started_event(&stage.name, run));
            events.extend(run.ends.iter().map(|end| place.run_ended_event(run, end)));
        }
    }
    for question in &place.questions {
        events.push(place.asked_event(question));
        events.extend(place.answered_event(question));
    }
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
            "a run and its end",
            Box::new(|place| {
                place.stages.push(StageFacts {
                    name: "code".into(),
                    runs: vec![RunFacts {
                        run_id: "019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b".into(),
                        run: 1,
                        started_at: "2026-11-30T09:20:00Z".into(),
                        ends: vec![RunEndFacts {
                            end: 1,
                            outcome: "delivered".into(),
                            ended_at: "2026-11-30T09:40:00Z".into(),
                        }],
                    }],
                })
            }),
        ),
        (
            "a question asked",
            Box::new(|place| {
                place.questions.push(QuestionFacts {
                    key: "stage/code/1/ended-short".into(),
                    id: String::new(),
                    asked_at: String::new(),
                    moves: vec![],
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
                    id: String::new(),
                    asked_at: String::new(),
                    moves: vec![],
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
                between.iter().flatten().all(|event| matches!(
                    event,
                    Event::QuestionAsked(_) | Event::QuestionAnswered(_)
                )),
                "from {from_name} to {to_name}: {between:?}"
            );
            let after = Places::of(events.iter().chain(between.iter().flatten()));
            // The store keeps its runs as they stand and what the held
            // state no longer holds, and gains each question the held state
            // holds.
            let kept = after.get(ONE).expect("the place stays");
            assert_eq!(kept.stages, from.stages, "from {from_name} to {to_name}");
            if from_name == to_name || *from_name == "nothing" {
                assert_eq!(
                    kept.questions, to.questions,
                    "from {from_name} to {to_name}"
                );
            }
            assert!(
                to.questions
                    .iter()
                    .all(|question| kept.questions.contains(question)),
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
    // The held state gives a place, with a question and an end, whose id
    // the store holds no launch of: the lead makes nothing of it, neither
    // its launch nor its end nor its question.
    let mut place = facts(ONE);
    place.questions.push(QuestionFacts {
        key: "stage/code/1/ended-short".into(),
        id: String::new(),
        asked_at: String::new(),
        moves: vec![],
        stage: Some("code".into()),
        words: None,
        addressee: None,
        answer: None,
    });
    place.ended = Some(EndedFacts {
        outcome: "dropped".into(),
        commit: None,
        ended_at: String::new(),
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
        outcome: "done".into(),
        commit: None,
        ended_at: String::new(),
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

/// The place of telemetry's units under the trace `ONE`, its code stage
/// begun at its second start, and each of `ends` recorded.
fn running(ends: Vec<EndHeld>) -> HeldState {
    let mut document = held();
    document.trace = Some(a_trace(ONE));
    document.stages[0].state = StageState::Begun;
    document.stages[0].starts = 2;
    document.ends = ends;
    document
}

/// An end of the code stage's start `start`, read at `read_at`.
fn stage_end(start: u32, state: StageState, end: StageEnd, read_at: Seconds) -> EndHeld {
    EndHeld {
        of: EndOf::Stage {
            stage: "code".into(),
            start,
            state,
            quiet_from: None,
            answered: 0,
            end: Box::new(end),
        },
        read_at,
        deliveries: vec![],
        noticing: vec![],
        answer: None,
        claim: None,
    }
}

/// The store holding the place of `document` as its launch made it.
fn launched_store(document: &HeldState) -> Vec<PlaceFacts> {
    Places::of(&[launched_of(document).expect("a launch")]).places()
}

#[test]
fn a_stages_change_makes_no_event() {
    // A stage begun at its second start, its first delivered: the store
    // holds no run of it, and the lead makes nothing of either.
    let delivered = stage_end(1, StageState::Delivered, StageEnd::default(), 1_764_494_400);
    let document = running(vec![delivered]);
    let facts = facts_of_held(&document).expect("a place with a trace");
    assert!(facts.stages.is_empty(), "{facts:?}");
    let store = launched_store(&document);
    let held = held_places([(&document.phase, facts)]);
    assert_eq!(events_between(&store, &held), Vec::<Vec<Event>>::new());
}

#[test]
fn a_stop_short_makes_its_question_alone() {
    let stopped = StageEnd {
        words: Some("Which drive?".into()),
        needs: Some(StopKind::NeedsAnswer),
        ..StageEnd::default()
    };
    let document = running(vec![stage_end(
        1,
        StageState::EndedShort,
        stopped,
        1_764_494_400,
    )]);
    let store = launched_store(&document);
    let held = held_places([(
        &document.phase,
        facts_of_held(&document).expect("a place with a trace"),
    )]);
    let between = events_between(&store, &held);
    assert_eq!(between.len(), 1, "{between:?}");
    match between[0].as_slice() {
        [Event::QuestionAsked(asked)] => {
            assert_eq!(
                (asked.question.as_str(), asked.words.as_deref()),
                ("stage/code/1/ended-short", Some("Which drive?"))
            );
        }
        other => panic!("the lead made {other:?}"),
    }
}

#[test]
fn a_run_id_is_a_uuid_version_7() {
    let world = crate::telemetry::tests::World::new();
    let engine = world.engine();
    let (first, second) = (engine.new_run_id(), engine.new_run_id());
    assert_ne!(first, second);
    for id in [&first, &second] {
        let read = uuid::Uuid::parse_str(id).expect("a UUID");
        assert_eq!(read.get_version_num(), 7, "{id}");
        assert_eq!(
            &read.hyphenated().to_string(),
            id,
            "hyphenated, in lower case"
        );
    }
    // Each passes the schema's run_id: the fake drive store holds each
    // event to its schema before it takes it.
    let mut document = held();
    document.trace = Some(a_trace(ONE));
    let drive = flume_fakes::FakeDriveStore::default();
    let mut events = vec![launched_of(&document).expect("a launch")];
    events.extend(started_of(&document, "code", 1, &first, 1_764_494_400));
    events.extend(started_of(&document, "code", 2, &second, 1_764_494_500));
    assert_eq!(drive.commit(&events), Ok(3));
}
