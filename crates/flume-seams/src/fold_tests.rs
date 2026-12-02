//! The fold of a place's events, as units: each event's meaning by its
//! name, from its own facts, each event held to its JSON Schema as the
//! store holds it.

use crate::round_trip::held;
use crate::*;
use serde_json::{json, Map, Value};

/// The place's id in the store, its trace's.
const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

/// When the launch asked.
const LAUNCHED: Seconds = 1_764_494_100;

/// The fields of an event, from `value`, an object.
fn fields(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(fields) => fields,
        _ => Map::new(),
    }
}

/// The event `name` of the place at `at`, with its own facts `own`, held
/// to its schema.
fn event(name: &str, at: Seconds, own: Value) -> Event {
    let event =
        place_event(name, PLACE, at, fields(own)).unwrap_or_else(|why| panic!("{name}: {why}"));
    flume_events::schema::check(&event).unwrap_or_else(|why| panic!("{why}"));
    event
}

/// A request's id, `n` in hex.
fn request(n: u32) -> String {
    format!("{n:032x}")
}

/// The fixture's place as its launch fixed it, its kind's stages `code`
/// and `review`.
fn record() -> PlaceRecord {
    let mut record = held().place;
    record.kind.stages = vec!["code".into(), "review".into()];
    record
}

/// The place's trace, as its launch names it.
fn trace() -> TraceHeld {
    TraceHeld {
        trace: PLACE.into(),
        span: "b7ad6b7169203331".into(),
        from: LAUNCHED,
        ended: None,
    }
}

/// A hold on the stage `review`, as a launch puts it.
fn review_hold() -> Hold {
    Hold {
        on: HoldOn::Stage {
            stage: "review".into(),
        },
        words: Some("Wait for the design.".into()),
        since: LAUNCHED,
        bound: None,
        lapsed: None,
    }
}

/// The launch's request of the place, its trace named and a hold put.
fn launch() -> Event {
    event(
        "v1.LaunchAsked",
        LAUNCHED,
        json!({
            "request": request(1),
            "by": "launch",
            "record": serde_json::to_value(record()).unwrap(),
            "priority": 2,
            "stall_after": 300,
            "trace": trace(),
            "holds": [review_hold()],
        }),
    )
}

/// The side effect `act` begun under the key `key`, with `more` facts.
fn begun(key: &str, act: Value, at: Seconds, more: Value) -> Event {
    let mut effect = fields(act);
    effect.insert("key".into(), json!(key));
    let mut own = fields(more);
    own.insert("effect".into(), Value::Object(effect));
    event("v1.EffectBegun", at, Value::Object(own))
}

/// The outcome `name` of the effect `key`, with `more` facts.
fn outcome(name: &str, key: &str, at: Seconds, more: Value) -> Event {
    let mut own = fields(more);
    own.insert("effect".into(), json!(key));
    event(name, at, Value::Object(own))
}

/// The place made: its launch's request, its make begun, and made.
fn made() -> Vec<Event> {
    vec![
        launch(),
        begun("make/1", json!({"act": "make"}), LAUNCHED + 1, json!({})),
        outcome("v1.PlaceMade", "make/1", LAUNCHED + 2, json!({})),
    ]
}

/// The fixture's start of the stage `code`, its first, live.
fn start() -> StartHeld {
    let mut start = held().stages[0].start.clone().expect("a start");
    start.n = 1;
    start.live = true;
    start.begun_at = None;
    start.span = Some("00f067aa0ba902b7".into());
    start
}

/// The start of the stage `code` as `EffectBegun` names it.
fn start_effect() -> Value {
    let start = start();
    json!({
        "act": "start",
        "stage": "code",
        "index": 0,
        "identity": start.identity,
        "span": start.span,
        "account": null,
        "mode": null,
        "effort": null,
        "settings": start.settings.digest(),
    })
}

/// The place made, then its stage `code` started under `start/4`.
fn started() -> Vec<Event> {
    let mut events = made();
    events.push(begun(
        "start/4",
        start_effect(),
        LAUNCHED + 10,
        json!({ "start": start(), "starts": 1 }),
    ));
    events
}

/// The facts naming the start of the stage `code`.
fn code_start() -> Map<String, Value> {
    fields(json!({ "index": 0, "stage": "code", "start": 1 }))
}

