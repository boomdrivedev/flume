//! Each start's hold over its processes: asked of the host at each start
//! of an agent and of a command stage's run, recorded with the place
//! before the terminal opens the start, and its words given in the
//! start's command, so the terminal runs the program after them
//! (every-process-of-a-stages-agent-ends-with-the-agent). Once the
//! terminal answers a close of a start's agent closed, its hold is ended
//! at once, and a close the terminal refuses ends none
//! (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). Each
//! settle ends once the hold of each start no longer live, a start written
//! before any hold among them, and names a hold that left a process once,
//! ending it again at each settle until it ends. A tidy ends every hold
//! before anything of the place is removed, and keeps the place, named
//! with the host's words, while an end leaves a process.

use super::command_stages::{begun_move, the_move};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "agent processes: on a host with a scope, a fix's code start asks one hold for its secret, its command carries the hold's words, and the place records its hold with the scope, not ended",
            cites: &["16"],
            run: a_host_with_a_scope,
        },
        Scenario {
            name: "agent processes: on a host with no scope, a fix's code start's command carries no hold's words, and the place records its hold with no scope",
            cites: &["16"],
            run: a_host_with_none,
        },
        Scenario {
            name: "agent processes: on a host with a scope, update@1's move runs under the hold's words for the run's secret, and the place records the run's hold with the scope",
            cites: &["16"],
            run: a_runs_hold,
        },
        Scenario {
            name: "agent processes: on a host that holds its starts in scopes and could make none, a fix's code start records why, and status gives its agent that why, in the JSON form as unscoped",
            cites: &["16", "56"],
            run: an_agent_the_host_held_in_no_scope,
        },
        Scenario {
            name: "agent processes: on a host with a scope, status gives a fix's code agent no unscoped, its JSON holding none",
            cites: &["16", "56"],
            run: an_agent_held_in_its_scope,
        },
        Scenario {
            name: "agent processes: once a fix's code stage delivers and its quiet agent is closed at a settle, the host is asked to end the hold of the start's secret after the close",
            cites: &["40"],
            run: a_delivered_stages_agent_closed,
        },
        Scenario {
            name: "agent processes: where the terminal refuses the close of a delivered code stage's quiet agent, the host is asked to end no hold, and the failure names the agent that did not end",
            cites: &["31"],
            run: a_close_refused,
        },
        Scenario {
            name: "agent processes: a caller's drop of a fix whose code agent is quiet closes the agent and asks the host to end the start's hold",
            cites: &["52"],
            run: a_drop,
        },
        Scenario {
            name: "agent processes: once a fix's code agent stopped by itself with nothing delivered, the settle reads the stage lost, asks the host once to end the start's hold and records it ended at the clock's time, and the next settle asks no end",
            cites: &["45"],
            run: an_agent_that_stopped_by_itself,
        },
        Scenario {
            name: "agent processes: a place's start not live, whose hold this computer's own store does not record, is ended by its secret at the settle and recorded ended with no scope",
            cites: &["45"],
            run: a_start_with_no_hold_recorded,
        },
        Scenario {
            name: "agent processes: where the host leaves 41 sleep at its next end and a fix's code agent stops by itself, three settles name 41 sleep once among the failures, ask the end at the first and the second alone, and record it ended at the second",
            cites: &["45"],
            run: a_process_left_then_ended,
        },
        Scenario {
            name: "agent processes: a caller's drop of a fix whose code agent is quiet ends the start's hold while the place's location still stands, and its tidy removes the place",
            cites: &["16", "64"],
            run: a_dropped_place,
        },
        Scenario {
            name: "agent processes: where the host leaves 41 sleep at its next end, a dropped fix whose code agent stopped by itself is kept named with 41 sleep, and the next tidy ends the hold and removes the place",
            cites: &["16", "64"],
            run: a_process_left_at_the_tidy,
        },
    ]
}

/// The hold words the fake host gives a start whose secret is `secret`.
pub(crate) fn hold_words(secret: &Secret) -> Vec<String> {
    vec!["/host/bin/hold".into(), secret.0.clone(), "--".into()]
}

/// The fix `name` launched and settled until its code stage starts: the
/// place, and the code start as the place holds it.
pub(crate) fn code_started(world: &World, name: &str) -> Result<(PlaceId, StartHeld), String> {
    launched(&world.engine.launch(&launch("fix", name, Some("mend it"))))?;
    let id = World::id("fix", name);
    world.settle(&id);
    let start = code_start(world, &id)?;
    Ok((id, start))
}

