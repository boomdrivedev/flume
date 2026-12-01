//! The fold of a place's events, as units: each event's meaning, each
//! event held to its JSON Schema as the store holds it (design 1, 3, 5).

use crate::round_trip::held;
use crate::*;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// The place's id in the store, its trace's.
const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

/// When the launch asked.
const LAUNCHED: Seconds = 1_764_494_100;

/// The fields of an event beside its parts, from `value`, an object.
fn fields(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(fields) => fields,
        _ => Map::new(),
    }
}

/// The event `name` of the place at `at`, with its `own` fields and the
/// `parts` it sets, held to its schema.
fn event(name: &str, at: Seconds, own: Value, parts: Parts) -> Event {
    let event = place_event(name, PLACE, at, fields(own), &parts)
        .unwrap_or_else(|why| panic!("{name}: {why}"));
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

/// The launch's request of the place, its trace named.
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
        }),
        Parts {
            trace: Some(TraceHeld {
                trace: PLACE.into(),
                span: "b7ad6b7169203331".into(),
                from: LAUNCHED,
                ended: None,
            }),
            ..Parts::default()
        },
    )
}

/// The side effect `act` begun under the key `key`.
fn begun(key: &str, act: Value, at: Seconds, parts: Parts) -> Event {
    let mut effect = fields(act);
    effect.insert("key".into(), json!(key));
    event("v1.EffectBegun", at, json!({ "effect": effect }), parts)
}

/// The outcome `name` of the effect `key`.
fn outcome(name: &str, key: &str, at: Seconds, parts: Parts) -> Event {
    event(name, at, json!({ "effect": key }), parts)
}

/// The place made: its launch's request, its make begun, and made.
fn made() -> Vec<Event> {
    vec![
        launch(),
        begun(
            "make/1",
            json!({"act": "make"}),
            LAUNCHED + 1,
            Parts::default(),
        ),
        outcome(
            "v1.PlaceMade",
            "make/1",
            LAUNCHED + 2,
            Parts {
                phase: Some(Phase::Live),
                ..Parts::default()
            },
        ),
    ]
}

/// The fixture's start of the stage `code`, its first.
fn start() -> StartHeld {
    let mut start = held().stages[0].start.clone().expect("a start");
    start.n = 1;
    start.live = false;
    start.begun_at = None;
    start.span = Some("00f067aa0ba902b7".into());
    start
}

/// The stage `code` as `state`, its start `start`.
fn code(state: StageState, start: Option<StartHeld>, end: Option<StageEnd>) -> StageSet {
    StageSet {
        index: 0,
        stage: StageHeld {
            state,
            starts: 1,
            start,
            end,
            ..StageHeld::not_reached("code")
        },
    }
}

/// The stage `code` set as `state` by its start.
fn stages(state: StageState, start: StartHeld, end: Option<StageEnd>) -> Option<Vec<StageSet>> {
    Some(vec![code(state, Some(start), end)])
}

