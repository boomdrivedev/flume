//! flume host as each place's one submitter
//! (a-worktree-names-its-one-submitter): a launch has flume host claim the
//! place's worktree before its first stage starts, and a refused claim
//! leaves the launch whole; a base place and a standing role claim none.

use super::base_places::train_on;
use super::standing_roles::{declares, ops_id, ops_run, OPS};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "submitters: a launch claims its worktree before its first start",
            cites: &["117", "2"],
            run: a_launch_claims_its_worktree,
        },
        Scenario {
            name: "submitters: a base place and a standing role claim no worktree",
            cites: &["117", "203"],
            run: a_base_place_and_a_standing_role_claim_none,
        },
        Scenario {
            name: "submitters: a refused claim leaves the launch whole",
            cites: &["117", "2"],
            run: a_refused_claim_leaves_the_launch_whole,
        },
    ]
}

/// The words the fake merge queue refuses a claim with.
const DOWN: &str = "no sluice host answers on its socket";

/// The claims the fake merge queue logged.
fn claims_logged(world: &World) -> usize {
    world.queue.log.count("claim_worktree")
}

/// The claims the fake merge queue holds, each place's location with its
/// branch.
fn claims_held(world: &World) -> Vec<(String, String)> {
    world.queue.worktree_claims().into_iter().collect()
}

/// A fix's worktree claimed before its first start: the fake merge queue
/// holds one claim of the fix's worktree on `fix/one`, which it had logged
/// when the fake agent's first start opened.
fn a_launch_claims_its_worktree(_: &()) -> Outcome {
    let world = World::new();
    let seen = Arc::new(Mutex::new(None));
    world.terminal.before_next_open({
        let (queue, seen) = (world.queue.clone(), seen.clone());
        move || {
            *seen.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) =
                Some(queue.log.count("claim_worktree"))
        }
    });
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    ensure_eq!(
        claims_held(&world),
        vec![(id.0.clone(), "fix/one".to_string())],
        "the claims held"
    );
    ensure_eq!(claims_logged(&world), 1, "the claims logged");
    ensure_eq!(
        *seen.lock().unwrap_or_else(|poisoned| poisoned.into_inner()),
        Some(1),
        "the claims logged when the first start opened"
    );
    Ok(())
}

/// A base place and a standing role claim nothing: a base place `train/a`
/// launched and a standing role woken leave the fake merge queue holding
/// no claim and having logged none.
fn a_base_place_and_a_standing_role_claim_none(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    train_on(&world, "a", "main")?;
    ensure!(world.held(&World::id("train", "a")).is_some(), "train/a");
    world.blueprints();
    declares(&world, vec![desk()], ops_run());
    match world.engine.wake(OPS) {
        flume_core::Answer::Woken { .. } => {}
        other => return Err(format!("the wake answered {other:?}")),
    }
    ensure!(world.held(&ops_id()).is_some(), "east/ops' place");
    ensure_eq!(claims_held(&world), vec![], "the claims held");
    ensure_eq!(claims_logged(&world), 0, "the claims logged");
    Ok(())
}

/// The launch goes on: the fake merge queue refuses each claim, and the
/// launch answers the fix launched, its first stage starts, and the fake
/// holds no claim.
fn a_refused_claim_leaves_the_launch_whole(_: &()) -> Outcome {
    let world = World::new();
    world.queue.refuse_worktree_claims(Some(DOWN));
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    ensure!(
        world.terminal.opened(&code).is_some(),
        "the first stage did not start"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.phase),
        Some(Phase::Live),
        "the place's phase"
    );
    ensure_eq!(claims_logged(&world), 1, "the claims logged");
    ensure_eq!(claims_held(&world), vec![], "the claims held");
    Ok(())
}