/// The code stage's start as the place holds it now.
pub(crate) fn code_start(world: &World, id: &PlaceId) -> Result<StartHeld, String> {
    world
        .held(id)
        .ok_or("the place holds no state")?
        .stages
        .into_iter()
        .find(|stage| stage.name == "code")
        .and_then(|stage| stage.start)
        .ok_or_else(|| "code has no start".to_string())
}

/// The hold the place records for the start `identity`.
pub(crate) fn held_hold(
    world: &World,
    id: &PlaceId,
    identity: &Identity,
) -> Result<HoldHeld, String> {
    world
        .held(id)
        .ok_or("the place holds no state")?
        .start_holds
        .into_iter()
        .find(|hold| &hold.identity == identity)
        .ok_or_else(|| format!("the place records no hold of {identity}"))
}

/// The agent-processes spec's scenario "A host with a scope".
fn a_host_with_a_scope(_: &()) -> Outcome {
    let world = World::new();
    world.host.has_scope(true);
    let (id, start) = code_started(&world, "one")?;
    let asked = format!("hold {}", start.secret.0);
    ensure_eq!(
        world.host.log.of("hold"),
        vec![asked],
        "the holds asked of the host"
    );
    let opened = world
        .terminal
        .opened(&start.identity)
        .map(|(command, _)| command)
        .ok_or("code was not opened")?;
    ensure_eq!(
        opened.hold,
        hold_words(&start.secret),
        "the opened command's hold"
    );
    ensure_eq!(
        held_hold(&world, &id, &start.identity)?,
        HoldHeld {
            identity: start.identity.clone(),
            secret: start.secret.clone(),
            scope: Some(format!("hold-{}", start.secret.0)),
            unscoped: None,
            ended_at: None,
        },
        "the place's record of the hold"
    );
    Ok(())
}

/// The agent-processes spec's scenario "A host with none".
fn a_host_with_none(_: &()) -> Outcome {
    let world = World::new();
    let (id, start) = code_started(&world, "one")?;
    let opened = world
        .terminal
        .opened(&start.identity)
        .map(|(command, _)| command)
        .ok_or("code was not opened")?;
    ensure!(
        opened.hold.is_empty(),
        "hold words on a host with no scope: {:?}",
        opened.hold
    );
    let hold = held_hold(&world, &id, &start.identity)?;
    ensure_eq!(hold.scope, None, "the recorded hold's scope");
    ensure_eq!(hold.ended_at, None, "the recorded hold's end");
    Ok(())
}

/// The agent-processes spec's scenario "A run's hold".
fn a_runs_hold(_: &()) -> Outcome {
    let world = World::new();
    world.host.has_scope(true);
    let id = begun_move(&world, "a")?;
    let start = the_move(&world, "a", 1)?
        .start
        .ok_or("the move has no start")?;
    let ran = world
        .terminal
        .ran(&start.identity)
        .ok_or("the terminal ran no move")?;
    ensure_eq!(ran.hold, hold_words(&start.secret), "the run's hold words");
    ensure_eq!(
        held_hold(&world, &id, &start.identity)?.scope,
        Some(format!("hold-{}", start.secret.0)),
        "the run's recorded scope"
    );
    Ok(())
}

/// The place-status spec's scenario "An agent the host held in no
/// scope".
fn an_agent_the_host_held_in_no_scope(_: &()) -> Outcome {
    let world = World::new();
    world.host.scope_fails("no user manager");
    let (id, start) = code_started(&world, "one")?;
    let hold = held_hold(&world, &id, &start.identity)?;
    ensure_eq!(hold.scope, None, "the recorded hold's scope");
    ensure_eq!(
        hold.unscoped.as_deref(),
        Some("no user manager"),
        "the recorded hold's why"
    );
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    let agent = status.agent.ok_or("no agent")?;
    ensure_eq!(
        agent.unscoped.as_deref(),
        Some("no user manager"),
        "the agent's unscoped"
    );
    ensure_eq!(
        json["agent"]["unscoped"].clone(),
        serde_json::json!("no user manager"),
        "the agent's unscoped in the JSON form"
    );
    Ok(())
}

/// The place-status spec's scenario "An agent held in its scope".
fn an_agent_held_in_its_scope(_: &()) -> Outcome {
    let world = World::new();
    world.host.has_scope(true);
    let (id, _) = code_started(&world, "one")?;
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    ensure_eq!(
        status.agent.ok_or("no agent")?.unscoped,
        None,
        "the agent's unscoped"
    );
    ensure!(
        json["agent"].get("unscoped").is_none(),
        "the agent's JSON holds unscoped: {}",
        json["agent"]
    );
    Ok(())
}