#[test]
fn the_fold_makes_a_place_from_its_launch() {
    // The launch's request makes the place making, by the command named,
    // with its record, its priority and its bound, each stage not reached
    // (design 1).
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

    // Made, it is live; its readiness ran, it holds each step's words.
    let mut events = made();
    let place = HeldState::of(&events).expect("a place");
    assert_eq!(place.phase, Phase::Live);
    let readiness = Readiness {
        steps: vec![ReadyStep {
            step: "devenv".into(),
            passed: true,
            words: "ready".into(),
        }],
    };
    events.push(begun(
        "ready/1",
        json!({"act": "ready"}),
        LAUNCHED + 3,
        Parts::default(),
    ));
    events.push(outcome(
        "v1.ReadinessRan",
        "ready/1",
        LAUNCHED + 4,
        Parts {
            readiness: Some(readiness.clone()),
            ..Parts::default()
        },
    ));
    let ready = HeldState::of(&events).expect("a place");
    assert_eq!(ready.readiness, readiness);

    // A second launch's request changes nothing, and an event of a place
    // with no launch makes none.
    let mut again = events.clone();
    again.push(launch());
    assert_eq!(HeldState::of(&again), Some(ready.clone()));
    assert_eq!(HeldState::of(&events[1..]), None);

    // Every since-time is its event's `at`: the stage the start set in
    // motion stands so since the event, read again since its own.
    events.push(begun(
        "start/1",
        start_effect(),
        LAUNCHED + 10,
        Parts {
            stages: stages(StageState::Starting, start(), None),
            current: Some(0),
            ..Parts::default()
        },
    ));
    let starting = HeldState::of(&events).expect("a place");
    assert_eq!(starting.stages[0].since, Some(LAUNCHED + 10));
    let mut again = code(StageState::Starting, Some(start()), None);
    again.stage.since = starting.stages[0].since;
    events.push(event(
        "v1.AgentRead",
        LAUNCHED + 20,
        json!({}),
        Parts {
            stages: Some(vec![again]),
            ..Parts::default()
        },
    ));
    let read = HeldState::of(&events).expect("a place");
    assert_eq!(
        read.stages[0].since,
        Some(LAUNCHED + 10),
        "a stage whose state did not change keeps the since its act read"
    );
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
        "account": "work-2",
        "mode": "careful",
        "effort": "high",
        "settings": start.settings.digest(),
    })
}

