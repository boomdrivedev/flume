//! The calls to a remote that flume's reads make under load, counted on
//! the fake host's clock: none. Status, each settle and each wake read the
//! host's copy of a repository, so they make no call to a remote and no
//! head ask; an act alone, a launch, a move of a checkout, a submit or a
//! take, reads its base where the remote holds it
//! (sluice-host-alone-fetches-and-only-when-an-act-asks,
//! a-host-fetches-only-for-an-act-even-under-load).
//!
//! A call to a remote is a call of one of the two reads of the seams that
//! ask the remote for its state: the history's branch at origin,
//! `origin_branch`, and the merge queue's base where it lives now,
//! `base_revision`. The fakes log each, and the count is of those lines.

use super::base_places::train_on;
use super::role_waking::{configure, planner_run, PLANNER};
use super::settling::write_change;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![Scenario {
        name: "calls: 100 reads of status, settles and wakes over ten minutes of the host's clock, with five live bolts, one whose branch cannot be read, a change at work on one and a role's run live, make no call to a remote",
        cites: &["126", "130", "203", "20"],
        run: reads_under_load_call_no_remote,
    }]
}

/// The bolts the load holds live, each a base place on `main`.
const BOLTS: [&str; 5] = ["one", "two", "three", "four", "five"];

/// Every call to a remote that the fakes logged: each read of a branch at
/// origin and each read of a base where the merge queue says it lives now.
pub fn remote_calls(world: &World) -> usize {
    world.history.log.count("origin_branch") + world.queue.log.count("base_revision")
}

fn reads_under_load_call_no_remote(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let mut bolts = vec![];
    for name in BOLTS {
        bolts.push(train_on(&world, name, "main")?);
    }
    // A change at work on the first bolt's branch.
    let change = World::id("change", "busy");
    launched(&world.engine.launch(&Launch {
        base: "train/one".into(),
        ..launch("change", "busy", Some("plan it"))
    }))?;
    world.settle(&change);
    write_change(&world, "busy");
    world.settle(&change);
    // A role's run, live, which each wake finds standing.
    configure(
        &world,
        "Read what is pending for you.",
        planner_run(None, None),
    );
    ensure!(
        world.engine.wake(PLANNER).refusal().is_none(),
        "the planner's run was not launched"
    );
    // The last bolt's branch cannot be read where the merge queue lands it.
    world.queue.set_base(
        REPOSITORY,
        "train/five",
        BaseRevision::Refused {
            reason: "the copy holds no origin/train/five".into(),
        },
    );
    let before = remote_calls(&world);
    for _ in 0..100 {
        world.host.advance(6);
        world.engine().settle(None);
        world.engine().status(None);
        for bolt in &bolts {
            world.status(bolt)?;
        }
        world.engine().wake(PLANNER);
    }
    ensure_eq!(
        remote_calls(&world) - before,
        0,
        "the calls to a remote of 100 reads of status, settles and wakes"
    );
    let first = world.status(&bolts[0])?;
    ensure_eq!(
        first.head,
        world.git.branch_head(REPOSITORY, "train/one"),
        "the first bolt's head, as the copy holds it"
    );
    let last = world.status(&bolts[4])?;
    ensure!(
        last.cannot_read
            .iter()
            .any(|words| words.contains("the copy holds no origin/train/five")),
        "the unread bolt's words: {:?}",
        last.cannot_read
    );
    Ok(())
}
