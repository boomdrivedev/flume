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
fn a_drives_stream_is_its_name_else_its_id() {
    let drive = |id: &str, name: Option<&str>| AttachedDrive {
        id: id.into(),
        name: name.map(str::to_string),
    };
    let streams = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(id, stream)| (id.to_string(), stream.to_string()))
            .collect()
    };
    assert_eq!(
        drive_streams(&[drive("drv-a", Some("vpp"))]),
        streams(&[("drv-a", "vpp")]),
        "a drive by its name"
    );
    assert_eq!(
        drive_streams(&[
            drive("drv-a", Some("vpp")),
            drive("drv-b", Some("vpp")),
            drive("drv-c", None),
            drive("drv-d", Some("atlas")),
            drive("drv-e", Some("")),
        ]),
        streams(&[
            ("drv-a", "drv-a"),
            ("drv-b", "drv-b"),
            ("drv-c", "drv-c"),
            ("drv-d", "atlas"),
            ("drv-e", "drv-e"),
        ]),
        "two drives of one name and a drive with no name, each by its id"
    );
    assert!(drive_streams(&[]).is_empty(), "no drive");
    let world = crate::telemetry::tests::World::new();
    world.host.set_attached_drives(&["drv-a", "drv-b"]);
    world.host.name_drive("drv-a", "vpp");
    let engine = world.engine();
    assert_eq!(engine.drive_stream("drv-a").as_deref(), Some("vpp"));
    assert_eq!(engine.drive_stream("drv-b").as_deref(), Some("drv-b"));
    assert_eq!(engine.drive_stream("drv-z"), None, "a drive not attached");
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

/// The place's facts launched in `default` at priority 0, which the facts
/// of a held state leave out of its launch.
fn streamed(mut place: PlaceFacts) -> PlaceFacts {
    place.launch.stream = Some(DEFAULT_STREAM.into());
    place.launch.priority = Some(0);
    place
}

