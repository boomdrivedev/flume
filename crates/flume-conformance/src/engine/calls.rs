//! The calls to a remote that flume's reads make under load, counted on
//! the fake host's clock: none. Status, each settle, each wake and each
//! decision of a drive's offers read the host's copy of a repository, so
//! they make no call to a remote and no head ask; an act alone, a launch,
//! a launch from a won take, a move of a checkout, a submit or a take,
//! reads its base where the remote holds it
//! (a-host-fetches-only-for-an-act-even-under-load,
//! flumes-reads-start-no-git-process).
//!
//! A call to a remote is an ask of the host's fetcher, its one owner in
//! flume: a head of a branch on a remote for an act, `head`, or a record
//! of a default branch the copy lacks, `record_default_branch`. The fake
//! fetcher logs each, and the count is of those lines; its `copies`, read
//! with no call, are not counted. Each act asks one head for its base
//! (flume-reads-each-acts-base-through-the-fetcher-its-host-names).

use super::base_places::train_on;
use super::labels::shared;
use super::role_waking::{configure, planner_run, PLANNER};
use super::settling::write_change;
use super::standing_roles::{declares, ops_run, OPS};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::QUEUE_REMOTE;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "calls: 100 reads of status of every place, of each bolt and of the repository, settles, wakes and decisions of offers over ten minutes of the host's clock, with five live bolts, one whose branch cannot be read, a change at work on one, a role's run live and an offer into a stream with no room, make no call to a remote",
            cites: &["126", "130", "203", "20"],
            run: reads_under_load_call_no_remote,
        },
        Scenario {
            name: "calls: 100 decisions of an offer naming no base, where the copy names no default branch, record it with no ask; a fix launched there records it with one ask, and 100 rounds of a settle, a status of every place and a decision over ten minutes of the host's clock, then a second fix, record it no more",
            cites: &["126", "20"],
            run: a_launch_over_a_copy_with_no_default_branch,
        },
        Scenario {
            name: "acts: each act asks the fetcher once for its base: over a bolt's base place on main, the fake merge queue landing both on its remote, a fix launched on the bolt, one on trial, which it lands not, a standing role started with one checkout of main, the base place's take of main and its submission retried once no place on it is live ask one head each, naming launch, launch, move, take and submit, and nothing else",
            cites: &["9", "126", "193", "204"],
            run: each_act_asks_the_fetcher_once,
        },
    ]
}

/// The bolts the load holds live, each a base place on `main`.
const BOLTS: [&str; 5] = ["one", "two", "three", "four", "five"];

