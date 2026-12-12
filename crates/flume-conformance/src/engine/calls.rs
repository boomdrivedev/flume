//! The calls to a remote that flume's reads make under load, counted on
//! the fake host's clock: none. Status, each settle, each wake and each
//! decision of a drive's offers read the host's copy of a repository, so
//! they make no call to a remote and no head ask; an act alone, a launch,
//! a launch from a won take, a move of a checkout, a submit or a take,
//! reads its base where the remote holds it
//! (a-host-fetches-only-for-an-act-even-under-load,
//! flumes-reads-start-no-git-process).
//!
//! A call to a remote is a call of one of the two reads of the seams that
//! ask the remote for its state: the history's branch at origin,
//! `origin_branch`, and the merge queue's base where it lives now,
//! `base_revision`. The fakes log each, and the count is of those lines.

use super::base_places::train_on;
use super::labels::shared;
use super::role_waking::{configure, planner_run, PLANNER};
use super::settling::write_change;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![Scenario {
        name: "calls: 100 reads of status, settles, wakes and decisions of a drive's offers over ten minutes of the host's clock, with five live bolts, one whose branch cannot be read, a change at work on one, a role's run live and an open offer declined for room, make no call to a remote",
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
    // An open offer of the drive's into a stream with no room, which each
    // decision resolves and declines for room.
    world.offers_drive().speak(VERSIONS);
    world.keep_clone();
    shared(&world, "full", Some(0), &[]);
    let mut offer = Offer::new("launch-room", 1, world.host.now() + 60 * 60);
    offer.stream = Some("full".into());
    world.bring_offer(&offer);
    let before = remote_calls(&world);
    for _ in 0..100 {
        world.host.advance(6);
        world.engine().settle(None);
        world.engine().status(None);
        for bolt in &bolts {
            world.status(bolt)?;
        }
        world.engine().wake(PLANNER);
        world.decide_offers()?;
    }
    ensure_eq!(
        remote_calls(&world) - before,
        0,
        "the calls to a remote of 100 reads of status, settles, wakes and decisions of offers"
    );
    let declined: Vec<(String, String)> = world
        .declines()
        .into_iter()
        .map(|(launch, _, _, lack, _)| (launch, lack))
        .collect();
    ensure_eq!(
        declined,
        vec![("launch-room".to_string(), "room".to_string())],
        "the offer declined for room"
    );
    ensure_eq!(world.takes(), vec![], "the takes");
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