#[test]
fn the_fold_gives_each_stage_its_starts_and_its_end() {
    let mut events = made();
    let mut start = start();
    events.push(begun(
        "start/1",
        start_effect(),
        LAUNCHED + 10,
        Parts {
            stages: stages(StageState::Starting, start.clone(), None),
            current: Some(0),
            ..Parts::default()
        },
    ));
    let starting = HeldState::of(&events).expect("a place");
    let stage = &starting.stages[0];
    assert_eq!(stage.state, StageState::Starting);
    let held_start = stage.start.as_ref().expect("its start");
    assert_eq!(held_start.identity, start.identity);
    assert_eq!(held_start.span, start.span);
    assert_eq!(held_start.account, start.account);
    assert_eq!(held_start.start_record.mode, start.start_record.mode);
    let Some(OpenEffect {
        act:
            EffectAct::Start {
                identity,
                span,
                account,
                mode,
                effort,
                ..
            },
        ..
    }) = starting.effects.get("start/1")
    else {
        panic!("the start is no effect open: {:?}", starting.effects);
    };
    assert_eq!(identity, &start.identity);
    assert_eq!(Some(span), start.span.as_ref());
    assert_eq!(account.as_deref(), Some("work-2"));
    assert_eq!(mode.as_deref(), Some("careful"));
    assert_eq!(effort.as_deref(), Some("high"));

    // Its agent started, read begun, its prompt received and its record
    // read, each sets what its act set.
    start.live = true;
    events.push(outcome(
        "v1.AgentStarted",
        "start/1",
        LAUNCHED + 11,
        Parts {
            stages: stages(StageState::Started, start.clone(), None),
            terminals: Some(vec![ProfileHeld {
                profile: "herdr".into(),
                from: NamedBy::Neither,
            }]),
            ..Parts::default()
        },
    ));
    start.prompt.received_at = Some(LAUNCHED + 12);
    events.push(event(
        "v1.PromptReceived",
        LAUNCHED + 12,
        json!({}),
        Parts {
            stages: stages(StageState::Started, start.clone(), None),
            ..Parts::default()
        },
    ));
    start.record = Some("4c3b".into());
    events.push(event(
        "v1.AgentRecorded",
        LAUNCHED + 13,
        json!({}),
        Parts {
            stages: stages(StageState::Started, start.clone(), None),
            ..Parts::default()
        },
    ));
    start.begun_at = Some(LAUNCHED + 14);
    events.push(event(
        "v1.AgentRead",
        LAUNCHED + 14,
        json!({}),
        Parts {
            stages: stages(StageState::Begun, start.clone(), None),
            ..Parts::default()
        },
    ));
    let begun_place = HeldState::of(&events).expect("a place");
    assert!(begun_place.effects.is_empty(), "the start ended");
    let stage = &begun_place.stages[0];
    assert_eq!(stage.state, StageState::Begun);
    assert_eq!(stage.since, Some(LAUNCHED + 14));
    let held_start = stage.start.as_ref().expect("its start");
    assert!(held_start.live);
    assert_eq!(held_start.prompt.received_at, Some(LAUNCHED + 12));
    assert_eq!(held_start.record.as_deref(), Some("4c3b"));
    assert_eq!(held_start.begun_at, Some(LAUNCHED + 14));
    assert_eq!(begun_place.terminals.len(), 1);

    // A move between accounts, a start begun unsettled and one that did
    // not carry its conversation are kept in order.
    let held = held();
    events.push(event(
        "v1.AccountMoved",
        LAUNCHED + 15,
        json!({}),
        Parts {
            moves: Some(held.moves.clone()),
            ..Parts::default()
        },
    ));
    events.push(event(
        "v1.StartUnsettled",
        LAUNCHED + 16,
        json!({}),
        Parts {
            unsettled: Some(held.unsettled.clone()),
            ..Parts::default()
        },
    ));
    events.push(event(
        "v1.StartUncarried",
        LAUNCHED + 17,
        json!({}),
        Parts {
            uncarried: Some(held.uncarried.clone()),
            ..Parts::default()
        },
    ));

    // It delivered, its end is recorded once by its key, and its agent
    // was closed.
    let end = StageEnd {
        head: Some(Revision::new("c3")),
        ..StageEnd::default()
    };
    start.live = false;
    let ended = EndHeld {
        of: EndOf::Stage {
            stage: "code".into(),
            start: 1,
            state: StageState::Delivered,
            quiet_from: None,
            answered: 0,
            end: Box::new(end.clone()),
        },
        read_at: LAUNCHED + 18,
        deliveries: vec![],
        noticing: vec![],
        answer: None,
        claim: None,
    };
    events.push(event(
        "v1.EndRecorded",
        LAUNCHED + 18,
        json!({ "key": "stage/code/1/delivered", "end": ended }),
        Parts {
            stages: stages(StageState::Delivered, start.clone(), Some(end.clone())),
            ..Parts::default()
        },
    ));
    events.push(begun(
        "close/1",
        json!({"act": "close", "stage": "code", "start": 1}),
        LAUNCHED + 19,
        Parts::default(),
    ));
    events.push(outcome(
        "v1.AgentClosed",
        "close/1",
        LAUNCHED + 20,
        Parts::default(),
    ));
    let delivered = HeldState::of(&events).expect("a place");
    assert_eq!(delivered.stages[0].state, StageState::Delivered);
    assert_eq!(delivered.stages[0].end, Some(end));
    assert_eq!(delivered.ends, vec![ended.clone()]);
    assert_eq!(delivered.moves, held.moves);
    assert_eq!(delivered.unsettled, held.unsettled);
    assert_eq!(delivered.uncarried, held.uncarried);
    assert!(delivered.effects.is_empty());
    events.push(event(
        "v1.EndRecorded",
        LAUNCHED + 21,
        json!({ "key": "stage/code/1/delivered", "end": ended }),
        Parts::default(),
    ));
    assert_eq!(
        HeldState::of(&events).expect("a place").ends.len(),
        1,
        "an end is kept once by its key"
    );
}