/// The ends of holds the host was asked, by the secret each named.
pub(crate) fn ends_asked(world: &World) -> Vec<String> {
    world
        .host
        .log
        .of("end_hold")
        .into_iter()
        .map(|line| line["end_hold ".len()..].to_string())
        .collect()
}

/// What the terminal had logged of closes of `identity` while the host's
/// next end ran, read once that end has run.
fn closes_during_next_end(world: &World, identity: &Identity) -> Arc<Mutex<Option<usize>>> {
    let seen = Arc::new(Mutex::new(None));
    let (into, terminal, close) = (
        seen.clone(),
        world.terminal.clone(),
        format!("close {identity}"),
    );
    world.host.during_next_end(move || {
        let closes = terminal
            .log
            .calls()
            .iter()
            .filter(|line| **line == close)
            .count();
        *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(closes);
    });
    seen
}

/// The agent-processes spec's scenario "A delivered stage's agent closed".
fn a_delivered_stages_agent_closed(_: &()) -> Outcome {
    let world = World::new();
    let (id, start) = code_started(&world, "one")?;
    let during = closes_during_next_end(&world, &start.identity);
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.count("close"),
        1,
        "the terminal's closes"
    );
    let ends = ends_asked(&world);
    ensure_eq!(
        ends.first(),
        Some(&start.secret.0),
        "the first hold the host was asked to end"
    );
    ensure_eq!(
        *during
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()),
        Some(1),
        "the closes of the agent standing while its hold ended"
    );
    Ok(())
}

/// The agent-processes spec's scenario "A close refused".
fn a_close_refused(_: &()) -> Outcome {
    let world = World::new();
    let (id, start) = code_started(&world, "one")?;
    world.terminal.refuse_close(&start.identity);
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    ensure!(
        world.terminal.log.count("close") > 0,
        "the terminal was never asked to close the agent"
    );
    ensure_eq!(
        ends_asked(&world),
        Vec::<String>::new(),
        "the holds the host was asked to end"
    );
    let failures = world.held(&id).ok_or("the place holds no state")?.failures;
    ensure!(
        failures
            .iter()
            .any(|failure| failure.contains(&start.identity.to_string())),
        "no failure names {}: {failures:?}",
        start.identity
    );
    Ok(())
}

/// The agent-processes spec's scenario "A drop".
fn a_drop(_: &()) -> Outcome {
    let world = World::new();
    let (id, start) = code_started(&world, "one")?;
    let answer = world.engine.drop_place(&id, false);
    ensure!(
        answer.refusal().is_none(),
        "the drop was refused: {answer:?}"
    );
    ensure!(
        world
            .terminal
            .log
            .calls()
            .contains(&format!("close {}", start.identity)),
        "the agent was not closed"
    );
    ensure!(
        ends_asked(&world).contains(&start.secret.0),
        "the start's hold was not ended: {:?}",
        ends_asked(&world)
    );
    Ok(())
}

/// The fix `name`'s code started and its agent read stopped by itself
/// with nothing delivered: the place and the code start.
fn code_stopped(world: &World, name: &str) -> Result<(PlaceId, StartHeld), String> {
    let (id, start) = code_started(world, name)?;
    world
        .terminal
        .set_state(&start.identity, AgentState::Stopped);
    Ok((id, start))
}

/// The agent-processes spec's scenarios "An agent that stopped by itself"
/// and "The next settle".
fn an_agent_that_stopped_by_itself(_: &()) -> Outcome {
    let world = World::new();
    let (id, start) = code_stopped(&world, "one")?;
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code, its agent stopped with nothing delivered"
    );
    ensure_eq!(
        ends_asked(&world),
        vec![start.secret.0.clone()],
        "the holds the host was asked to end"
    );
    ensure_eq!(
        held_hold(&world, &id, &start.identity)?.ended_at,
        Some(world.host.now()),
        "when the hold is recorded ended"
    );
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        ends_asked(&world).len(),
        1,
        "the holds the host was asked to end after the next settle"
    );
    Ok(())
}

