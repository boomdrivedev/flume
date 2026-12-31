//! Places of a kind whose stages all run commands: nothing of the repository
//! is run to set one up or to take one down, whichever way the place starts
//! or goes on, and status says so. A place of a kind with a stage of an
//! agent is set up and taken down as ever, and what takes a place down goes
//! by whether it was set up
//! (a-place-is-made-ready-only-by-its-merge-queues-equipping,
//! flume-removes-a-place-through-its-repositorys-teardown).

use super::command_stages::{update, update_launch, PARAMS};
use super::launch_offers::deliver;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Retry;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "commands alone: a_launch_sets_nothing_up: a kind whose stages all run commands starts its command with no readiness, which would have failed, and an offer of one does too",
            cites: &["11", "12"],
            run: a_launch_sets_nothing_up,
        },
        Scenario {
            name: "commands alone: a_making_that_goes_on_sets_nothing_up: a launch that died before its command started is gone on with after a restart, with no readiness",
            cites: &["9", "12"],
            run: a_making_that_goes_on_sets_nothing_up,
        },
        Scenario {
            name: "commands alone: a_retry_sets_nothing_up: a place that an earlier flume left with a failed readiness runs its command at a retry, with no readiness",
            cites: &["12", "49"],
            run: a_retry_sets_nothing_up,
        },
        Scenario {
            name: "commands alone: a_removal_runs_no_teardown: the place is removed with what the merge queue holds for it let go, and its repository's teardown, which would have failed, is not run",
            cites: &["66", "81"],
            run: a_removal_runs_no_teardown,
        },
        Scenario {
            name: "commands alone: a_place_that_was_set_up_is_torn_down: a place of commands alone that an earlier flume set up half way goes through its repository's teardown, after a retry that set nothing up too",
            cites: &["66"],
            run: a_place_that_was_set_up_is_torn_down,
        },
        Scenario {
            name: "commands alone: a_place_never_set_up_is_not_torn_down: the place of a kind with an agent, whose launch died before anything was set up, is removed with what the merge queue holds let go and no teardown run",
            cites: &["66", "81"],
            run: a_place_never_set_up_is_not_torn_down,
        },
        Scenario {
            name: "commands alone: a_release_that_fails_keeps_the_place: a place whose hold the merge queue does not let go is kept with the step and its words, and removed once it is let go",
            cites: &["66", "81"],
            run: a_release_that_fails_keeps_the_place,
        },
        Scenario {
            name: "commands alone: a_kind_of_decisions_sets_nothing_up: a kind with no stage at all runs no agent either",
            cites: &["12"],
            run: a_kind_of_decisions_sets_nothing_up,
        },
        Scenario {
            name: "commands alone: a_kind_with_an_agent_is_set_up: a kind of one agent's stage, and one of a command and an agent, run the readiness and the teardown, and status says nothing of it",
            cites: &["11", "12", "66"],
            run: a_kind_with_an_agent_is_set_up,
        },
    ]
}

/// What status says of a place that is not set up.
const NOT_SET_UP: &str =
    "not set up: its kind runs no agent, and its commands use the computer's own tools";

/// A world whose repository declares `kinds` and a readiness that fails.
fn world_of(kinds: Vec<Kind>) -> World {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, kinds);
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", false, "offline")]);
    world
}

/// The place of `deliver` named `name`, launched.
fn delivering(world: &World, name: &str) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&launch("deliver", name, None)))?;
    Ok(World::id("deliver", name))
}

/// The place `id` ran its command `runs` times and no readiness, and status
/// says so.
fn runs_unset(world: &World, id: &PlaceId, runs: usize) -> Outcome {
    ensure_eq!(world.place.log.count("ready"), 0, "readiness runs");
    ensure_eq!(world.terminal.log.count("run"), runs, "commands run");
    let status = world.status(id)?;
    ensure_eq!(status.readiness, Readiness::default(), "the readiness");
    ensure_eq!(status.not_set_up.as_deref(), Some(NOT_SET_UP), "status");
    Ok(())
}

