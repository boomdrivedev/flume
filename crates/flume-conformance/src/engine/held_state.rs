//! A place's state, built from its events in flume's store: the launch's
//! request before its make, a restart that reads each place again from its
//! events, the trace and each wait as events, and acts decided in turn
//! (each-place-is-a-state-machine-built-from-its-events).

use super::repeating_stages::GROUPS;
use super::statecharts::{one, one_stage, ON_PASSED};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use serde_json::json;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "held state: a make that is refused leaves the place's request, its make begun and the make's failure, and the place gone",
            cites: &["2", "17", "76"],
            run: a_make_that_is_refused,
        },
        Scenario {
            name: "held state: a settle reads code's prompt received, and another after it reads code begun and its agent stopped with nothing made and ends it lost; code stays lost",
            cites: &["35", "38", "75", "103"],
            run: a_receipt_read_before_another_settle_ended_the_start,
        },
        Scenario {
            name: "held state: the host restarts while code works, the place read whole from its events, the stage lost, and no agent started until a caller retries",
            cites: &["S12", "45", "48", "77"],
            run: the_host_restarts_while_code_works,
        },
        Scenario {
            name: "held state: a launch's request names the place's trace, its place's span and the launch's time, and the place's id in flume's store is the trace's",
            cites: &["217"],
            run: a_launch_names_the_trace,
        },
        Scenario {
            name: "held state: the event that begins a start names its span before the agent seam is asked for its command",
            cites: &["217", "219"],
            run: a_starts_span_before_its_command,
        },
        Scenario {
            name: "held state: a place's events with a trace, a start's span, a start asking since a time and two open waits read back the same, and one naming none reads with none and its own trace",
            cites: &["217", "102"],
            run: the_trace_round_trips,
        },
        Scenario {
            name: "held state: a place waiting on its caller opens one wait with its span and whom it waits on, and the caller's retry ends that span",
            cites: &["217"],
            run: a_wait_opened_and_ended,
        },
        Scenario {
            name: "held state: a statechart place whose stage recorded its sessions, read by an engine built anew after a restart, settles from the same engine state, starting no session twice and performing no effect already proven",
            cites: &["74", "76", "176"],
            run: a_restart_between_two_settles,
        },
        Scenario {
            name: "held state: a change@2 place, its kind no statechart, settled across a restart while its code stage repeats, runs its next repetition, verify and its submission as before, holding no statechart and no session and ticked never",
            cites: &["21", "140", "177", "S77"],
            run: a_change_2_place_across_the_release,
        },
    ]
}

fn a_make_that_is_refused(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    world.place.occupy(&id.0);
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains(&id.0),
        "the refusal names not the location: {reason}"
    );
    let gone = world
        .engine
        .every_place()
        .into_iter()
        .find(|held| held.place.id == id)
        .ok_or("flume's store gives no place")?;
    ensure!(
        matches!(gone.phase, Phase::Gone { .. }),
        "the place is not gone: {:?}",
        gone.phase
    );
    let store_id = gone.store_id().ok_or("no trace")?.to_string();
    ensure_eq!(
        world.drive.names(&store_id),
        vec![
            "v1.LaunchAsked",
            "v1.EffectBegun",
            "v1.EffectFailed",
            "v1.PlaceGone",
            "v1.TraceEnded"
        ],
        "the place's events"
    );
    Ok(())
}

fn a_receipt_read_before_another_settle_ended_the_start(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let code = World::identity("fix", "one", "code", 1);
    world.agent.receives_at(&code, Some(2));
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Started),
        "code once launched, its prompt sent and not read received"
    );
    // The agent takes its prompt and its session ends with nothing made;
    // flume host takes the two settles in turn.
    world.agent.receives_at(&code, Some(1));
    world.terminal.kill(&code);
    world.settle(&id);
    world.engine().settle(Some(&id));
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code once both settles read it"
    );
    ensure!(
        world
            .held(&id)
            .and_then(|held| held.stages[0].start.clone())
            .is_some_and(|start| !start.live),
        "code's start reads live"
    );
    Ok(())
}