/// Every event that makes `place` in a store: its launch, its end, its
/// stages' runs with their ends, and its questions with their answers.
fn events_of(place: &PlaceFacts) -> Vec<Event> {
    let mut events: Vec<Event> = streamed(place.clone())
        .launched_event()
        .into_iter()
        .collect();
    events.extend(place.ended_event());
    for stage in &place.stages {
        for run in &stage.runs {
            events.push(place.started_event(&stage.name, run, Runs::Agent));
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
const AT: &str = "2026-11-30T09:30:01Z";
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
                    id: question_id_of(ONE, "stage/code/1/ended-short", SINCE),
                    asked_at: "2025-11-30T09:20:00Z".into(),
                    moves: vec!["answer".into(), "drop".into()],
                    hold: None,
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
                    id: question_id_of(ONE, "stages#1", SINCE),
                    asked_at: "2025-11-30T09:20:00Z".into(),
                    moves: vec![],
                    hold: None,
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
            let between = events_between(&store, &held, AT);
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
                    Event::QuestionAsked(_)
                        | Event::QuestionAnswered(_)
                        | Event::QuestionMovesChanged(_)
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
                events_between(&after.places(), &held, AT),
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
        id: question_id_of(ONE, "stage/code/1/ended-short", SINCE),
        asked_at: rfc3339_of(SINCE),
        moves: vec![],
        hold: None,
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
    assert_eq!(events_between(&[], &held, AT), Vec::<Vec<Event>>::new());
    let store = Places::of(&events_of(&facts(TWO))).places();
    assert_eq!(events_between(&store, &held, AT), Vec::<Vec<Event>>::new());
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
        delivery_recorded: false,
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
    assert_eq!(events_between(&store, &held, AT), Vec::<Vec<Event>>::new());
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
    let between = events_between(&store, &held, AT);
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

#[test]
fn a_failed_end_is_committed_as_version_two() {
    // A command stage's run that failed ends `failed`, which version 2
    // alone holds: its end is `v2.StageEnded`, end 1 of its run, and a
    // delivered end's is `v1.StageEnded`
    // (a-failed-command-run-ends-in-version-two-of-flumes-store).
    let mut document = held();
    document.trace = Some(a_trace(ONE));
    let run_id = run_id_of("secret-1", 1_764_494_400);
    let failed = stage_ended_of(&document, &run_id, 1, StageState::Failed, 1_764_494_500)
        .expect("a failed end ends a run");
    match &failed {
        Event::V2StageEnded(ended) => {
            assert_eq!(
                (ended.run_id.as_str(), ended.end),
                (run_id.as_str(), 1),
                "end 1 of its run"
            );
            assert_eq!(
                serde_json::to_value(&ended.outcome).unwrap(),
                serde_json::json!("failed")
            );
        }
        other => panic!("a failed end made {other:?}"),
    }
    let delivered = stage_ended_of(&document, &run_id, 1, StageState::Delivered, 1_764_494_500)
        .expect("a delivered end ends a run");
    assert_eq!(delivered.name(), "v1.StageEnded");

    // The fake drive store holds each to its version's schema, and takes
    // the run's start and its failed end.
    let drive = flume_fakes::FakeDriveStore::default();
    let mut events = vec![launched_of(&document).expect("a launch")];
    events.extend(started_of(
        &document,
        "main.move#1/1",
        1,
        &run_id,
        1_764_494_400,
    ));
    events.push(failed);
    assert_eq!(drive.commit(&events), Ok(3));
}

const SINCE: Seconds = 1_764_494_400;

/// The place of telemetry's units under the trace `ONE`, live, waiting on
/// its caller for a retry of its code stage, for `why`, since `SINCE`, with
/// the wait's own words `words`.
fn waiting(why: Waits, words: Option<&str>) -> HeldState {
    let mut document = held();
    document.trace = Some(a_trace(ONE));
    document.waiting = Some(Waiting {
        on: WaitingOn {
            act: Act::Retry,
            stage: Some("code".into()),
            why,
            since: Some(SINCE),
            words: words.map(str::to_string),
            open_until: None,
            closed: None,
        },
        stalled: false,
    });
    document
}

/// The questions of the place `document`, as its held state gives them.
fn questions(document: &HeldState) -> Vec<QuestionFacts> {
    facts_of_held(document)
        .expect("a place with a trace")
        .questions
}

#[test]
fn a_lost_waits_question_is_keyed_by_its_wait() {
    let mut document = waiting(Waits::Lost, None);
    document.stages[0].state = StageState::Lost;
    let asked = questions(&document);
    assert_eq!(asked.len(), 1, "{asked:?}");
    let question = &asked[0];
    assert_eq!(
        (
            question.key.as_str(),
            question.words.as_deref(),
            question.stage.as_deref(),
            question.addressee.as_deref(),
        ),
        (
            "wait/lost/code/1764494400",
            Some("lost"),
            Some("code"),
            None
        )
    );
    // A stall is the wait's question, and asks none of its own.
    document.waiting.as_mut().expect("its wait").stalled = true;
    assert_eq!(questions(&document), asked);
    // A wait of the submission names it.
    let on = WaitingOn {
        act: Act::Retry,
        stage: None,
        why: Waits::OnHold,
        since: Some(SINCE),
        words: None,
        open_until: None,
        closed: None,
    };
    assert_eq!(
        wait_key(&on).as_deref(),
        Some("wait/on_hold/submission/1764494400")
    );
    // A wait flume has not read the time of asks nothing.
    assert_eq!(wait_key(&WaitingOn { since: None, ..on }), None);
    // A place whose work is over waits on nothing.
    document.phase = Phase::Over {
        over: Over::Dropped,
        kept: None,
    };
    assert_eq!(questions(&document), vec![]);
}

#[test]
fn a_holds_question_says_its_words() {
    let mut document = waiting(Waits::OnHold, Some("waiting on the schema card"));
    document.stages[0].state = StageState::OnHold;
    let asked = questions(&document);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].key, "wait/on_hold/code/1764494400");
    assert_eq!(
        asked[0].words.as_deref(),
        Some("held: waiting on the schema card")
    );
    // Words past the schema's bound are cut at it.
    let long = waiting(Waits::OnHold, Some(&"w".repeat(9000)));
    let words = questions(&long)[0].words.clone().expect("its words");
    assert_eq!(words.chars().count(), 8000);
    assert!(words.starts_with("held: w"), "{words}");
    // The line gives the reason the same word.
    assert_eq!(crate::wait_word(Waits::OnHold), "held");
}

/// The milliseconds a UUID version 7 holds.
fn millis_of(id: &str) -> u64 {
    let read = uuid::Uuid::parse_str(id).expect("a UUID");
    assert_eq!(read.get_version_num(), 7, "{id}");
    assert_eq!(
        &read.hyphenated().to_string(),
        id,
        "hyphenated, in lower case"
    );
    let (seconds, nanos) = read.get_timestamp().expect("its time").to_unix();
    seconds * 1000 + u64::from(nanos) / 1_000_000
}

#[test]
fn a_questions_id_is_a_uuid_version_7_of_its_time() {
    let key = "wait/lost/code/1764494400";
    let id = question_id_of(ONE, key, SINCE);
    assert_eq!(millis_of(&id), SINCE * 1000);
    // The same place, key and time make the same id; another of each,
    // another.
    assert_eq!(question_id_of(ONE, key, SINCE), id);
    for other in [
        question_id_of(TWO, key, SINCE),
        question_id_of(ONE, "stage/code/1/ended-short", SINCE),
        question_id_of(ONE, key, SINCE + 1),
    ] {
        assert_ne!(other, id);
    }

    // A wait's question is asked at its since, and a stop-short's at its
    // end's reading.
    let mut document = waiting(Waits::Lost, None);
    document.stages[0].state = StageState::Lost;
    let lost = &questions(&document)[0];
    assert_eq!(
        (lost.id.as_str(), lost.asked_at.as_str()),
        (id.as_str(), rfc3339_of(SINCE).as_str())
    );
    let stopped = StageEnd {
        needs: Some(StopKind::NeedsAnswer),
        ..StageEnd::default()
    };
    let document = running(vec![stage_end(
        1,
        StageState::EndedShort,
        stopped,
        SINCE + 60,
    )]);
    let stop_short = &questions(&document)[0];
    assert_eq!(millis_of(&stop_short.id), (SINCE + 60) * 1000);
    assert_eq!(stop_short.asked_at, rfc3339_of(SINCE + 60));

    // Each passes the schema's question_id: the fake drive store holds each
    // event to its schema before it takes it.
    let place = facts_of_held(&document).expect("a place with a trace");
    let drive = flume_fakes::FakeDriveStore::default();
    let mut lost = lost.clone();
    lost.key = key.into();
    assert_eq!(
        drive.commit(&[
            launched_of(&document).expect("the place's launch"),
            place.asked_event(stop_short),
            place.asked_event(&lost),
        ]),
        Ok(3)
    );
}

/// The place of telemetry's units under the trace `ONE`, its code stage
/// ended short at its first start needing an answer, read at `SINCE`, and
/// waiting on its caller for that answer.
fn stopped_short() -> HeldState {
    let stopped = StageEnd {
        words: Some("Which drive?".into()),
        needs: Some(StopKind::NeedsAnswer),
        ..StageEnd::default()
    };
    let mut document = waiting(Waits::Answer, Some("Which drive?"));
    document.stages[0].state = StageState::EndedShort;
    document.stages[0].starts = 1;
    document.stages[0].end = Some(stopped.clone());
    document.stages[0].start = Some(crate::telemetry::tests::start(1, SINCE - 600));
    document.ends = vec![stage_end(1, StageState::EndedShort, stopped, SINCE)];
    document
}

/// Each question's key with the moves it takes.
fn moves(document: &HeldState) -> Vec<(String, Vec<String>)> {
    questions(document)
        .into_iter()
        .map(|question| (question.key, question.moves))
        .collect()
}

fn words(moves: &[&str]) -> Vec<String> {
    moves.iter().map(|word| (*word).to_string()).collect()
}

#[test]
fn a_stop_short_waited_on_takes_every_move() {
    let document = stopped_short();
    assert_eq!(
        moves(&document),
        vec![(
            "stage/code/1/ended-short".to_string(),
            words(&["answer", "retry", "hold", "drop"])
        )],
        "the stop-short is the wait's question, and the wait asks none of its own"
    );
    // A stop-short the place no longer waits on takes no move.
    let mut moved_on = document.clone();
    moved_on.waiting = None;
    assert_eq!(moves(&moved_on)[0].1, Vec::<String>::new());
}

#[test]
fn a_lost_waits_question_takes_retry_hold_and_drop() {
    let mut document = waiting(Waits::Lost, None);
    document.stages[0].state = StageState::Lost;
    assert_eq!(
        moves(&document),
        vec![(
            "wait/lost/code/1764494400".to_string(),
            words(&["retry", "hold", "drop"])
        )]
    );
    // A dialog, and a delivered last stage of a kind that does not land,
    // take a hold and a drop.
    for (act, why) in [(Act::Answer, Waits::Dialog), (Act::Done, Waits::Delivered)] {
        let mut document = waiting(why, None);
        let on = &mut document.waiting.as_mut().expect("its wait").on;
        on.act = act;
        assert_eq!(moves(&document)[0].1, words(&["hold", "drop"]), "{why:?}");
    }
}

#[test]
fn a_holds_question_takes_retry_and_drop() {
    let mut document = waiting(Waits::OnHold, Some("waiting on the schema card"));
    document.stages[0].state = StageState::OnHold;
    assert_eq!(moves(&document)[0].1, words(&["retry", "drop"]));
}

/// A hold on the waiting move of `document`, with `words`, put by
/// `member-7f3a` at `SINCE + 60`, lapsed at `lapsed`.
fn waiting_hold(document: &mut HeldState, words: &str, lapsed: Option<Seconds>) {
    document.holds.push(Hold {
        on: HoldOn::Waiting,
        words: Some(words.into()),
        since: SINCE + 60,
        bound: lapsed.map(|_| 60),
        lapsed,
        by: Some("member-7f3a".into()),
    });
}

#[test]
fn a_held_waits_question_holds_its_hold_and_takes_no_hold() {
    let mut document = waiting(Waits::Lost, None);
    document.stages[0].state = StageState::Lost;
    waiting_hold(&mut document, "on the person's desk", None);
    let asked = questions(&document);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].moves, words(&["retry", "drop"]));
    assert_eq!(
        asked[0].words.as_deref(),
        Some("lost"),
        "the wait's own words"
    );
    assert_eq!(
        asked[0].hold,
        Some(HoldFacts {
            words: "on the person's desk".into(),
            by: Some("member-7f3a".into()),
            at: rfc3339_of(SINCE + 60),
            ended: None,
        })
    );
    // A dialog held takes a drop alone.
    let mut dialog = waiting(Waits::Dialog, None);
    dialog.waiting.as_mut().expect("its wait").on.act = Act::Answer;
    waiting_hold(&mut dialog, "east-planner has it", None);
    assert_eq!(moves(&dialog)[0].1, words(&["drop"]));
    // The stop-short the place waits on holds the hold, and takes no hold.
    let mut stopped = stopped_short();
    waiting_hold(&mut stopped, "east-planner has it", None);
    let asked = questions(&stopped);
    assert_eq!(asked[0].moves, words(&["answer", "retry", "drop"]));
    assert_eq!(
        asked[0].hold.as_ref().map(|hold| hold.words.as_str()),
        Some("east-planner has it")
    );
    // A hold that lapsed stands no more: the question takes a hold again,
    // and keeps the last hold put on it.
    let mut lapsed = waiting(Waits::Lost, None);
    lapsed.stages[0].state = StageState::Lost;
    waiting_hold(&mut lapsed, "for an hour", Some(SINCE + 120));
    let asked = questions(&lapsed);
    assert_eq!(asked[0].moves, words(&["retry", "hold", "drop"]));
    assert_eq!(
        asked[0].hold.as_ref().map(|hold| hold.words.as_str()),
        Some("for an hour")
    );
}