/// The agent-processes spec's scenario "A start written before": a start
/// that is not live and has no hold recorded.
fn a_start_with_no_hold_recorded(_: &()) -> Outcome {
    let world = World::new();
    world.host.has_scope(true);
    let (id, start) = code_stopped(&world, "one")?;
    world.store.again(&id, |held| held.start_holds.clear());
    world.settle(&id);
    ensure_eq!(
        ends_asked(&world),
        vec![start.secret.0.clone()],
        "the holds the host was asked to end"
    );
    let hold = held_hold(&world, &id, &start.identity)?;
    ensure_eq!(hold.scope, None, "the scope of a hold recorded after");
    ensure!(hold.ended_at.is_some(), "the hold is not recorded ended");
    Ok(())
}

/// The agent-processes spec's scenario "A process left, then ended".
fn a_process_left_then_ended(_: &()) -> Outcome {
    let world = World::new();
    world.host.leave_at_next_end("41 sleep");
    let (id, start) = code_stopped(&world, "one")?;
    world.settle(&id);
    ensure_eq!(
        ends_asked(&world).len(),
        1,
        "the ends asked at the first settle"
    );
    ensure_eq!(
        held_hold(&world, &id, &start.identity)?.ended_at,
        None,
        "the hold recorded ended while it left a process"
    );
    world.host.advance(60);
    let second = world.host.now();
    world.settle(&id);
    ensure_eq!(
        ends_asked(&world).len(),
        2,
        "the ends asked by the second settle"
    );
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        ends_asked(&world).len(),
        2,
        "the ends asked by the third settle"
    );
    ensure_eq!(
        held_hold(&world, &id, &start.identity)?.ended_at,
        Some(second),
        "when the hold is recorded ended"
    );
    let failures = world.held(&id).ok_or("the place holds no state")?.failures;
    ensure_eq!(
        failures
            .iter()
            .filter(|failure| failure.contains("41 sleep"))
            .count(),
        1,
        "the failures naming 41 sleep: {failures:?}"
    );
    Ok(())
}

/// The tidy a drop of `id` answered.
fn dropped(world: &World, id: &PlaceId) -> Result<flume_core::Tidied, String> {
    match world.engine.drop_place(id, false) {
        flume_core::Answer::Acted {
            tidy: Some(tidy), ..
        } => Ok(tidy),
        other => Err(format!("the drop answered {other:?}")),
    }
}

/// The agent-processes spec's scenario "A dropped place".
fn a_dropped_place(_: &()) -> Outcome {
    let world = World::new();
    let (id, start) = code_started(&world, "one")?;
    let location = world
        .held(&id)
        .ok_or("the place holds no state")?
        .place
        .location;
    let stood = Arc::new(Mutex::new(None));
    let (into, place, at) = (stood.clone(), world.place.clone(), location.clone());
    world.host.during_next_end(move || {
        *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(place.stands(&at));
    });
    let tidy = dropped(&world, &id)?;
    ensure_eq!(
        *stood
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()),
        Some(true),
        "the place's location standing while the hold ended"
    );
    ensure!(
        ends_asked(&world).contains(&start.secret.0),
        "the start's hold was not ended: {:?}",
        ends_asked(&world)
    );
    ensure_eq!(
        tidy.removed,
        vec![id.clone()],
        "the places the drop's tidy removed"
    );
    ensure!(
        !world.place.stands(&location),
        "the place's location stands"
    );
    Ok(())
}

/// The agent-processes spec's scenario "A process left at the tidy".
fn a_process_left_at_the_tidy(_: &()) -> Outcome {
    let world = World::new();
    // A caller keeps watch, so the drop settles no place before it acts
    // and the tidy's end is the first of the hold.
    world.keep_watch();
    let (id, _) = code_stopped(&world, "one")?;
    world.host.leave_at_next_end("41 sleep");
    let tidy = dropped(&world, &id)?;
    let kept: Vec<Kept> = tidy
        .kept
        .iter()
        .filter(|kept| kept.place == id)
        .map(|kept| kept.why.clone())
        .collect();
    ensure!(
        matches!(kept.as_slice(), [Kept::Teardown { words, .. }] if words.contains("41 sleep")),
        "why the drop's tidy kept the place: {kept:?} {tidy:?} {:?} {:?}",
        world
            .host
            .log
            .calls()
            .iter()
            .filter(|l| l.contains("hold"))
            .collect::<Vec<_>>(),
        world
            .held(&id)
            .map(|h| (h.phase, h.failures, h.start_holds))
    );
    ensure!(world.held(&id).is_some(), "the place's held state is gone");
    let flume_core::Answer::Tidied { tidy } = world.engine.tidy(Some(&id)) else {
        return Err("the tidy answered otherwise".into());
    };
    ensure_eq!(
        tidy.removed,
        vec![id.clone()],
        "the places the next tidy removed"
    );
    Ok(())
}