/// The facts naming the start of the stage `code`, with `more`.
fn on_code(more: Value) -> Value {
    let mut own = code_start();
    own.extend(fields(more));
    Value::Object(own)
}

#[test]
fn the_fold_makes_a_place_from_its_launch() {
    // The launch's request makes the place making, by the command named,
    // with its record, its priority, its bound, its trace and its holds,
    // each stage not reached.
    let asked = HeldState::of(&[launch()]).expect("a place");
    assert_eq!(
        asked.phase,
        Phase::Making {
            by: "launch".into()
        }
    );
    assert_eq!(asked.place, record());
    assert_eq!(asked.priority, 2);
    assert_eq!(asked.stall_after, 300);
    assert_eq!(asked.trace, Some(trace()));
    assert_eq!(asked.holds, vec![review_hold()]);
    assert_eq!(
        asked
            .stages
            .iter()
            .map(|stage| (stage.name.as_str(), stage.state))
            .collect::<Vec<_>>(),
        [
            ("code", StageState::NotReached),
            ("review", StageState::NotReached)
        ]
    );
    assert_eq!(asked.store_id(), Some(PLACE));
    assert!(asked.holds_request(&request(1)));

    // Made, it is live; its readiness ran, it holds each step's words, and
    // its first stage waits on it.
    let mut events = made();
    let place = HeldState::of(&events).expect("a place");
    assert_eq!(place.phase, Phase::Live);
    let readiness = Readiness {
        steps: vec![ReadyStep {
            step: "devenv".into(),
            passed: false,
            words: "no shell".into(),
        }],
    };
    events.push(begun(
        "ready/3",
        json!({"act": "ready"}),
        LAUNCHED + 3,
        json!({}),
    ));
    events.push(outcome(
        "v1.ReadinessRan",
        "ready/3",
        LAUNCHED + 4,
        json!({ "readiness": readiness, "index": 0, "state": "waiting_on_readiness" }),
    ));
    let ready = HeldState::of(&events).expect("a place");
    assert_eq!(ready.readiness, readiness);
    assert_eq!(ready.stages[0].state, StageState::WaitingOnReadiness);
    assert_eq!(ready.stages[0].since, Some(LAUNCHED + 4));

    // A second launch's request changes nothing, and an event of a place
    // with no launch makes none.
    let mut again = events.clone();
    again.push(launch());
    assert_eq!(HeldState::of(&again), Some(ready.clone()));
    assert_eq!(HeldState::of(&events[1..]), None);

    // Every since-time is its event's `at`: a stage that stands in the
    // state an event gives it keeps the since it entered it.
    events.push(outcome(
        "v1.ReadinessRan",
        "ready/3",
        LAUNCHED + 5,
        json!({ "readiness": readiness, "index": 0, "state": "waiting_on_readiness" }),
    ));
    events.push(event(
        "v1.StageOnHold",
        LAUNCHED + 6,
        json!({ "index": 0, "stage": "code" }),
    ));
    events.push(event(
        "v1.StageOnHold",
        LAUNCHED + 7,
        json!({ "index": 0, "stage": "code" }),
    ));
    let held = HeldState::of(&events).expect("a place");
    assert_eq!(held.stages[0].state, StageState::OnHold);
    assert_eq!(
        held.stages[0].since,
        Some(LAUNCHED + 6),
        "a stage whose state did not change keeps its since"
    );

    // A place gone is gone with why, and since when where it stood.
    events.push(event(
        "v1.PlaceGone",
        LAUNCHED + 8,
        json!({ "over": "dropped", "gone_at": LAUNCHED + 8 }),
    ));
    events.push(event("v1.TraceEnded", LAUNCHED + 8, json!({})));
    let gone = HeldState::of(&events).expect("a place");
    assert_eq!(
        gone.phase,
        Phase::Gone {
            over: Over::Dropped,
            at: Some(LAUNCHED + 8)
        }
    );
    assert_eq!(gone.trace.and_then(|trace| trace.ended), Some(LAUNCHED + 8));
}