fn the_host_restarts_while_code_works(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.settle(&id);
    let before = world.held(&id).ok_or("no place")?;
    // The host restarts: the terminal no longer holds the agent, and a
    // core built afresh over the same drive store reads the place.
    world.terminal.kill(&code);
    let again = world.engine();
    let read = again.held(&id).ok_or("the place read no more")?;
    ensure_eq!(read, before, "the place as its events give it");
    ensure!(read.place.materials.is_read(), "its materials read");
    again.settle(Some(&id));
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code once the rebuilt core settles"
    );
    let opens = world.terminal.log.count("open");
    again.settle(Some(&id));
    ensure_eq!(
        world.terminal.log.count("open"),
        opens,
        "agents opened before a caller retries"
    );
    Ok(())
}

fn a_launch_names_the_trace(_: &()) -> Outcome {
    let world = World::new();
    let launched_at = world.host.now();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    let store_id = world.store_id(&id);
    let events = world.drive.events(&store_id)?;
    let first = events.first().ok_or("no event")?;
    ensure_eq!(first.name(), "v1.LaunchAsked", "the first event");
    let trace = &first.json()["trace"];
    let digits = |value: &serde_json::Value, count: usize| {
        value
            .as_str()
            .is_some_and(|text| text.len() == count && text.chars().all(|c| c.is_ascii_hexdigit()))
    };
    ensure!(digits(&trace["trace"], 32), "the trace's id: {trace}");
    ensure!(digits(&trace["span"], 16), "the place's span: {trace}");
    ensure_eq!(
        trace["from"],
        serde_json::json!(launched_at),
        "the launch's time"
    );
    ensure_eq!(
        trace["trace"].as_str(),
        Some(store_id.as_str()),
        "the place's id in flume's store"
    );
    Ok(())
}

fn a_starts_span_before_its_command(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    // As the agent seam is asked for the start's command, the start's
    // beginning, naming its span, is already in the store.
    let seen = Arc::new(Mutex::new(None));
    {
        let (drive, seen) = (world.drive.clone(), seen.clone());
        world.agent.at_next_command(move || {
            let begun = drive.places().ok().and_then(|places| {
                places.into_iter().find_map(|state| {
                    let store = state.store_id()?.to_string();
                    let events = drive.events(&store).ok()?;
                    events
                        .iter()
                        .find(|event| {
                            event.name() == "v1.EffectBegun"
                                && event.json()["effect"]["act"] == "start"
                        })
                        .map(|event| event.json()["effect"]["span"].clone())
                })
            });
            *seen.lock().unwrap() = Some(begun);
        });
    }
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let named = seen
        .lock()
        .unwrap()
        .clone()
        .ok_or("the agent seam was not asked")?;
    ensure!(
        named.as_ref().is_some_and(|span| span.is_string()),
        "the start's beginning named no span before its command: {named:?}"
    );
    let events = world.drive.events(&world.store_id(&id))?;
    let begun = events
        .iter()
        .position(|event| {
            event.name() == "v1.EffectBegun" && event.json()["effect"]["act"] == "start"
        })
        .ok_or("no start begun")?;
    let span = events[begun].json()["effect"]["span"].clone();
    let held = world.held(&id).ok_or("no place")?;
    let start = held.stages[0].start.as_ref().ok_or("no start")?;
    ensure_eq!(
        Some(span),
        start.span.clone().map(serde_json::Value::from),
        "the span its start holds"
    );
    let started = events
        .iter()
        .position(|event| event.name() == "v1.AgentStarted")
        .ok_or("no agent started")?;
    ensure!(
        begun < started,
        "the start was begun after its agent started"
    );
    ensure!(
        world.agent.log.count("command") >= 1,
        "the agent seam was not asked for its command"
    );
    Ok(())
}