#[test]
fn the_fold_keeps_each_request_and_its_id() {
    let mut events = made();
    let names = [
        ("v1.RetryAsked", json!({"stage": "code", "words": "again"})),
        ("v1.StopAsked", json!({"stage": "code"})),
        ("v1.FinishAsked", json!({"stage": "code"})),
        (
            "v1.HibernateAsked",
            json!({"stage": "code", "force": false}),
        ),
        ("v1.ResumeAsked", json!({"stage": "code", "words": null})),
        (
            "v1.AnswerGiven",
            json!({"question": "stage/code/1/ended-short", "words": "both", "by": "ops"}),
        ),
        (
            "v1.MessageAsked",
            json!({"words": "the base moved", "by": null}),
        ),
        (
            "v1.HoldAsked",
            json!({"on": "submission", "put": true, "words": "until the release", "bound": null}),
        ),
        ("v1.PriorityAsked", json!({"given": 7})),
        (
            "v1.NeedsSaid",
            json!({"stage": "code", "start": 1, "words": "which?", "needs": "needs_answer", "addressee": null}),
        ),
        ("v1.DropAsked", json!({})),
        ("v1.DoneAsked", json!({})),
        ("v1.TidyAsked", json!({})),
    ];
    let hold = Hold {
        on: HoldOn::Submission,
        words: Some("until the release".into()),
        since: LAUNCHED + 30,
        bound: None,
        lapsed: None,
    };
    for (n, (name, own)) in names.iter().enumerate() {
        let mut own = fields(own.clone());
        let id = request(10 + n as u32);
        own.insert("request".into(), json!(id));
        let parts = match *name {
            "v1.HoldAsked" => Parts {
                holds: Some(vec![hold.clone()]),
                ..Parts::default()
            },
            "v1.PriorityAsked" => Parts {
                priority: Some(7),
                ..Parts::default()
            },
            "v1.DropAsked" => Parts {
                phase: Some(Phase::Over {
                    over: Over::Dropped,
                    kept: None,
                }),
                ..Parts::default()
            },
            _ => Parts::default(),
        };
        events.push(event(name, LAUNCHED + 30, Value::Object(own), parts));
    }
    let place = HeldState::of(&events).expect("a place");
    for (n, (name, _)) in names.iter().enumerate() {
        let id = request(10 + n as u32);
        assert!(place.holds_request(&id), "{name}");
        assert_eq!(place.requests[&id], *name);
    }
    assert_eq!(place.holds, vec![hold]);
    assert_eq!(place.priority, 7);
    assert_eq!(
        place.phase,
        Phase::Over {
            over: Over::Dropped,
            kept: None
        }
    );

    // A request whose id the place holds changes nothing, whatever it
    // sets.
    events.push(event(
        "v1.PriorityAsked",
        LAUNCHED + 40,
        json!({"request": request(18), "given": 1}),
        Parts {
            priority: Some(1),
            ..Parts::default()
        },
    ));
    assert_eq!(HeldState::of(&events), Some(place));
}

