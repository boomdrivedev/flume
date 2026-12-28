//! flume host as each place's one submitter
//! (a-worktree-names-its-one-submitter): a launch has flume host claim the
//! place's worktree before its first stage starts, and a refused claim
//! leaves the launch whole; a base place and a standing role claim none.
//! flume host claims each live place at its start, and a refused claim
//! again after each settle, never one taken or not offered. A tidy
//! releases the claim before it removes the place, and a refused release
//! removes the place all the same, where a failed release of what its runs
//! left up and its ports, a step of its teardown, keeps it. An engine with a submitter, a command's
//! of flume host, asks it for each act and makes none itself.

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
        Scenario {
            name: "submitters: a tidy releases the claim before it removes the place",
            cites: &["66", "117"],
            run: released_then_removed,
        },
        Scenario {
            name: "submitters: a refused release removes the place all the same",
            cites: &["66", "62"],
            run: a_refused_release_removes_the_place,
        },
        Scenario {
            name: "submitters: a failed release of runs and ports keeps the place",
            cites: &["66"],
            run: a_failed_release_of_runs_keeps_the_place,
        },
        Scenario {
            name: "submitters: an engine with a submitter asks it for each act",
            cites: &["117", "111", "203"],
            run: an_engine_with_a_submitter_asks_it,
        },
    ]
}

/// The words the fake merge queue refuses a claim with.
const DOWN: &str = "no merge queue answers on its socket";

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
/// while the merge queue took no claim; flume host started anew, its memory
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

/// A fix launched and settled once, its agent quiet, then dropped: the
/// drop's own tidy, as the answer gives it.
fn dropped(world: &World, name: &str) -> Result<(PlaceId, flume_core::Tidied), String> {
    launched(&world.engine.launch(&launch("fix", name, Some("mend it"))))?;
    let id = World::id("fix", name);
    world.settle(&id);
    match world.engine.drop_place(&id, false) {
        flume_core::Answer::Acted {
            tidy: Some(tidy), ..
        } => Ok((id, tidy)),
        other => Err(format!("the drop answered {other:?}")),
    }
}

/// Released, then removed: a fix dropped and tidied leaves the fake merge
/// queue holding no claim of its worktree, which still stood, unremoved by
/// the place seam, when the release was asked.
fn released_then_removed(_: &()) -> Outcome {
    let world = World::new();
    let seen = Arc::new(Mutex::new(None));
    world.queue.before_next_worktree_release({
        let (place, seen) = (world.place.clone(), seen.clone());
        let location = World::id("fix", "one").0;
        move || {
            *seen.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) =
                Some((place.stands(&location), place.log.count("remove")))
        }
    });
    let (id, tidy) = dropped(&world, "one")?;
    ensure_eq!(tidy.removed, vec![id.clone()], "the places removed");
    ensure_eq!(claims_held(&world), vec![], "the claims held");
    ensure_eq!(
        world.queue.log.of("release_worktree"),
        vec![format!("release_worktree {}", id.0)],
        "the releases logged"
    );
    ensure_eq!(
        *seen.lock().unwrap_or_else(|poisoned| poisoned.into_inner()),
        Some((true, 0)),
        "whether the worktree stood, and the removes made, at the release"
    );
    ensure_eq!(world.place.log.count("remove"), 1, "the removes made");
    ensure!(tidy.worktree_claims_kept.is_empty(), "a release refused");
    Ok(())
}

/// A refused release removes the place all the same: the fake merge queue
/// refuses each release, and the fix dropped and tidied is removed, the
/// tidy's answer giving the merge queue's words.
fn a_refused_release_removes_the_place(_: &()) -> Outcome {
    const KEPT: &str = "the merge queue ends no claim of it: no process serves the socket";
    let world = World::new();
    world.queue.refuse_worktree_releases(Some(KEPT));
    let (id, tidy) = dropped(&world, "one")?;
    ensure_eq!(tidy.removed, vec![id.clone()], "the places removed");
    ensure!(world.held(&id).is_none(), "the place's held state stands");
    ensure_eq!(world.place.log.count("remove"), 1, "the removes made");
    ensure_eq!(
        tidy.worktree_claims_kept,
        vec![flume_core::WorktreeClaimKept {
            place: id,
            words: KEPT.into(),
        }],
        "the releases refused"
    );
    Ok(())
}