/// Every call to a remote that the fake fetcher was asked for: each head
/// of a branch on a remote and each record of a default branch the copy
/// lacks.
pub fn remote_calls(world: &World) -> usize {
    world.fetcher.log.count("head") + world.fetcher.log.count("record_default_branch")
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
    // An offer of a change on main into a stream with no room, decided
    // at each round and declined once.
    world.offers_drive().speak(VERSIONS);
    world.keep_clone();
    shared(&world, "full", Some(0), &[]);
    let mut offer = Offer::new("launch-full", 1, world.host.now() + 3600);
    offer.kind = "change".into();
    offer.stream = Some("full".into());
    world.bring_offer(&offer);
    // The last bolt's branch cannot be read where the merge queue lands it.
    world.queue.set_base(
        REPOSITORY,
        "train/five",
        BaseRevision::Refused {
            reason: "the copy holds no origin/train/five".into(),
        },
    );
    let before = remote_calls(&world);
    let held = world.queue.log.count("base_held");
    for _ in 0..100 {
        world.host.advance(6);
        world.engine().settle(None);
        world.engine().status(None);
        for bolt in &bolts {
            world.status(bolt)?;
        }
        world.engine().status_of(None, &[REPOSITORY.to_string()]);
        world.engine().wake(PLANNER);
        world.decide_offers()?;
    }
    ensure_eq!(
        remote_calls(&world) - before,
        0,
        "the calls to a remote of 100 reads of status, settles, wakes and offers"
    );
    ensure_eq!(
        world.queue.log.of("base_held")[held..]
            .iter()
            .filter(|read| read.as_str() == format!("base_held {REPOSITORY} main"))
            .count(),
        100,
        "the offer's base, read as the copy holds it at each decision"
    );
    let declined: Vec<(String, String)> = world
        .declines()
        .into_iter()
        .map(|(launch, _, _, lack, _)| (launch, lack))
        .collect();
    ensure_eq!(
        declined,
        vec![("launch-full".to_string(), "room".to_string())],
        "the offer's one decline, for room"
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

/// seam-contracts' "The calls of a launch over a copy with no default
/// branch": decisions of an offer naming no base record nothing, the
/// first launch records it, and the rounds' reads and decisions and the
/// second launch find it in the copy with no call
/// (a-host-fetches-only-for-an-act-even-under-load,
/// flumes-reads-start-no-git-process).
fn a_launch_over_a_copy_with_no_default_branch(_: &()) -> Outcome {
    let world = World::new();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.git.set_origin(REPOSITORY, "main", &main);
    world.git.default_unrecorded(REPOSITORY);
    // An open offer naming no base into a stream with no room, which each
    // round decides and declines for room.
    world.offers_drive().speak(VERSIONS);
    world.keep_clone();
    shared(&world, "full", Some(0), &[]);
    let mut offer = Offer::new("launch-full", 1, world.host.now() + 3600);
    offer.base = None;
    offer.stream = Some("full".into());
    world.bring_offer(&offer);
    let records = || world.fetcher.log.count("record_default_branch");
    for _ in 0..100 {
        world.host.advance(6);
        world.decide_offers()?;
    }
    ensure_eq!(records(), 0, "the records of 100 decisions");
    let first = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(records(), 1, "the records of the first launch");
    let before = remote_calls(&world);
    for _ in 0..100 {
        world.host.advance(6);
        world.engine().settle(None);
        world.engine().status(None);
        world.status(&first)?;
        world.decide_offers()?;
    }
    ensure_eq!(
        remote_calls(&world) - before,
        0,
        "the calls to a remote of 100 rounds of settles, statuses and decisions"
    );
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    ensure_eq!(records(), 1, "the records after the second launch");
    let lacks: Vec<String> = world
        .declines()
        .into_iter()
        .map(|(_, _, _, lack, _)| lack)
        .collect();
    ensure_eq!(lacks, vec!["room".to_string()], "the offer's one decline");
    Ok(())
}

/// launching's "The acts' asks": each act asks the host's fetcher for one
/// head of its base, naming the act, where the merge queue says the base
/// lives on its remote, or at origin for a launch on a base it lands not,
/// and asks nothing else
/// (flume-reads-each-acts-base-through-the-fetcher-its-host-names,
/// a-host-fetches-only-for-an-act-even-under-load).
fn each_act_asks_the_fetcher_once(_: &()) -> Outcome {
    let world = World::new();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.queue.set_base(
        REPOSITORY,
        "main",
        BaseRevision::At {
            revision: main.clone(),
        },
    );
    let bolt = train_on(&world, "one", "main")?;
    let branch = "train/one";
    let opened = world
        .git
        .branch_head(REPOSITORY, branch)
        .ok_or("the bolt's branch")?;
    world
        .queue
        .set_base(REPOSITORY, branch, BaseRevision::At { revision: opened });
    world.git.set_branch(REPOSITORY, "trial", &main);
    world
        .queue
        .set_base(REPOSITORY, "trial", BaseRevision::Unlanded);
    declares(
        &world,
        vec![desk()],
        RoleRun {
            repositories: vec![REPOSITORY.into()],
            ..ops_run()
        },
    );
    world.fetcher.log.clear();
    let on_bolt = World::id("fix", "on-bolt");
    launched(&world.engine.launch(&Launch {
        base: branch.into(),
        ..launch("fix", "on-bolt", Some("x"))
    }))?;
    launched(&world.engine.launch(&Launch {
        base: "trial".into(),
        ..launch("fix", "on-trial", Some("x"))
    }))?;
    let woke = world.engine().wake(OPS);
    ensure!(
        woke.refusal().is_none(),
        "the standing role's wake: {woke:?}"
    );
    let taken = world.engine().take_base(&bolt);
    ensure!(taken.refusal().is_none(), "the take: {taken:?}");
    let dropped = world.engine().drop_place(&on_bolt, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    let retried = world
        .engine()
        .retry(&bolt, flume_core::Retry::Submission, None, false);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    let asks: Vec<String> = world
        .fetcher
        .log
        .calls()
        .into_iter()
        .filter(|ask| !ask.starts_with("copies "))
        .collect();
    ensure_eq!(
        asks,
        vec![
            format!("head {REPOSITORY} {QUEUE_REMOTE} {branch} launch"),
            format!("head {REPOSITORY} origin trial launch"),
            format!("head {REPOSITORY} {QUEUE_REMOTE} main move"),
            format!("head {REPOSITORY} {QUEUE_REMOTE} main take"),
            format!("head {REPOSITORY} {QUEUE_REMOTE} {branch} submit"),
        ],
        "the fetcher's asks, one for each act"
    );
    Ok(())
}
