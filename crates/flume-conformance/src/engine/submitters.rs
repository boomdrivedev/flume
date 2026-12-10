//! flume host as each place's one submitter
//! (a-worktree-names-its-one-submitter): a launch has flume host claim the
//! place's worktree before its first stage starts, and a refused claim
//! leaves the launch whole; a base place and a standing role claim none.
//! flume host claims each live place at its start, and a refused claim
//! again after each settle, never one taken or not offered.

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
        Scenario {
            name: "submitters: each live place is claimed at flume host's start",
            cites: &["117", "111"],
            run: each_live_place_claimed_at_the_start,
        },
        Scenario {
            name: "submitters: a refused claim is claimed again at the next settle",
            cites: &["117", "111"],
            run: a_refused_claim_claimed_again,
        },
        Scenario {
            name: "submitters: a merge queue that offers no claim is asked once",
            cites: &["117"],
            run: no_claim_offered_is_asked_once,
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

/// The settle flume host's watch runs of `place`, then its claims again of
/// each place its memory holds refused.
fn settled(world: &World, place: &PlaceId) {
    world.settle(place);
    world.engine().claim_refused_worktrees();
}

/// Each live place claimed at flume host's start: a live fix, a fix whose
/// work is over, kept for a file it holds, and a base place, each made
/// while sluice host took no claim; flume host started anew, its memory
/// empty, claims every live place's worktree, and the fake merge queue
/// holds the live fix's claim alone.
fn each_live_place_claimed_at_the_start(_: &()) -> Outcome {
    let world = World::new();
    world.queue.refuse_worktree_claims(Some(DOWN));
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let (one, two) = (World::id("fix", "one"), World::id("fix", "two"));
    launched(&world.engine.launch(&launch("fix", "two", Some("mend it"))))?;
    world.place.set_holds(
        &two.0,
        Holds {
            untracked: vec!["scratch.txt".into()],
            ..Holds::default()
        },
    );
    world.engine.drop_place(&two, true);
    ensure!(
        matches!(
            world.held(&two).map(|held| held.phase),
            Some(Phase::Over { .. })
        ),
        "fix/two's work is not over and kept"
    );
    train_on(&world, "a", "main")?;
    world.queue.refuse_worktree_claims(None);
    let logged = claims_logged(&world);
    world
        .engine()
        .with_worktree_claims(Default::default())
        .claim_live_worktrees();
    ensure_eq!(
        claims_held(&world),
        vec![(one.0.clone(), "fix/one".to_string())],
        "the claims held"
    );
    ensure_eq!(
        claims_logged(&world) - logged,
        1,
        "the claims logged at the start"
    );
    Ok(())
}

/// Claimed again at the next settle, once: the fake merge queue refuses
/// the fix's claim at its launch and takes it after, and of the two
/// settles of the fix, the first's claim is taken, the fake then holding
/// it, and the second logs no claim.
fn a_refused_claim_claimed_again(_: &()) -> Outcome {
    let world = World::new();
    world.queue.refuse_worktree_claims(Some(DOWN));
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    ensure_eq!(claims_held(&world), vec![], "the claims held at the launch");
    world.queue.refuse_worktree_claims(None);
    settled(&world, &id);
    ensure_eq!(claims_logged(&world), 2, "the claims logged by the first");
    ensure_eq!(
        claims_held(&world),
        vec![(id.0.clone(), "fix/one".to_string())],
        "the claims held after the first"
    );
    settled(&world, &id);
    ensure_eq!(claims_logged(&world), 2, "the claims logged by the second");
    Ok(())
}

/// A profile that offers no claim: the launch over a fake merge queue
/// that offers none is taken, its first stage starts, and the fake logs
/// one claim, at the launch, and none at the two settles after it, nor at
/// flume host's start.
fn no_claim_offered_is_asked_once(_: &()) -> Outcome {
    let world = World::new();
    world.queue.offer_no_worktree_claim();
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    ensure!(
        world.terminal.opened(&code).is_some(),
        "the first stage did not start"
    );
    settled(&world, &id);
    settled(&world, &id);
    world.engine().claim_live_worktrees();
    ensure_eq!(claims_logged(&world), 1, "the claims logged");
    Ok(())
}