#[test]
fn the_fold_gives_each_stage_its_starts_and_its_end() {
    // A start begun makes its stage starting, its start whole, its count
    // and the place's current stage.
    let mut events = started();
    let starting = HeldState::of(&events).expect("a place");
    assert_eq!(starting.stages[0].state, StageState::Starting);
    assert_eq!(starting.stages[0].starts, 1);
    assert_eq!(starting.stages[0].start, Some(start()));
    assert_eq!(starting.current, Some(0));
    assert!(starting.effects.contains_key("start/4"));

    // Its agent opened, the start is opening no more and its effect ends.
    events.push(outcome(
        "v1.AgentStarted",
        "start/4",
        LAUNCHED + 11,
        on_code(json!({ "opened": true, "carried": false })),
    ));
    let opened = HeldState::of(&events).expect("a place");
    assert!(opened.effects.is_empty());
    let opened_start = opened.stages[0].start.clone().expect("a start");
    assert_eq!(opened_start.opening, None);
    assert!(!opened_start.prompt.carried);

    // Its prompt taken, the stage has begun, the record and the time kept.
    events.push(event(
        "v1.PromptReceived",
        LAUNCHED + 12,
        on_code(json!({ "record": "a1b2c3d4" })),
    ));
    let begun_at = HeldState::of(&events).expect("a place");
    let begun_start = begun_at.stages[0].start.clone().expect("a start");
    assert_eq!(begun_at.stages[0].state, StageState::Begun);
    assert_eq!(begun_start.record.as_deref(), Some("a1b2c3d4"));
    assert_eq!(begun_start.prompt.received_at, Some(LAUNCHED + 12));
    assert_eq!(begun_start.begun_at, Some(LAUNCHED + 12));

    // A settle reads it quiet, and quiet past its limit: stuck, its quiet
    // kept, each fact an event of its own.
    events.push(event(
        "v1.AgentQuiet",
        LAUNCHED + 13,
        on_code(json!({ "since": LAUNCHED + 13 })),
    ));
    events.push(event(
        "v1.StageStuck",
        LAUNCHED + 20,
        json!({ "index": 0, "stage": "code", "stuck": true }),
    ));
    let stuck = HeldState::of(&events).expect("a place");
    assert_eq!(stuck.stages[0].state, StageState::Stuck);
    assert_eq!(
        stuck.stages[0]
            .start
            .as_ref()
            .and_then(|start| start.first_quiet),
        Some(LAUNCHED + 13)
    );

    // It delivers: ended, its end kept, its count let go, its agent no
    // longer live.
    let end = StageEnd {
        head: Some(Revision::new("9fceb02d0ae598e95dc970b74767f19372d61af8")),
        ..StageEnd::default()
    };
    events.push(event(
        "v1.StageEnded",
        LAUNCHED + 30,
        on_code(json!({ "state": "delivered", "end": end, "counts_cleared": true })),
    ));
    let delivered = HeldState::of(&events).expect("a place");
    assert_eq!(delivered.stages[0].state, StageState::Delivered);
    assert_eq!(delivered.stages[0].end, Some(end.clone()));
    assert_eq!(delivered.stages[0].counts, None);
    assert!(!delivered.stages[0].start.as_ref().expect("a start").live);

    // Requeued after a spent account: waiting for room, carrying its
    // conversation, no end, the agent not live.
    let room = RoomWait {
        order: 3,
        words: Some("Go on.".into()),
        ..RoomWait::default()
    };
    events.push(event(
        "v1.AccountMoved",
        LAUNCHED + 40,
        on_code(json!({ "room": room })),
    ));
    let waiting = HeldState::of(&events).expect("a place");
    assert_eq!(waiting.stages[0].state, StageState::WaitingForRoom);
    assert_eq!(waiting.stages[0].room, Some(room));
    assert_eq!(waiting.stages[0].end, None);

    // An agent that never began, stopped, reads never begun with what was
    // read of it, and an agent lost reads lost with what was read of it.
    let mut closed = started();
    closed.push(event(
        "v1.AgentNeverBegun",
        LAUNCHED + 50,
        on_code(json!({ "stopped": true, "end": end })),
    ));
    let never = HeldState::of(&closed).expect("a place");
    assert_eq!(never.stages[0].state, StageState::NeverBegun);
    assert_eq!(never.stages[0].end, Some(end.clone()));
    let mut lost = started();
    lost.push(event(
        "v1.AgentLost",
        LAUNCHED + 50,
        on_code(json!({ "live": false, "end": end })),
    ));
    let lost = HeldState::of(&lost).expect("a place");
    assert_eq!(lost.stages[0].state, StageState::Lost);
    assert!(!lost.stages[0].start.as_ref().expect("a start").live);
}

