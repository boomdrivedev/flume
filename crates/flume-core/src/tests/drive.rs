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

    // A place is named by its trace, wherever it is kept.
    let trace = "0af7651916cd43dd8448eb211c80319c";
    document.trace = Some(a_trace(trace));
    assert_eq!(store_id(document.trace.as_ref()).as_deref(), Some(trace));

    // Every place goes to the host's own drive, whose store is flume_local.
    assert_eq!(store_id_of(drive_of(&document.place)), "flume_local");
}

const ONE: &str = "0af7651916cd43dd8448eb211c80319c";
const TWO: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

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
    let asked = questions(&document);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(
        (asked[0].key.as_str(), asked[0].words.as_deref()),
        ("stage/code/1/ended-short", Some("Which drive?"))
    );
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
    let questions = held_questions(document).into_iter();
    by_key(questions.map(|question| question.facts).collect(), |of| {
        &of.key
    })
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
        why: Waits::Submission,
        since: Some(SINCE),
        words: None,
        open_until: None,
        closed: None,
    };
    assert_eq!(
        wait_key(&on).as_deref(),
        Some("wait/submission/submission/1764494400")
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
fn the_question_of_a_stage_that_its_kind_has_wait_says_so() {
    let mut document = waiting(
        Waits::KindWaits,
        Some("its kind has code wait for its caller"),
    );
    document.stages[0].state = StageState::WaitingOnCaller;
    let asked = questions(&document);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].key, "wait/kind_waits/code/1764494400");
    assert_eq!(
        asked[0].words.as_deref(),
        Some("waiting for a retry: its kind has code wait for its caller")
    );
    // Words past the schema's bound are cut at it.
    let long = waiting(Waits::Unready, Some(&"w".repeat(9000)));
    let words = questions(&long)[0].words.clone().expect("its words");
    assert_eq!(words.chars().count(), 8000);
    assert!(words.starts_with("not ready: w"), "{words}");
    // The line gives the reason the same word.
    assert_eq!(crate::wait_word(Waits::KindWaits), "waiting for a retry");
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
            words(&["answer", "retry", "drop"])
        )],
        "the stop-short is the wait's question, and the wait asks none of its own"
    );
    // A stop-short the place no longer waits on takes no move.
    let mut moved_on = document.clone();
    moved_on.waiting = None;
    assert_eq!(moves(&moved_on)[0].1, Vec::<String>::new());
}

#[test]
fn a_lost_waits_question_takes_retry_and_drop() {
    let mut document = waiting(Waits::Lost, None);
    document.stages[0].state = StageState::Lost;
    assert_eq!(
        moves(&document),
        vec![(
            "wait/lost/code/1764494400".to_string(),
            words(&["retry", "drop"])
        )]
    );
    // A dialog, and a delivered last stage of a kind that does not land,
    // take a drop alone.
    for (act, why) in [(Act::Answer, Waits::Dialog), (Act::Done, Waits::Delivered)] {
        let mut document = waiting(why, None);
        let on = &mut document.waiting.as_mut().expect("its wait").on;
        on.act = act;
        assert_eq!(moves(&document)[0].1, words(&["drop"]), "{why:?}");
    }
}

#[test]
fn a_kinds_wait_takes_retry_and_drop() {
    let mut document = waiting(Waits::KindWaits, None);
    document.stages[0].state = StageState::WaitingOnCaller;
    assert_eq!(moves(&document)[0].1, words(&["retry", "drop"]));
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

#[test]
fn a_wait_that_moved_on_takes_no_move() {
    let mut document = waiting(Waits::Lost, None);
    document.stages[0].state = StageState::Lost;
    assert_eq!(questions(&document).len(), 1);

    // A retry starts the stage again: the wait moves on, and the place asks
    // nothing.
    document.stages[0].state = StageState::Begun;
    document.waiting = None;
    assert_eq!(questions(&document), vec![]);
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
        let events = engine.refused_take(drive, &offer, place, &lease, "no room");
        let names: Vec<&str> = events.iter().map(Event::name).collect();
        assert_eq!(
            names,
            [
                name_of::<v10::PlaceLaunched>(),
                name_of::<v10::PlaceEnded>()
            ]
        );
        for event in &events {
            assert_eq!(event.fits(), Ok(()), "{}", event.name());
        }
        let launch = events[0].args();
        assert_eq!(launch["priority"], 4, "the offer's priority");
        let end = events[1].args();
        assert_eq!(end["reason"]["text"], "no room", "why it was refused");
        assert_eq!(end["launch_id"], lease.launch.as_str(), "the launch's id");
        launch["stream"].clone()
    };
    assert_eq!(asked("drv-a", Some("work")), "work", "the offer's stream");
    assert_eq!(asked("drv-a", None), "atlas", "the drive's own stream");
    assert_eq!(asked("drv-b", None), "default", "no stream asked");
}