#[test]
fn a_hold_on_a_question_is_an_event_of_its_own() {
    let mut document = waiting(Waits::Lost, None);
    document.stages[0].state = StageState::Lost;
    let store = flume_fakes::FakeDriveStore::default();
    store.seed(&[launched_of(&document).expect("a launch")]);
    let first = asked_of(&bring_into_line(&store, &document));
    let (_, id, _, _) = first[0].clone();
    // A hold on the wait: its hold, by the question's id, and the moves
    // without a hold; the question is not asked again.
    waiting_hold(&mut document, "on the person's desk", None);
    let held = bring_into_line(&store, &document);
    assert!(
        matches!(
            held.as_slice(),
            [Event::QuestionHeld(hold), Event::QuestionMovesChanged(_)]
                if hold.question.0 == id && hold.words == "on the person's desk"
                    && hold.by.as_deref() == Some("member-7f3a")
        ),
        "{held:?}"
    );
    assert_eq!(
        changed_of(&held),
        vec![(id.clone(), words(&["retry", "drop"]))]
    );
    assert_eq!(bring_into_line(&store, &document), vec![]);
    let place = store.place(ONE).expect("the store").expect("the place");
    assert_eq!(
        place.questions[0]
            .hold
            .as_ref()
            .map(|hold| hold.words.as_str()),
        Some("on the person's desk")
    );
    // The hold lapses at its bound: its end, at the lapse, and the moves
    // with a hold again; the question keeps the hold's words.
    document.holds[0].lapsed = Some(SINCE + 120);
    let lapsed = bring_into_line(&store, &document);
    assert!(
        matches!(
            lapsed.as_slice(),
            [Event::QuestionHoldEnded(ended), Event::QuestionMovesChanged(_)]
                if ended.question.0 == id && ended.at.0 == rfc3339_of(SINCE + 120)
        ),
        "{lapsed:?}"
    );
    assert_eq!(bring_into_line(&store, &document), vec![]);
    let hold = store
        .place(ONE)
        .expect("the store")
        .expect("the place")
        .questions[0]
        .hold
        .clone()
        .expect("its hold");
    assert_eq!(
        (hold.words.as_str(), hold.ended),
        ("on the person's desk", Some(rfc3339_of(SINCE + 120)))
    );
    // A later hold stands; an act that ends it, as a retry does, ends it in
    // the store at the run that reads it.
    document.holds[0] = Hold {
        since: SINCE + 180,
        lapsed: None,
        bound: None,
        words: Some("on the planner's desk".into()),
        ..document.holds[0].clone()
    };
    let later = bring_into_line(&store, &document);
    assert!(
        matches!(later.as_slice(), [Event::QuestionHeld(hold), Event::QuestionMovesChanged(_)]
            if hold.words == "on the planner's desk"),
        "{later:?}"
    );
    document.holds.clear();
    let gone = bring_into_line(&store, &document);
    assert!(
        matches!(
            gone.as_slice(),
            [Event::QuestionHoldEnded(ended), Event::QuestionMovesChanged(_)]
                if ended.question.0 == id && ended.at.0 == AT
        ),
        "{gone:?}"
    );
}