#[test]
fn the_fold_keeps_each_request_and_its_id() {
    // A request is kept by its id, and one whose id the place holds
    // changes nothing.
    let mut events = started();
    events.push(event(
        "v1.PriorityAsked",
        LAUNCHED + 20,
        json!({ "request": request(2), "given": 7 }),
    ));
    let set = HeldState::of(&events).expect("a place");
    assert_eq!(set.priority, 7);
    assert!(set.holds_request(&request(2)));
    events.push(event(
        "v1.PriorityAsked",
        LAUNCHED + 21,
        json!({ "request": request(2), "given": 9 }),
    ));
    assert_eq!(HeldState::of(&events).expect("a place").priority, 7);

    // A hold asked is held since its event, the stages it holds on hold;
    // a hold lifted goes.
    events.push(event(
        "v1.HoldAsked",
        LAUNCHED + 22,
        json!({ "request": request(3), "on": "submission", "words": "Until the release." }),
    ));
    let held = HeldState::of(&events).expect("a place");
    assert_eq!(
        held.holds.last(),
        Some(&Hold {
            on: HoldOn::Submission,
            words: Some("Until the release.".into()),
            since: LAUNCHED + 22,
            bound: None,
            lapsed: None,
        })
    );
    events.push(event(
        "v1.HoldLifted",
        LAUNCHED + 23,
        json!({ "on": "stage", "stage": "review" }),
    ));
    let lifted = HeldState::of(&events).expect("a place");
    assert_eq!(
        lifted
            .holds
            .iter()
            .map(|hold| hold.on.clone())
            .collect::<Vec<_>>(),
        vec![HoldOn::Submission]
    );

    // A stop-short ends its stage short with its words, the lines it made
    // and until when it is kept open.
    events.push(event(
        "v1.NeedsSaid",
        LAUNCHED + 24,
        on_code(json!({
            "request": request(4),
            "words": "Which base?",
            "needs": "needs_answer",
            "made": "5555555555555555555555555555555555555555555555555555555555555555",
            "open_until": LAUNCHED + 3624,
        })),
    ));
    let short = HeldState::of(&events).expect("a place");
    assert_eq!(short.stages[0].state, StageState::EndedShort);
    let end = short.stages[0].end.as_ref().expect("an end");
    assert_eq!(end.words.as_deref(), Some("Which base?"));
    assert_eq!(end.open_until, Some(LAUNCHED + 3624));
    assert!(short.holds_request(&request(4)));

    // A message offered waits on the start, taken once its agent takes it,
    // and taken back goes.
    let message = MessageHeld {
        words: "Use main.".into(),
        at: LAUNCHED + 25,
        by: Some("ops".into()),
        taken_at: None,
    };
    events.push(event(
        "v1.MessageOffered",
        LAUNCHED + 25,
        on_code(json!({ "message": message })),
    ));
    events.push(event(
        "v1.MessageTaken",
        LAUNCHED + 26,
        on_code(
            json!({ "words": "Use main.", "offered_at": LAUNCHED + 25, "taken_at": LAUNCHED + 26 }),
        ),
    ));
    let taken = HeldState::of(&events).expect("a place");
    let messages = &taken.stages[0].start.as_ref().expect("a start").messages;
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].taken_at, Some(LAUNCHED + 26));
    events.push(event(
        "v1.MessageTakenBack",
        LAUNCHED + 27,
        on_code(json!({ "words": "Use main.", "offered_at": LAUNCHED + 25 })),
    ));
    let back = HeldState::of(&events).expect("a place");
    assert!(back.stages[0]
        .start
        .as_ref()
        .expect("a start")
        .messages
        .is_empty());
}