fn the_trace_round_trips(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    let held = world.held(&id).ok_or("no place")?;
    let start = held.stages[0].start.clone().ok_or("no start")?;
    let now = world.host.now();
    let waits = vec![
        WaitHeld {
            span: "53995c3f42cd8ad8".into(),
            on: WaitParty::Caller,
            for_move: "a retry of code".into(),
            stage: Some("code".into()),
            since: now,
            held: false,
            stalled: false,
        },
        WaitHeld {
            span: "6b221d5bc9e6496c".into(),
            on: WaitParty::Person,
            for_move: "a person's answer to its agent's dialog".into(),
            stage: None,
            since: now,
            held: true,
            stalled: false,
        },
    ];
    let mut facts = vec![flume_core::Commit::of("v1.AgentWatched")
        .with("index", 0)
        .with("stage", "code")
        .with("start", start.n)
        .with("asking_since", now)
        .with("last_head", &start.last_head)
        .with("last_head_move", start.last_head_move)
        .with_some("first_quiet", start.first_quiet)
        .with("past_limit", start.past_limit)];
    for wait in held.waits.iter() {
        facts.push(flume_core::Commit::of("v1.WaitEnded").with("span", &wait.span));
    }
    for wait in &waits {
        facts.push(
            flume_core::Commit::of("v1.WaitOpened")
                .with("span", &wait.span)
                .with("on", wait.on)
                .with("move", &wait.for_move)
                .with_some("stage", wait.stage.as_ref())
                .with("since", wait.since)
                .with("held", wait.held)
                .with("stalled", wait.stalled),
        );
    }
    world.commit_facts(&id, facts);
    let mut held = held;
    held.waits = waits;
    if let Some(start) = held.stages[0].start.as_mut() {
        start.asking_since = Some(now);
    }
    let read = world.engine().held(&id).ok_or("no place read back")?;
    ensure_eq!(read.trace, held.trace, "the trace");
    ensure_eq!(read.waits, held.waits, "the waits");
    ensure_eq!(read.stages[0].start, held.stages[0].start, "the start");
    let events = world.drive.events(&world.store_id(&id))?;
    ensure!(
        HeldState::of(&events).is_some_and(|folded| folded.waits == held.waits),
        "the fold of the place's events gives not its waits"
    );
    // A place whose events are its launch's request alone names no
    // start's span, no asking and no wait.
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let bare = World::id("fix", "two");
    world.set_phase(
        &bare,
        Phase::Making {
            by: "flume launch".into(),
        },
    );
    let read = world.held(&bare).ok_or("no second place")?;
    ensure!(
        read.waits.is_empty(),
        "a place naming no wait reads with one"
    );
    ensure!(
        read.stages[0]
            .start
            .as_ref()
            .is_none_or(|start| start.span.is_none() && start.asking_since.is_none()),
        "a place naming no span reads with one"
    );
    // Its trace is the one its launch's request names, and not the first
    // place's.
    let asked = world
        .drive
        .events(&world.store_id(&bare))?
        .iter()
        .find(|event| event.name() == "v1.LaunchAsked")
        .map(Event::json)
        .ok_or("no launch's request")?;
    ensure_eq!(
        read.trace.as_ref().map(|trace| json!(trace)),
        Some(asked["trace"].clone()),
        "the second place's trace"
    );
    ensure!(
        read.trace != held.trace,
        "the second place reads the first's trace"
    );
    Ok(())
}

fn a_wait_opened_and_ended(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    world
        .terminal
        .kill(&World::identity("build", "one", "work", 1));
    world.settle(&id);
    let waits = world.held(&id).ok_or("no place")?.waits;
    let wait = waits
        .iter()
        .find(|wait| wait.on == WaitParty::Caller)
        .ok_or("no wait on the caller opened")?
        .clone();
    let named = |name: &str| -> Result<Vec<String>, String> {
        Ok(world
            .drive
            .events(&world.store_id(&id))?
            .iter()
            .filter(|event| event.name() == name)
            .filter_map(|event| event.json()["span"].as_str().map(str::to_string))
            .collect())
    };
    ensure_eq!(
        named("v1.WaitOpened")?
            .iter()
            .filter(|span| **span == wait.span)
            .count(),
        1,
        "the events opening the wait"
    );
    let opened = world
        .drive
        .events(&world.store_id(&id))?
        .iter()
        .find(|event| event.name() == "v1.WaitOpened" && event.json()["span"] == wait.span.as_str())
        .map(Event::json)
        .ok_or("no event opened the wait")?;
    ensure_eq!(
        (
            &opened["on"],
            &opened["move"],
            &opened["stage"],
            &opened["since"]
        ),
        (
            &json!("caller"),
            &json!(wait.for_move),
            &json!(wait.stage),
            &json!(wait.since)
        ),
        "whom the wait's opening names, its move, its stage and since when"
    );
    ensure!(
        !named("v1.WaitEnded")?.contains(&wait.span),
        "the wait ended before the caller retried"
    );
    let retried = world.answered(
        world
            .engine
            .retry(&id, flume_core::Retry::Current, None, false),
    );
    ensure!(
        retried.refusal().is_none(),
        "the retry was refused: {retried:?}"
    );
    ensure!(
        named("v1.WaitEnded")?.contains(&wait.span),
        "no event ended the wait's span"
    );
    Ok(())
}