#[test]
fn a_waits_new_words_are_an_event_of_their_own() {
    let mut document = waiting(Waits::Unready, Some("install: exit 1"));
    let store = flume_fakes::FakeDriveStore::default();
    store.seed(&[launched_of(&document).expect("a launch")]);
    let first = asked_of(&bring_into_line(&store, &document));
    let (_, id, _, _) = first[0].clone();
    // The same wait, read failing at another step: one change of its
    // words, by its id, and nothing asked again.
    document.waiting.as_mut().expect("its wait").on.words = Some("build: exit 2".into());
    let changed = bring_into_line(&store, &document);
    assert!(
        matches!(
            changed.as_slice(),
            [Event::QuestionWordsChanged(changed)]
                if changed.question.0 == id && changed.words == "not ready: build: exit 2"
        ),
        "{changed:?}"
    );
    assert_eq!(bring_into_line(&store, &document), vec![]);
    let place = store.place(ONE).expect("the store").expect("the place");
    assert_eq!(
        place.questions[0].words.as_deref(),
        Some("not ready: build: exit 2")
    );
}

#[test]
fn a_question_is_built_with_what_it_is() {
    // A stop-short's question names its stage and its end's key; a wait's
    // names neither; each holds its id and its time from the start.
    let document = stopped_short();
    let asked = held_questions(&document);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(
        asked[0].asked,
        Asked::StopShort {
            stage: "code".into(),
            key: "stage/code/1/ended-short".parse().expect("a key"),
        }
    );
    assert_eq!(
        (asked[0].facts.id.clone(), asked[0].facts.asked_at.clone()),
        (
            question_id_of(ONE, "stage/code/1/ended-short", SINCE),
            rfc3339_of(SINCE)
        )
    );
    let mut lost = waiting(Waits::Lost, None);
    lost.stages[0].state = StageState::Lost;
    assert_eq!(
        held_questions(&lost)
            .into_iter()
            .map(|question| question.asked)
            .collect::<Vec<_>>(),
        vec![Asked::Wait]
    );
    // A document that names no trace has no question.
    let mut untraced = stopped_short();
    untraced.trace = None;
    assert_eq!(held_questions(&untraced), vec![]);
}