#[test]
fn the_fold_keeps_each_retry_and_message_asked_for_its_conclusions() {
    // A retry and a message asked stand in the place's state as their
    // events hold them, the last asked of each act and stage, so an
    // effect's conclusion reads the request it serves from the state.
    let mut events = started();
    events.push(event(
        "v1.RetryAsked",
        LAUNCHED + 20,
        json!({
            "request": request(2),
            "stage": "code",
            "words": "Use main.",
            "by": "east/ops",
            "key": "stage/code/1/ended-short",
        }),
    ));
    events.push(event(
        "v1.RetryAsked",
        LAUNCHED + 21,
        json!({ "request": request(3), "stage": null, "words": null, "by": null, "key": null }),
    ));
    events.push(event(
        "v1.MessageAsked",
        LAUNCHED + 22,
        json!({ "request": request(4), "words": "The base moved.", "by": null, "key": null }),
    ));
    let held = HeldState::of(&events).expect("a place");
    assert_eq!(
        held.asked,
        vec![
            AskedHeld {
                request: request(2),
                act: Act::Retry,
                stage: Some("code".into()),
                words: Some("Use main.".into()),
                by: Some("east/ops".into()),
                key: Some("stage/code/1/ended-short".parse().expect("an end's key")),
                at: LAUNCHED + 20,
            },
            AskedHeld {
                request: request(3),
                act: Act::Retry,
                stage: None,
                words: None,
                by: None,
                key: None,
                at: LAUNCHED + 21,
            },
            AskedHeld {
                request: request(4),
                act: Act::Message,
                stage: None,
                words: Some("The base moved.".into()),
                by: None,
                key: None,
                at: LAUNCHED + 22,
            },
        ]
    );
    // A retry of the same stage asked again stands in the place of the
    // first; one whose id the place holds changes nothing.
    events.push(event(
        "v1.RetryAsked",
        LAUNCHED + 23,
        json!({ "request": request(5), "stage": "code", "words": "Use the bolt.", "by": null, "key": null }),
    ));
    events.push(event(
        "v1.RetryAsked",
        LAUNCHED + 24,
        json!({ "request": request(5), "stage": "code", "words": "Ignored.", "by": null, "key": null }),
    ));
    let again = HeldState::of(&events).expect("a place");
    let retries: Vec<_> = again
        .asked
        .iter()
        .map(|asked| {
            (
                asked.request.clone(),
                asked.stage.clone(),
                asked.words.clone(),
            )
        })
        .collect();
    assert_eq!(
        retries,
        vec![
            (request(3), None, None),
            (request(4), None, Some("The base moved.".into())),
            (
                request(5),
                Some("code".into()),
                Some("Use the bolt.".into())
            ),
        ]
    );
}