#[test]
fn the_fold_gives_a_submission_its_ends_and_their_deliveries() {
    let mut events = made();
    let held = held();
    events.push(begun(
        "submit/1",
        json!({"act": "submit", "submit": 1}),
        LAUNCHED + 50,
        Parts {
            submission: Some(SubmissionHeld {
                due: true,
                submitting: true,
                ..SubmissionHeld::default()
            }),
            ..Parts::default()
        },
    ));
    let taken = SubmissionHeld {
        submits: 1,
        id: Some("s-42".into()),
        ..SubmissionHeld::default()
    };
    events.push(outcome(
        "v1.Submitted",
        "submit/1",
        LAUNCHED + 51,
        Parts {
            submission: Some(taken.clone()),
            ..Parts::default()
        },
    ));
    let landed = SubmissionHeld {
        verdict: Some(Verdict::Landed {
            commit: Revision::new("c9"),
            place_removed: false,
            branch_removed: false,
        }),
        ..taken.clone()
    };
    let end = EndHeld {
        of: EndOf::Submission {
            submit: 1,
            verdict: landed.verdict.clone().unwrap(),
        },
        read_at: LAUNCHED + 52,
        deliveries: vec![],
        noticing: vec![],
        answer: None,
        claim: None,
    };
    events.push(event(
        "v1.SubmissionDecided",
        LAUNCHED + 52,
        json!({}),
        Parts {
            submission: Some(landed.clone()),
            phase: Some(Phase::Over {
                over: Over::Landed {
                    commit: Revision::new("c9"),
                },
                kept: None,
            }),
            ends: Some(vec![end.clone()]),
            ..Parts::default()
        },
    ));
    events.push(begun(
        "confirm/1",
        json!({"act": "confirm", "submission": "s-42"}),
        LAUNCHED + 53,
        Parts::default(),
    ));
    events.push(outcome(
        "v1.OutcomeConfirmed",
        "confirm/1",
        LAUNCHED + 54,
        Parts::default(),
    ));
    let noticed = EndHeld {
        noticing: vec![NoticeClaim {
            recipient: "caller".into(),
            at: LAUNCHED + 55,
            sending: false,
        }],
        ..end.clone()
    };
    events.push(begun(
        "deliver/1",
        json!({"act": "deliver", "end": "submission/1/landed", "recipient": "caller"}),
        LAUNCHED + 55,
        Parts::default(),
    ));
    events.push(outcome(
        "v1.EndDelivered",
        "deliver/1",
        LAUNCHED + 55,
        Parts::default(),
    ));
    events.push(begun(
        "notice/1",
        json!({"act": "notice", "end": "submission/1/landed", "recipient": "caller"}),
        LAUNCHED + 55,
        Parts::default(),
    ));
    events.push(outcome(
        "v1.EndNoticed",
        "notice/1",
        LAUNCHED + 56,
        Parts {
            ends: Some(vec![noticed.clone()]),
            ..Parts::default()
        },
    ));
    let over = HeldState::of(&events).expect("a place");
    assert_eq!(over.submission, landed);
    assert_eq!(over.ends, vec![noticed]);

    // A hold that lapsed, a wait opened and ended, a forecast read, a
    // fix launched and ended, a role woken and one not, clues shown, a
    // base place's branch opened, closed and its base taken in.
    events.push(event(
        "v1.HoldLapsed",
        LAUNCHED + 60,
        json!({}),
        Parts {
            holds: Some(held.holds.clone()),
            ..Parts::default()
        },
    ));
    events.push(event(
        "v1.WaitOpened",
        LAUNCHED + 61,
        json!({"span": "53995c3f42cd8ad8"}),
        Parts {
            waits: Some(held.waits.clone()),
            waiting: held.waiting.clone(),
            ..Parts::default()
        },
    ));
    let forecast = ForecastHeld {
        at: LAUNCHED + 62,
        forecast: Forecast::Clear {
            head: Revision::new("c1"),
            onto: Revision::new("c2"),
        },
    };
    events.push(event(
        "v1.ForecastRead",
        LAUNCHED + 62,
        json!({}),
        Parts {
            forecast: Some(forecast.clone()),
            ..Parts::default()
        },
    ));
    events.push(event(
        "v1.RoleUnwoken",
        LAUNCHED + 63,
        json!({}),
        Parts {
            unwoken: Some(BTreeMap::from([(
                "east/ops".into(),
                "no source declares a run for it".into(),
            )])),
            ..Parts::default()
        },
    ));
    events.push(begun(
        "wake/1",
        json!({"act": "wake", "address": "east/ops"}),
        LAUNCHED + 64,
        Parts::default(),
    ));
    events.push(outcome(
        "v1.RoleWoken",
        "wake/1",
        LAUNCHED + 65,
        Parts {
            unwoken: Some(BTreeMap::new()),
            ..Parts::default()
        },
    ));
    events.push(begun(
        "show/1",
        json!({"act": "show"}),
        LAUNCHED + 66,
        Parts::default(),
    ));
    events.push(outcome(
        "v1.CluesShown",
        "show/1",
        LAUNCHED + 66,
        Parts {
            shown: Some("code is working".into()),
            ..Parts::default()
        },
    ));
    for (n, (act, name)) in [
        (
            json!({"act": "open-branch", "branch": "train/spring"}),
            "v1.BranchOpened",
        ),
        (
            json!({"act": "close-branch", "branch": "train/spring"}),
            "v1.BranchClosed",
        ),
        (json!({"act": "take-in"}), "v1.BaseTakenIn"),
    ]
    .into_iter()
    .enumerate()
    {
        let key = format!("{}/{}", act["act"].as_str().unwrap(), n + 1);
        events.push(begun(&key, act, LAUNCHED + 67, Parts::default()));
        events.push(outcome(name, &key, LAUNCHED + 68, Parts::default()));
    }
    events.push(begun(
        "launch-fix/1",
        json!({"act": "launch-fix", "number": 1, "name": "spring-1"}),
        LAUNCHED + 69,
        Parts {
            fixes: Some(vec![fix(FixEnded::Live)]),
            ..Parts::default()
        },
    ));
    events.push(outcome(
        "v1.FixLaunched",
        "launch-fix/1",
        LAUNCHED + 70,
        Parts::default(),
    ));
    events.push(event(
        "v1.FixEnded",
        LAUNCHED + 71,
        json!({}),
        Parts {
            fixes: Some(vec![fix(FixEnded::Dropped)]),
            ..Parts::default()
        },
    ));
    events.push(event(
        "v1.WaitEnded",
        LAUNCHED + 72,
        json!({"span": "53995c3f42cd8ad8"}),
        Parts {
            waits: Some(vec![]),
            cleared: vec!["waiting".into()],
            ..Parts::default()
        },
    ));
    let read = HeldState::of(&events).expect("a place");
    assert_eq!(read.holds, held.holds);
    assert!(read.waits.is_empty(), "the wait ended");
    assert_eq!(read.waiting, None);
    assert_eq!(read.forecast, Some(forecast));
    assert!(read.unwoken.is_empty(), "the role was woken");
    assert_eq!(read.shown.as_deref(), Some("code is working"));
    assert_eq!(read.fixes, vec![fix(FixEnded::Dropped)]);
    assert!(read.effects.is_empty());

    // Gone from its host, tidied, then removed: the fold gives the place
    // no more, its events kept.
    events.push(event(
        "v1.PlaceGone",
        LAUNCHED + 80,
        json!({}),
        Parts {
            phase: Some(Phase::Gone {
                over: Over::Done,
                at: Some(LAUNCHED + 80),
            }),
            ..Parts::default()
        },
    ));
    events.push(begun(
        "tidy/1",
        json!({"act": "tidy"}),
        LAUNCHED + 81,
        Parts::default(),
    ));
    let tidied = Phase::Tidied {
        over: Over::Done,
        at: LAUNCHED + 82,
        pending_for: vec!["caller".into()],
    };
    events.push(outcome(
        "v1.PlaceTidied",
        "tidy/1",
        LAUNCHED + 82,
        Parts {
            phase: Some(tidied.clone()),
            ..Parts::default()
        },
    ));
    assert_eq!(HeldState::of(&events).expect("a place").phase, tidied);
    events.push(event(
        "v1.PlaceRemoved",
        LAUNCHED + 90,
        json!({}),
        Parts::default(),
    ));
    assert_eq!(HeldState::of(&events), None);
}