fn a_launch_sets_nothing_up(_: &()) -> Outcome {
    let world = world_of(vec![deliver()]);
    let id = delivering(&world, "one")?;
    runs_unset(&world, &id, 1)?;
    world.keep_clone();
    let mut offer = Offer::new("launch-two", 1, world.host.now() + 1800);
    offer.kind = "deliver".into();
    offer.name = "two".into();
    world.bring_offer(&offer);
    world.decide_offers()?;
    world.decide_offers()?;
    world.engine().settle(None);
    ensure_eq!(world.declines(), vec![], "the declines");
    runs_unset(&world, &World::id("deliver", "two"), 2)
}

fn a_making_that_goes_on_sets_nothing_up(_: &()) -> Outcome {
    let world = world_of(vec![deliver()]);
    world.keep_clone();
    let mut offer = Offer::new("launch-one", 1, world.host.now() + 1800);
    offer.kind = "deliver".into();
    offer.name = "one".into();
    world.bring_offer(&offer);
    world.decide_offers()?;
    world.place.hold_makes().halt("flume host stops");
    let id = World::id("deliver", "one");
    if world.held(&id).is_none() {
        halted(|| world.decide_offers())?;
    }
    let phase = world.held(&id).map(|held| held.phase);
    ensure!(
        matches!(phase, Some(Phase::Making { .. })),
        "the place in the making is {phase:?}"
    );
    world.place.hold_makes().open();
    world.restart();
    world.engine().settle(None);
    world.engine().settle(None);
    runs_unset(&world, &id, 1)
}

/// A place of commands alone that an earlier flume had set up, which failed,
/// and its world.
fn set_up_by_an_earlier_flume() -> Result<(World, PlaceId), String> {
    // The same kind with an agent's stage beside its command is set up, which
    // fails, as an earlier flume set up a place of the kind itself.
    let mut set_up = deliver();
    let chart = set_up.statechart.as_mut().ok_or("no statechart")?;
    let mend = chart_stage(listed(1), Deliverable::Commits, "Mend it.");
    chart.stages.insert("main.mend".into(), mend);
    chart.text.push_str(
        r#"
[kinds.deliver.regions.main.states.mend]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "done" }]
"#,
    );
    let world = world_of(vec![set_up]);
    let id = delivering(&world, "one")?;
    ensure_eq!(
        world.stage_state(&id, "main.put#1/1"),
        Some(StageState::WaitingOnReadiness),
        "the command of the place that was set up"
    );
    world.store.again(&id, |held| {
        held.place.kind = deliver();
        held.stages = vec![];
        held.waiting = None;
        if let Some(chart) = &mut held.chart {
            chart.stages.clear();
        }
    });
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "main.put#1/1"),
        Some(StageState::WaitingOnReadiness),
        "the command of the place of commands alone"
    );
    Ok((world, id))
}