#[test]
fn the_fold_gives_a_submission_its_ends_and_their_deliveries() {
    // A submit begun sends the submission; its outcome counts it and keeps
    // its id.
    let mut events = made();
    events.push(event(
        "v1.SubmissionDue",
        LAUNCHED + 10,
        json!({ "due": true }),
    ));
    events.push(begun(
        "submit/5",
        json!({"act": "submit", "submit": 1}),
        LAUNCHED + 11,
        json!({}),
    ));
    let submitting = HeldState::of(&events).expect("a place");
    assert!(submitting.submission.submitting);
    assert!(!submitting.submission.due);
    events.push(outcome(
        "v1.Submitted",
        "submit/5",
        LAUNCHED + 12,
        json!({ "id": "7" }),
    ));
    let submitted = HeldState::of(&events).expect("a place");
    assert!(!submitted.submission.submitting);
    assert_eq!(submitted.submission.submits, 1);
    assert_eq!(submitted.submission.id.as_deref(), Some("7"));

    // The forge refused its landing: it waits on its caller since then;
    // back in the queue, it waits on nothing.
    events.push(event(
        "v1.LandingRefused",
        LAUNCHED + 13,
        json!({ "waiting": "the forge refused the submission's landing: review" }),
    ));
    let refused = HeldState::of(&events).expect("a place");
    assert!(refused.submission.landing_refused);
    assert_eq!(refused.submission.waiting_since, Some(LAUNCHED + 13));
    events.push(event("v1.LandingRetaken", LAUNCHED + 14, json!({})));
    let back = HeldState::of(&events).expect("a place");
    assert!(!back.submission.landing_refused);
    assert_eq!(back.submission.waiting, None);
    assert_eq!(back.submission.waiting_since, None);

    // Its landing decided, the work is over, and its end recorded once by
    // its key, with its deliveries until the host's deliveries hold them.
    let landed = Verdict::Landed {
        commit: Revision::new("9fceb02d0ae598e95dc970b74767f19372d61af8"),
        place_removed: false,
        branch_removed: false,
    };
    events.push(event(
        "v1.SubmissionDecided",
        LAUNCHED + 20,
        json!({ "verdict": landed }),
    ));
    events.push(event(
        "v1.WorkOver",
        LAUNCHED + 20,
        json!({ "over": "landed", "commit": "9fceb02d0ae598e95dc970b74767f19372d61af8" }),
    ));
    let end = EndHeld {
        of: EndOf::Submission {
            submit: 1,
            verdict: landed.clone(),
        },
        read_at: LAUNCHED + 20,
        deliveries: vec![],
        answer: None,
        claim: None,
    };
    let key = end.of.end_key().to_string();
    events.push(event(
        "v1.EndRecorded",
        LAUNCHED + 20,
        json!({ "key": key, "end": end }),
    ));
    let over = HeldState::of(&events).expect("a place");
    assert_eq!(over.submission.verdict, Some(landed));
    assert!(matches!(
        over.phase,
        Phase::Over {
            over: Over::Landed { .. },
            ..
        }
    ));
    assert_eq!(over.ends, vec![end.clone()]);
    events.push(event(
        "v1.EndRecorded",
        LAUNCHED + 21,
        json!({ "key": key, "end": end }),
    ));
    assert_eq!(
        HeldState::of(&events).expect("a place").ends,
        vec![end],
        "an end recorded again stands once by its key"
    );

    // Tidied, it stays while an end of it is pending, its agents not
    // live; its pending recipients read again.
    events.push(begun(
        "tidy/9",
        json!({"act": "tidy"}),
        LAUNCHED + 30,
        json!({}),
    ));
    events.push(outcome(
        "v1.TidyEnded",
        "tidy/9",
        LAUNCHED + 31,
        json!({
            "removed": true,
            "branches_kept": [],
            "terminals_tidied": [],
        }),
    ));
    events.push(event(
        "v1.PlaceTidied",
        LAUNCHED + 31,
        json!({
            "over": "landed",
            "commit": "9fceb02d0ae598e95dc970b74767f19372d61af8",
            "tidied_at": LAUNCHED + 31,
            "pending_for": ["caller"],
            "stopped": [0],
        }),
    ));
    events.push(event(
        "v1.TidiedPending",
        LAUNCHED + 32,
        json!({ "pending_for": ["ops"] }),
    ));
    let tidied = HeldState::of(&events).expect("a place");
    assert!(matches!(
        &tidied.phase,
        Phase::Tidied { at, pending_for, .. } if *at == LAUNCHED + 31 && pending_for == &["ops".to_string()]
    ));
}

#[test]
fn the_fold_gives_a_statechart_its_ticks_and_answers() {
    let chart = ChartHeld {
        state: ObjectHeld::default(),
        template: Material::named("6".repeat(64)),
        answers: vec![],
        stages: Default::default(),
        words: Some("Go on.".into()),
        over: false,
        decisions: vec![],
    };
    let mut launch = launch();
    if let Event::LaunchAsked(asked) = &mut launch {
        let mut json = serde_json::to_value(&*asked).unwrap();
        json["chart"] = serde_json::to_value(&chart).unwrap();
        *asked = serde_json::from_value(json).unwrap();
    }
    let mut events = vec![launch];
    events.push(event(
        "v1.ChartTicked",
        LAUNCHED + 10,
        json!({
            "state": {"regions": {"main": "code"}, "entered_at": {"main": LAUNCHED + 10}},
            "over": false,
            "due": false,
            "done": false,
            "entered": [{"path": "code", "entry": 1, "words_taken": true}],
            "stages": [StageHeld::not_reached("code/1")],
        }),
    ));
    let ticked = HeldState::of(&events).expect("a place");
    let held_chart = ticked.chart.clone().expect("a chart");
    assert_eq!(held_chart.words, None, "the words its sessions took");
    assert_eq!(
        held_chart.stages.get("code").map(|stage| stage.entry),
        Some(1)
    );
    assert_eq!(ticked.stages.len(), 3);
    assert_eq!(ticked.stages[2].name, "code/1");
    assert_eq!(ticked.stages[2].since, Some(LAUNCHED + 10));

    // An answer given a decision is kept by its id, with who gave it and
    // when.
    events.push(event(
        "v1.AnswerGiven",
        LAUNCHED + 20,
        json!({ "request": request(2), "question": "main", "words": "retry", "by": "ops", "id": "main#1" }),
    ));
    let answered = HeldState::of(&events).expect("a place");
    assert_eq!(
        answered.chart.expect("a chart").answers,
        vec![AnswerGiven {
            id: "main#1".into(),
            region: "main".into(),
            answer: "retry".into(),
            by: "ops".into(),
            at: LAUNCHED + 20,
        }]
    );
}