fn a_restart_between_two_settles(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![one(&one_stage(false, "stage", ON_PASSED), listed(2))],
    );
    launched(&world.engine.launch(&launch("one", "a", Some("the work"))))?;
    let id = World::id("one", "a");
    let before = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(before.stages.len(), 2, "sessions recorded");
    let chart = before
        .chart
        .clone()
        .ok_or("the place holds no statechart")?;
    world.host.restart();
    let rebuilt = world.engine();
    let read = world.kinds.log.count("read_statechart");
    rebuilt.settle(Some(&id));
    ensure!(
        world.kinds.log.count("read_statechart") > read,
        "the settle after the restart did not read the statechart back"
    );
    let after = world.held(&id).ok_or("the place's held state was lost")?;
    let next = after.chart.clone().ok_or("the statechart was lost")?;
    ensure_eq!(next.state, chart.state, "the engine's state");
    ensure_eq!(next.stages, chart.stages, "the stages' entries");
    ensure_eq!(after.stages.len(), 2, "sessions recorded");
    ensure_eq!(
        after
            .stages
            .iter()
            .map(|stage| stage.starts)
            .collect::<Vec<_>>(),
        vec![1, 1],
        "each session's starts"
    );
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    Ok(())
}

fn a_change_2_place_across_the_release(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    launched(
        &world
            .engine
            .launch(&launch("change@2", "plan", Some("plan it"))),
    )?;
    let id = World::id("change", "plan");
    world.settle(&id);
    world.tick_groups("change/plan", "plan", GROUPS, 0);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code's first repetition"
    );
    // Its held state names none of a statechart's fields, and reads back
    // the same.
    let held = world.held(&id).ok_or("the place holds no state")?;
    let mut json = serde_json::to_value(&held).map_err(|error| error.to_string())?;
    let document = json.as_object_mut().ok_or("the held state is no object")?;
    ensure!(
        !document.contains_key("chart"),
        "the held state writes a chart"
    );
    let stages = document
        .get_mut("stages")
        .and_then(|stages| stages.as_array_mut())
        .ok_or("the held state has no stages")?;
    for stage in stages.iter_mut() {
        let stage = stage.as_object_mut().ok_or("a stage is no object")?;
        ensure!(!stage.contains_key("session"), "a stage writes a session");
    }
    let mut read: HeldState = serde_json::from_value(json).map_err(|error| error.to_string())?;
    read.place.id = held.place.id.clone();
    ensure_eq!(read, held, "the held state written before, read back");
    world.host.restart();
    as_before(&world, &id, "after its launch")?;
    world.tick_groups("change/plan", "plan", GROUPS, 2);
    world.engine().settle(Some(&id));
    as_before(&world, &id, "after group 1")?;
    let group = world.held(&id).ok_or("the place holds no state")?.stages[1]
        .start
        .clone()
        .and_then(|start| start.group)
        .and_then(|group| group.value().number.clone());
    ensure_eq!(
        group,
        Some("2".to_string()),
        "code's next repetition's group"
    );
    world.tick_groups("change/plan", "plan", GROUPS, 5);
    world.engine().settle(Some(&id));
    as_before(&world, &id, "after every group")?;
    ensure_eq!(
        world.stage_state(&id, "verify"),
        Some(StageState::Begun),
        "verify"
    );
    super::settling::archive(&world, "plan");
    world.engine().settle(Some(&id));
    as_before(&world, &id, "after verify")?;
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    Ok(())
}

fn as_before(world: &World, id: &PlaceId, when: &str) -> Outcome {
    let held = world.held(id).ok_or("the place holds no state")?;
    ensure!(held.chart.is_none(), "{when}: the place holds a statechart");
    ensure!(
        held.stages.iter().all(|stage| stage.session.is_none()),
        "{when}: a stage holds a session"
    );
    ensure_eq!(
        world.kinds.log.count("read_statechart"),
        0,
        format!("{when}: statecharts read back")
    );
    Ok(())
}