/// The base place's fix 1, ended as `ended`.
fn fix(ended: FixEnded) -> BaseFix {
    BaseFix {
        number: 1,
        name: "spring-1".into(),
        place: PlaceId::new("/data/flume/places/mend--spring-1").into(),
        cause: FixCause::Forecast {
            head: Revision::new("c1"),
            onto: Revision::new("c2"),
        },
        launched: LAUNCHED + 69,
        ended,
    }
}

#[test]
fn the_fold_gives_a_statechart_its_ticks_and_answers() {
    let mut events = made();
    let chart = held_chart();
    events.push(event(
        "v1.ChartTicked",
        LAUNCHED + 100,
        json!({}),
        Parts {
            chart: Some(chart.clone()),
            ..Parts::default()
        },
    ));
    let mut session = held().stages[0].clone();
    session.name = "stages.test#1/1".into();
    session.session = Some(ChartSession {
        stage: "stages.test".into(),
        entry: 1,
        n: 1,
        file: Some("personas/a.md".into()),
        declared: Stage::default().into(),
    });
    events.push(event(
        "v1.ChartSessionsRecorded",
        LAUNCHED + 101,
        json!({}),
        Parts {
            stages: Some(vec![StageSet {
                index: 2,
                stage: session.clone(),
            }]),
            ..Parts::default()
        },
    ));
    let mut answered = chart.clone();
    answered.answers = vec![AnswerGiven {
        id: "stages#1".into(),
        region: "stages".into(),
        answer: "retry".into(),
        by: "operator".into(),
        at: LAUNCHED + 102,
    }];
    events.push(event(
        "v1.AnswerGiven",
        LAUNCHED + 102,
        json!({"request": request(40), "question": "stages#1", "words": "retry", "by": "operator"}),
        Parts {
            chart: Some(answered.clone()),
            ..Parts::default()
        },
    ));
    let place = HeldState::of(&events).expect("a place");
    assert_eq!(place.chart, Some(answered));
    assert_eq!(
        place.stages.len(),
        3,
        "the session follows the kind's stages"
    );
    assert_eq!(place.stages[2].session, session.session);
    assert_eq!(place.stages[2].since, Some(LAUNCHED + 101));
}