#[test]
fn the_fold_keeps_each_effect_open_until_its_outcome() {
    // An effect begun stands open by its key from its beginning.
    let mut events = made();
    events.push(begun(
        "submit/5",
        json!({"act": "submit", "submit": 1}),
        LAUNCHED + 10,
        json!({}),
    ));
    let open = HeldState::of(&events).expect("a place");
    assert_eq!(
        open.effects.get("submit/5").map(|effect| effect.begun),
        Some(LAUNCHED + 10)
    );

    // Its key begun again changes nothing; an outcome of a key that is
    // not open changes nothing.
    let again = {
        let mut again = events.clone();
        again.push(begun(
            "submit/5",
            json!({"act": "submit", "submit": 1}),
            LAUNCHED + 11,
            json!({}),
        ));
        again.push(outcome(
            "v1.Submitted",
            "submit/9",
            LAUNCHED + 12,
            json!({ "id": "8" }),
        ));
        HeldState::of(&again).expect("a place")
    };
    assert_eq!(again, open);

    // Its failure ends it, in its words, and nothing more of it is taken.
    events.push(outcome(
        "v1.EffectFailed",
        "submit/5",
        LAUNCHED + 13,
        json!({ "words": "the merge queue did not answer" }),
    ));
    events.push(outcome(
        "v1.Submitted",
        "submit/5",
        LAUNCHED + 14,
        json!({ "id": "7" }),
    ));
    let ended = HeldState::of(&events).expect("a place");
    assert!(ended.effects.is_empty());
    assert_eq!(ended.submission.id, None, "no outcome after its failure");
}

#[test]
fn the_fold_opens_ends_and_marks_each_wait_and_reads_the_waiting_move() {
    let mut events = made();
    let waiting = Waiting {
        on: WaitingOn {
            act: Act::Retry,
            stage: Some("code".into()),
            why: Waits::Answer,
            since: Some(LAUNCHED + 10),
            words: Some("Which base?".into()),
            open_until: None,
            closed: None,
        },
        stalled: false,
    };
    events.push(event(
        "v1.WaitingRead",
        LAUNCHED + 10,
        json!({ "waiting": waiting, "moved": false }),
    ));
    events.push(event(
        "v1.WaitOpened",
        LAUNCHED + 10,
        json!({ "span": "53995c3f42cd8ad8", "on": "caller", "move": "a retry of code", "stage": "code", "since": LAUNCHED + 10, "held": false, "stalled": false }),
    ));
    let opened = HeldState::of(&events).expect("a place");
    assert_eq!(opened.waiting, Some(waiting));
    assert_eq!(opened.waits.len(), 1);
    events.push(event(
        "v1.WaitMarked",
        LAUNCHED + 11,
        json!({ "span": "53995c3f42cd8ad8", "held": true, "stalled": false }),
    ));
    let marked = HeldState::of(&events).expect("a place");
    assert!(marked.waits[0].held && !marked.waits[0].stalled);
    // The mark sets its two facts on the wait alone, keeping the rest.
    assert_eq!(marked.waits[0].on, opened.waits[0].on);
    assert_eq!(marked.waits[0].since, opened.waits[0].since);
    events.push(event(
        "v1.WaitEnded",
        LAUNCHED + 12,
        json!({ "span": "53995c3f42cd8ad8" }),
    ));
    events.push(event(
        "v1.WaitingRead",
        LAUNCHED + 12,
        json!({ "moved": true }),
    ));
    let ended = HeldState::of(&events).expect("a place");
    assert!(ended.waits.is_empty());
    assert_eq!(ended.waiting, None);
    assert!(
        ended.holds.iter().all(|hold| hold.on != HoldOn::Waiting),
        "a hold on the waiting move goes with the move"
    );
}