/// A failed release of runs and ports keeps the place: the teardown's
/// release of what the place's runs left up and of its ports fails, though
/// the claim of its worktree is released, and the fix dropped and tidied
/// stands, kept with that step and its words. Once the release passes, the
/// next tidy removes the place
/// (flume-releases-what-the-merge-queue-holds-for-a-place-before-it-removes-it).
fn a_failed_release_of_runs_keeps_the_place(_: &()) -> Outcome {
    const STEP: &str = "submitter-a release";
    const HELD: &str = "a run's process would not end, and port 4100 is still held";
    let world = World::new();
    let location = World::id("fix", "one").0;
    world.place.fail_teardown(&location, STEP, HELD);
    let (id, tidy) = dropped(&world, "one")?;
    let why = Kept::Teardown {
        step: STEP.into(),
        words: HELD.into(),
    };
    ensure_eq!(tidy.removed, vec![], "the places removed");
    ensure_eq!(
        tidy.kept,
        vec![flume_core::KeptPlace {
            place: id.clone(),
            why: why.clone(),
        }],
        "the places kept"
    );
    ensure!(world.place.stands(&location), "the worktree is gone");
    let held = world.held(&id).ok_or("the place's held state is gone")?;
    ensure!(
        matches!(&held.phase, Phase::Over { kept: Some(kept), .. } if *kept == why),
        "the held state names not the step: {:?}",
        held.phase
    );
    world.place.mend_teardown(&location);
    match world.engine.tidy(Some(&id)) {
        flume_core::Answer::Tidied { tidy } => {
            ensure_eq!(tidy.removed, vec![id], "the places removed once released")
        }
        other => return Err(format!("the tidy answered {other:?}")),
    }
    ensure!(!world.place.stands(&location), "the worktree still stands");
    Ok(())
}

/// An engine with a submitter asks it: over a fake submitter, a fix
/// launched, its submission retried once it delivered, `main` taken
/// into a base place's branch, and the fix dropped and tidied, ask the
/// submitter to claim, to submit with the retry, to take and to release,
/// each naming its place, and the fake merge queue logs no claim, submit,
/// take or release. A settle after the retry asks the due submit too,
/// with no retry, since the fake submitter makes nothing.
fn an_engine_with_a_submitter_asks_it(_: &()) -> Outcome {
    let world = World::over_a_submitter();
    let submitter = world.submitter.clone().ok_or("the world's submitter")?;
    let fix = launch("fix", "one", Some("mend it"));
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    let retried = world
        .engine
        .retry(&id, flume_core::Retry::Submission, None, false);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    let train = train_on(&world, "a", "main")?;
    let taken = world.engine().take_base(&train);
    ensure!(taken.refusal().is_none(), "the take: {taken:?}");
    match world.engine.drop_place(&id, true) {
        flume_core::Answer::Acted {
            tidy: Some(tidy), ..
        } => ensure_eq!(tidy.removed, vec![id.clone()], "the places removed"),
        other => return Err(format!("the drop answered {other:?}")),
    }
    let acts = submitter.acts();
    let retry = SubmitterAct::Submit {
        place: id.clone(),
        retried: true,
    };
    let due = SubmitterAct::Submit {
        place: id.clone(),
        retried: false,
    };
    let firsts: Vec<SubmitterAct> = acts.iter().filter(|act| **act != due).cloned().collect();
    ensure_eq!(
        firsts,
        vec![
            SubmitterAct::Claim { place: id.clone() },
            retry.clone(),
            SubmitterAct::Take {
                place: train.clone()
            },
            SubmitterAct::Release { place: id.clone() },
        ],
        "the acts asked, but the due submits"
    );
    ensure!(
        acts.iter().position(|act| *act == due) < acts.iter().position(|act| *act == retry),
        "no due submit asked before the retry's: {acts:?}"
    );
    for operation in ["claim_worktree", "submit", "take", "release_worktree"] {
        ensure_eq!(
            world.queue.log.count(operation),
            0,
            format!("the fake merge queue's {operation}")
        );
    }
    Ok(())
}
