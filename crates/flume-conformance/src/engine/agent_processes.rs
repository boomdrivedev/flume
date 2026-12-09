//! Each start's hold over its processes: asked of the host at each start
//! of an agent and of a command stage's run, recorded with the place
//! before the terminal opens the start, and its words given in the
//! start's command, so the terminal runs the program after them
//! (every-process-of-a-stages-agent-ends-with-the-agent).

use super::command_stages::{begun_move, the_move};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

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