fn a_retry_sets_nothing_up(_: &()) -> Outcome {
    let (world, id) = set_up_by_an_earlier_flume()?;
    let ready = world.place.log.count("ready");
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("main.put".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    ensure_eq!(world.place.log.count("ready"), ready, "readiness runs");
    ensure_eq!(world.terminal.log.count("run"), 1, "commands run");
    ensure_eq!(
        world.status(&id)?.readiness,
        Readiness::default(),
        "the readiness"
    );
    Ok(())
}

fn a_place_that_was_set_up_is_torn_down(_: &()) -> Outcome {
    // The retry sets nothing up and ends the failed step's wait, and what the
    // earlier setup stood up is still there.
    for retried in [false, true] {
        let (world, id) = set_up_by_an_earlier_flume()?;
        if retried {
            let retry = Retry::Stage("main.put".into());
            let answer = world.engine().retry(&id, retry, None, false);
            ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
        }
        world.restart();
        world.engine().drop_place(&id, true);
        world.engine().settle(None);
        ensure!(world.held(&id).is_none(), "{id} stands");
        let taken_down = ["remove", "let_go"].map(|call| world.place.log.count(call));
        ensure_eq!(
            taken_down,
            [1, 0],
            &format!("teardowns and holds, retried: {retried}")
        );
    }
    Ok(())
}

fn a_place_never_set_up_is_not_torn_down(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.making_no_stage(&id, "a command that ended".into());
    world.place.fail_teardown(&id.0, "release", "it ran");
    world.engine().settle(None);
    ensure!(world.held(&id).is_none(), "the launch that died is left");
    ensure!(!world.place.exists(&id.0), "its worktree stands");
    let taken_down = ["remove", "let_go"].map(|call| world.place.log.count(call));
    ensure_eq!(taken_down, [0, 1], "teardowns and holds");
    Ok(())
}

fn a_removal_runs_no_teardown(_: &()) -> Outcome {
    let world = world_of(vec![deliver()]);
    let id = delivering(&world, "one")?;
    world.place.fail_teardown(&id.0, "release", "it ran");
    world.engine.drop_place(&id, true);
    world.engine().settle(None);
    ensure!(world.held(&id).is_none(), "the dropped place stands");
    ensure!(!world.place.exists(&id.0), "its worktree stands");
    ensure_eq!(world.place.log.count("remove"), 0, "teardowns run");
    ensure_eq!(world.place.log.count("let_go"), 1, "holds let go");
    Ok(())
}

fn a_release_that_fails_keeps_the_place(_: &()) -> Outcome {
    let world = world_of(vec![deliver()]);
    let id = delivering(&world, "one")?;
    world.place.fail_let_go(&id.0, "release", "a run goes on");
    world.engine.drop_place(&id, true);
    match world.held(&id).map(|held| held.phase) {
        Some(Phase::Over {
            kept: Some(Kept::Teardown { step, words }),
            ..
        }) => ensure_eq!(
            (step.as_str(), words.as_str()),
            ("release", "a run goes on"),
            "why it is kept"
        ),
        other => return Err(format!("the place is {other:?}")),
    }
    ensure!(world.place.exists(&id.0), "its worktree went");
    world.place.mend_let_go(&id.0);
    world.engine().settle(None);
    ensure!(world.held(&id).is_none(), "the place stands");
    Ok(())
}

fn a_kind_of_decisions_sets_nothing_up(_: &()) -> Outcome {
    const ASK: &str = r#"[kinds.ask]
title = "A question"

[kinds.ask.regions.main]
initial = "asked"

[kinds.ask.regions.main.states.asked]
decision = { kind = "choice", answers = ["yes"] }
transitions = [{ when = { response = "yes" }, to = "done" }]

[kinds.ask.regions.main.states.done]
final = true
"#;
    let world = world_of(vec![chart_kind("ask", ASK, vec![])]);
    launched(&world.engine.launch(&launch("ask", "one", None)))?;
    ensure_eq!(world.place.log.count("ready"), 0, "readiness runs");
    Ok(())
}

fn a_kind_with_an_agent_is_set_up(_: &()) -> Outcome {
    let work = stage("work", Some(Deliverable::Commits), "{{brief}}");
    let world = world_of(vec![kind("research", false, vec![work]), update()]);
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", true, "")]);
    let given = [
        launch("research", "one", Some("x")),
        update_launch("one", Some(PARAMS)),
    ];
    for (n, given) in given.iter().enumerate() {
        launched(&world.engine.launch(given))?;
        let id = World::id(&given.kind, "one");
        ensure_eq!(world.place.log.count("ready"), n + 1, "readiness runs");
        ensure_eq!(world.status(&id)?.not_set_up, None, "status");
        world.engine.drop_place(&id, true);
        world.engine().settle(None);
        ensure!(world.held(&id).is_none(), "{id} stands");
        ensure_eq!(world.place.log.count("remove"), n + 1, "teardowns run");
    }
    ensure_eq!(world.place.log.count("let_go"), 0, "holds let go alone");
    Ok(())
}