/// A statechart's run as its place holds it: the engine's state, its
/// template, a stage's entry and a decision standing.
fn held_chart() -> ChartHeld {
    ChartHeld {
        state: ObjectHeld {
            regions: BTreeMap::from([("stages".into(), "test".into())]),
            entered_at: BTreeMap::from([("stages".into(), LAUNCHED)]),
            counters: BTreeMap::new(),
            applied: vec![],
            set_aside: BTreeMap::new(),
        },
        template: "[kinds.stage]\nversion = 1\n".into(),
        answers: vec![],
        stages: BTreeMap::from([(
            "stages.test".into(),
            ChartStageHeld {
                entry: 1,
                send_backs: 0,
            },
        )]),
        words: None,
        over: false,
        decisions: vec![DecisionHeld {
            region: "stages".into(),
            state: "test".into(),
            kind: "approve".into(),
            answers: vec!["retry".into(), "go".into()],
            shows: vec![],
            since: Some(LAUNCHED),
        }],
    }
}

#[test]
fn the_fold_keeps_each_effect_open_until_its_outcome() {
    // An effect begun is open by its key until its outcome or its failure;
    // a second beginning of an open key changes nothing, and an outcome of
    // a key that is not open changes nothing, whatever it sets (design 5).
    let mut events = made();
    events.push(begun(
        "start/1",
        start_effect(),
        LAUNCHED + 10,
        Parts {
            stages: stages(StageState::Starting, start(), None),
            ..Parts::default()
        },
    ));
    let open = HeldState::of(&events).expect("a place");
    assert_eq!(open.effects.keys().collect::<Vec<_>>(), ["start/1"]);
    assert_eq!(open.effects["start/1"].begun, LAUNCHED + 10);

    let mut again = events.clone();
    again.push(begun(
        "start/1",
        start_effect(),
        LAUNCHED + 11,
        Parts {
            priority: Some(9),
            ..Parts::default()
        },
    ));
    assert_eq!(HeldState::of(&again), Some(open.clone()));

    let mut stray = events.clone();
    stray.push(outcome(
        "v1.AgentStarted",
        "start/2",
        LAUNCHED + 12,
        Parts {
            priority: Some(9),
            ..Parts::default()
        },
    ));
    assert_eq!(HeldState::of(&stray), Some(open.clone()));

    events.push(event(
        "v1.EffectFailed",
        LAUNCHED + 13,
        json!({"effect": "start/1", "words": "the terminal refused"}),
        Parts {
            stages: Some(vec![code(StageState::NeverBegun, Some(start()), None)]),
            ..Parts::default()
        },
    ));
    let failed = HeldState::of(&events).expect("a place");
    assert!(failed.effects.is_empty());
    assert_eq!(failed.stages[0].state, StageState::NeverBegun);
    events.push(outcome(
        "v1.AgentStarted",
        "start/1",
        LAUNCHED + 14,
        Parts {
            priority: Some(9),
            ..Parts::default()
        },
    ));
    assert_eq!(
        HeldState::of(&events),
        Some(failed),
        "an outcome after its failure changes nothing"
    );
}