#[test]
fn an_answered_question_takes_no_move() {
    let mut document = stopped_short();
    document.ends[0].answer = Some(AnswerHeld {
        words: "local".into(),
        act: Act::Retry,
        at: SINCE + 60,
        session: None,
        by: Some("design".into()),
        key: None,
    });
    let asked = questions(&document);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].moves, Vec::<String>::new());
    assert!(asked[0].answer.is_some());
    // Nor does any question of a place whose work is over.
    let mut over = stopped_short();
    over.phase = Phase::Over {
        over: Over::Dropped,
        kept: None,
    };
    assert!(questions(&over)
        .iter()
        .all(|question| question.moves.is_empty()));
}

/// Brings `store` into line with `document` once, as the lead does, and
/// gives the events it committed.
fn bring_into_line(store: &flume_fakes::FakeDriveStore, document: &HeldState) -> Vec<Event> {
    let held = held_places([(
        &document.phase,
        facts_of_held(document).expect("a place with a trace"),
    )]);
    let places = store.places().expect("the store's places");
    let mut committed = vec![];
    for events in events_between(&places, &held, AT) {
        store.commit(&events).expect("the store takes them");
        committed.extend(events);
    }
    committed
}

/// Each `QuestionAsked` of `events`, by its key, with its id, time and
/// moves.
fn asked_of(events: &[Event]) -> Vec<(String, String, String, Vec<String>)> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::QuestionAsked(asked) => Some((
                asked.question.clone(),
                asked.id.0.clone(),
                asked.asked_at.0.clone(),
                asked
                    .moves
                    .iter()
                    .map(|made| {
                        serde_json::to_value(made)
                            .unwrap()
                            .as_str()
                            .unwrap()
                            .to_string()
                    })
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

/// Each `QuestionMovesChanged` of `events`, by its question's id, with
/// its moves.
fn changed_of(events: &[Event]) -> Vec<(String, Vec<String>)> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::QuestionMovesChanged(changed) => Some((
                changed.question.0.clone(),
                changed
                    .moves
                    .iter()
                    .map(|made| {
                        serde_json::to_value(made)
                            .unwrap()
                            .as_str()
                            .unwrap()
                            .to_string()
                    })
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn a_questions_id_is_kept_as_its_moves_change() {
    let key = "stage/code/1/ended-short";
    let mut document = stopped_short();
    let store = flume_fakes::FakeDriveStore::default();
    store.seed(&[launched_of(&document).expect("a launch")]);
    let first = bring_into_line(&store, &document);
    let asked = asked_of(&first);
    assert_eq!(asked.len(), 1, "{first:?}");
    let (_, id, at, takes) = asked[0].clone();
    assert_eq!(millis_of(&id), SINCE * 1000, "the end's reading");
    assert_eq!(takes, words(&["answer", "retry", "hold", "drop"]));

    // The stop-short answered, a fresh agent carrying the answer: the
    // question is answered by its id, and then takes no move; it is not
    // asked again.
    document.ends[0].answer = Some(AnswerHeld {
        words: "local".into(),
        act: Act::Retry,
        at: SINCE + 120,
        session: None,
        by: Some("design".into()),
        key: None,
    });
    document.stages[0].state = StageState::Begun;
    document.waiting = None;
    let second = bring_into_line(&store, &document);
    assert_eq!(asked_of(&second), vec![]);
    assert!(
        matches!(
            second.as_slice(),
            [Event::QuestionAnswered(answered), Event::QuestionMovesChanged(_)]
                if answered.question.0 == id
        ),
        "{second:?}"
    );
    assert_eq!(changed_of(&second), vec![(id.clone(), vec![])]);

    // A core built afresh over the same held state and store commits
    // nothing, though the question it reads would be made at another time.
    let mut afresh = document.clone();
    afresh.ends[0].read_at = SINCE + 5;
    assert_eq!(bring_into_line(&store, &afresh), vec![]);
    let place = store.place(ONE).expect("the store").expect("the place");
    assert_eq!(
        (
            place.questions[0].key.as_str(),
            place.questions[0].id.as_str(),
            place.questions[0].asked_at.as_str()
        ),
        (key, id.as_str(), at.as_str())
    );
}

#[test]
fn a_wait_that_moved_on_takes_no_move() {
    let mut document = waiting(Waits::Lost, None);
    document.stages[0].state = StageState::Lost;
    let store = flume_fakes::FakeDriveStore::default();
    store.seed(&[launched_of(&document).expect("a launch")]);
    let first = asked_of(&bring_into_line(&store, &document));
    assert_eq!(first.len(), 1);
    let (_, id, _, _) = first[0].clone();

    // A retry starts the stage again: the wait moves on, and its question
    // takes no move, by its id, once.
    document.stages[0].state = StageState::Begun;
    document.waiting = None;
    let moved = bring_into_line(&store, &document);
    assert_eq!(asked_of(&moved), vec![]);
    assert_eq!(changed_of(&moved), vec![(id, vec![])]);
    assert_eq!(bring_into_line(&store, &document), vec![]);
}

/// The lease that each event in `events` names, as its arguments hold it.
fn leases_of(events: &[Event]) -> Vec<serde_json::Value> {
    events
        .iter()
        .map(|event| event.args()["lease"].clone())
        .collect()
}

/// launch-offers' "A place from an offer runs the offer's launch under its
/// lease": every event that the core makes of a place takes its lease from
/// the store's `PlaceLaunched` of the place, in place of none; a place the
/// store launched under no lease, and a place of `local`, whose store is
/// not read for it, name none
/// (each-leased-event-names-its-lease-and-each-act-runs-once).
#[test]
fn a_leased_places_events_name_its_lease() {
    use flume_fakes::*;
    use std::sync::Arc;
    let git = FakeGit::new();
    let host = Arc::new(FakeHost::default());
    let drives = Arc::new(FakeDriveStores::default());
    let store = drives.open("drv-a");
    let engine = crate::Engine::new(
        Arc::new(FakeResolver::new(Arc::new(FakeKinds::default()))),
        Arc::new(FakeTerminal::new(host.clone())),
        Arc::new(FakeStore::default()),
        drives.clone(),
        Arc::new(FakeHistory::new(git)),
        host,
        crate::Defaults::default(),
    );
    let mut document = held();
    document.place.drive = "drv-a".into();
    document.trace = Some(a_trace("0af7651916cd43dd8448eb211c80319c"));
    let mut launched = streamed(facts_of_held(&document).expect("a place with a trace"));
    let lease = LeaseFacts {
        launch: "c0ffee00-1234-4abc-9def-0123456789ab".into(),
        number: 3,
    };
    launched.lease = Some(lease.clone());
    store.seed(&[launched.launched_event().expect("a launch in a stream")]);
    let named = serde_json::json!({ "launch": lease.launch, "number": 3 });

    let at = 1_764_494_400;
    let run_id = run_id_of("a secret", at);
    let made: Vec<Event> = [
        started_of(&document, "code", 1, &run_id, at),
        stage_ended_of(&document, &run_id, 1, StageState::Delivered, at),
        priority_changed_of(&document, 4, at),
        wait_began_of(&document, "code", at),
        wait_ended_of(&document, "code", at),
    ]
    .into_iter()
    .map(|event| event.expect("an event of a place with a trace"))
    .collect();
    assert!(leases_of(&made).iter().all(serde_json::Value::is_null));
    let leased = engine.leased(&document, made.clone());
    assert_eq!(leases_of(&leased), vec![named.clone(); made.len()]);
    for (was, now) in made.iter().zip(&leased) {
        assert_eq!(was.name(), now.name());
        let (mut was, mut now) = (was.args(), now.args());
        was["lease"] = serde_json::Value::Null;
        now["lease"] = serde_json::Value::Null;
        assert_eq!(was, now, "each other fact stays");
    }

    // The place's end, committed by its act, names the lease too. The end
    // is read by its generated name, held to the definition
    // (a-reader-names-each-event-by-its-stores-generated-definition).
    let place_ended = name_of::<v1::PlaceEnded>();
    assert_eq!(unclassed(&[place_ended], &[]), Vec::<&str>::new());
    engine
        .commit_end(&document, "dropped", None)
        .expect("the end taken");
    let ended = store
        .events()
        .into_iter()
        .filter(|event| event.name() == place_ended)
        .collect::<Vec<_>>();
    assert_eq!(leases_of(&ended), [named]);

    // A place the store launched under no lease names none.
    let mut unleased = document.clone();
    unleased.trace = Some(a_trace("4bf92f3577b34da6a3ce929d0e0e4736"));
    store.seed(&[launched_of(&unleased).expect("a place")]);
    let events = engine.leased(&unleased, made.clone());
    assert!(leases_of(&events).iter().all(serde_json::Value::is_null));

    // A place of local names none, and its store is not read for it.
    let mut local = document.clone();
    local.place.drive = LOCAL_DRIVE.into();
    let reads = drives.local().log.calls().len();
    let events = engine.leased(&local, made);
    assert!(leases_of(&events).iter().all(serde_json::Value::is_null));
    assert_eq!(drives.local().log.calls().len(), reads);
}

/// drive-stores' "An agent's run" and "A command's run": a start of a stage
/// whose session holds a command says it runs a command, and every other
/// one that it runs an agent.
#[test]
fn a_runs_start_says_what_it_runs() {
    let mut document = held();
    document.trace = Some(a_trace("0af7651916cd43dd8448eb211c80319c"));
    let runs = |document: &HeldState| {
        let run_id = run_id_of("a secret", 1_764_494_400);
        let started = started_of(document, "code", 1, &run_id, 1_764_494_400)
            .expect("a start of a place with a trace");
        assert_eq!(started.name(), name_of::<v8::StageStarted>());
        started.args()["runs"].clone()
    };
    assert_eq!(runs(&document), "agent", "a stage of no session");
    let session = |command: &[&str]| ChartSession {
        stage: "main.move".into(),
        entry: 1,
        n: 1,
        file: None,
        declared: document.place.kind.stages[0].clone(),
        command: command.iter().map(|word| word.to_string()).collect(),
    };
    let (agent, command) = (session(&[]), session(&["/repo/bin/move", "--level"]));
    document.stages[0].session = Some(agent);
    assert_eq!(runs(&document), "agent", "a session of an agent");
    document.stages[0].session = Some(command);
    assert_eq!(runs(&document), "command", "a session of a command");
}

/// drive-stores' "A launch refused before its place holds its stream and
/// priority": the refused take's launch holds the offer's priority, and the
/// offer's stream, else its drive's own, else `default`.
#[test]
fn a_refused_take_names_the_stream_it_would_have_asked() {
    let world = crate::telemetry::tests::World::new();
    world.host.set_attached_drives(&["drv-a"]);
    world.host.name_drive("drv-a", "atlas");
    let engine = world.engine();
    let lease = LeaseFacts {
        launch: "c0ffee00-1234-4abc-9def-0123456789ab".into(),
        number: 1,
    };
    let asked = |drive: &str, stream: Option<&str>| {
        let offer = OfferFacts {
            launch: lease.launch.clone(),
            offer: OfferedFacts {
                lease: 1,
                expires_at: "2026-12-24T10:00:00Z".into(),
                repository: "acme/atlas".into(),
                kind: "acme/review@1".into(),
                name: "one".into(),
                brief: "Review it.".into(),
                base: None,
                stream: stream.map(str::to_string),
                priority: 4,
                intent: None,
                hold_submission: false,
            },
            lease: 1,
            leases: vec![],
        };
        let place = "0af7651916cd43dd8448eb211c80319c";
        let events = engine.refused_take(drive, &offer, place, &lease);
        let names: Vec<&str> = events.iter().map(Event::name).collect();
        assert_eq!(
            names,
            [name_of::<v3::PlaceLaunched>(), name_of::<v1::PlaceEnded>()]
        );
        let launch = events[0].args();
        assert_eq!(launch["priority"], 4, "the offer's priority");
        launch["stream"].clone()
    };
    assert_eq!(asked("drv-a", Some("work")), "work", "the offer's stream");
    assert_eq!(asked("drv-a", None), "atlas", "the drive's own stream");
    assert_eq!(asked("drv-b", None), "default", "no stream asked");
}
