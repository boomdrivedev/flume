//! A script that finds nothing left to do: a statechart kind's guard that
//! reads its command's exit, taken before one on the run's failure and
//! within the one bound
//! (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
//! Each scenario runs update@1 of [`command_stages`](super::command_stages),
//! its move's transitions as the scenario says.

use super::command_stages::{
    command_stage, exits, launcher_says, the_move, update_launch, update_of, MOVE, PARAMS, UPDATE,
};
use super::statecharts::{at, settles};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

/// The transition that update@1's move takes once it passed.
const PASSED: &str = r#"{ when = { final = "passed" }, to = "passed" }"#;

/// The transition that update@1's move takes once it failed.
const FAILED: &str = r#"{ when = { final = "failed" }, to = "fix" }"#;

/// The transition of a move that exits 4: nothing was left to do.
const NOTHING: &str = r#"{ when = { ev = "stage.exit", is = 4 }, to = "passed" }"#;

/// The transition of a move that exits 2, to the fix's agent.
const EXIT_TO_FIX: &str = r#"{ when = { ev = "stage.exit", is = 2 }, to = "fix" }"#;

/// Every scenario of a kind that reads its command's exit.
pub fn exits_read() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "nothing left: a move whose exit 4 its kind reads to passed moves the region there, no agent opened",
            cites: &["176", "223"],
            run: a_guard_reads_an_exit,
        },
        Scenario {
            name: "nothing left: a move that exits 2, which no guard on the exit names, reads failed and starts main.fix's agent with the failure's words",
            cites: &["176", "224"],
            run: an_exit_no_guard_names,
        },
        Scenario {
            name: "nothing left: a move that lists its transition on failed before its one on the exit 4 goes to passed on an exit 4, its failure counted once, and main.fix never starts",
            cites: &["176", "224"],
            run: the_exit_is_read_before_the_failure,
        },
        Scenario {
            name: "nothing left: update@1, which reads no exit, takes its move's exit 4 to main.fix as any exit but 0",
            cites: &["176", "224"],
            run: a_kind_that_does_not_read_the_exit,
        },
        Scenario {
            name: "nothing left: an exit 4 recorded for a move that its launcher says began otherwise holds no guard on the exit, and its failure goes to main.fix",
            cites: &["176", "224"],
            run: a_start_that_differed,
        },
        Scenario {
            name: "nothing left: a move whose state reads only the exit 2, to main.fix, starts its agent with the failure's words on an exit 2, and status gives one failure taken",
            cites: &["176", "224"],
            run: an_exit_sent_to_an_agent,
        },
        Scenario {
            name: "nothing left: a move whose failures taken by its exit reached its bound of one keeps its stage working, no agent opened, and the place waits on its caller for the failed command stage",
            cites: &["130", "224"],
            run: past_the_bound_by_its_exit,
        },
        Scenario {
            name: "nothing left: a move that exits 5, which no transition takes, leaves the place waiting on its caller for the failed command stage at once",
            cites: &["130", "224"],
            run: an_exit_that_nothing_takes,
        },
        Scenario {
            name: "nothing left: a guard that joins the exit 2 and the failure holds at the failure that spends the bound of one, which is counted once",
            cites: &["176", "224"],
            run: a_guard_that_joins_the_exit_and_the_failure,
        },
    ]
}

/// update@1 whose move takes `transitions`, in their order, its failures
/// taken on no more than `limit` times where it names one.
fn moving(transitions: &[&str], limit: Option<u32>) -> Kind {
    let listed: Vec<String> = transitions
        .iter()
        .map(|transition| format!("  {transition},\n"))
        .collect();
    let text = UPDATE.replace(
        &format!("  {PASSED},\n  {FAILED},\n"),
        listed.concat().as_str(),
    );
    update_of(
        &text,
        command_stage(
            CommandProgram::Repository(MOVE.into()),
            &["--level", "{{params}}"],
            limit,
        ),
    )
}

/// The place `a` of `kind`, launched with its submission on hold, so it
/// stands once its run is over.
fn held_back(world: &World, kind: Kind) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let id = World::id("update", "a");
    let answer = world
        .engine
        .hold(&id, HoldOn::Submission, "until the review", None, None);
    ensure!(
        answer.refusal().is_none(),
        "the hold was refused: {answer:?}"
    );
    Ok(id)
}

/// The run of the move's entry `entry`, matched by its launcher, exiting
/// `code`, and the place settled.
fn ran_to(world: &World, id: &PlaceId, entry: u32, code: i32) {
    launcher_says(world, "a", entry, 1, true);
    exits(world, "a", entry, 1, code);
    settles(world, id, 3);
}

/// How many failures of the move status says its kind took.
fn failures_taken(world: &World, id: &PlaceId) -> Result<u32, String> {
    world
        .status(id)?
        .statechart
        .ok_or("status gives no statechart")?
        .stages
        .iter()
        .find(|stage| stage.stage == "main.move")
        .map(|stage| stage.send_backs)
        .ok_or("status gives no move".into())
}

/// The place in main.fix, its one agent prompted with the move's failure,
/// which exited with `code`.
fn fixes_the_exit(world: &World, id: &PlaceId, code: i32) -> Outcome {
    ensure_eq!(at(world, id, "main"), Some("fix".into()), "the place");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let prompt = world
        .prompt(id, &World::identity("update", "a", "main.fix#1/1", 1))
        .ok_or("the fix was given no prompt")?;
    ensure!(
        prompt.contains("main.move#1/1") && prompt.contains(&format!("exited with {code}")),
        "the fix's prompt holds not the move's failure: {prompt}"
    );
    ensure_eq!(failures_taken(world, id)?, 1, "the move's failures taken");
    Ok(())
}

/// The place waiting on its caller for the move's failed session
/// `session`, its stage still working.
fn waits_for_the_move(world: &World, id: &PlaceId, session: &str) -> Outcome {
    ensure_eq!(
        at(world, id, "main.move.run"),
        Some("working".into()),
        "the move's template region"
    );
    let on = world
        .status(id)?
        .waiting_on
        .ok_or("the place waits on no move")?;
    ensure_eq!(
        (on.why, on.stage.as_deref()),
        (Waits::Failed, Some(session)),
        "what the place waits for"
    );
    Ok(())
}

/// statechart-kinds' "A guard reads an exit".
fn a_guard_reads_an_exit(_: &()) -> Outcome {
    let world = World::new();
    let id = held_back(&world, moving(&[PASSED, NOTHING], None))?;
    ran_to(&world, &id, 1, 4);
    ensure_eq!(at(&world, &id, "main"), Some("passed".into()), "the place");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(
        the_move(&world, "a", 1)?.state,
        StageState::Failed,
        "the move's session"
    );
    Ok(())
}

/// statechart-kinds' "An exit no guard names".
fn an_exit_no_guard_names(_: &()) -> Outcome {
    let world = World::new();
    let id = held_back(&world, moving(&[PASSED, NOTHING, FAILED], None))?;
    ran_to(&world, &id, 1, 2);
    ensure_eq!(
        the_move(&world, "a", 1)?.state,
        StageState::Failed,
        "the move's session"
    );
    fixes_the_exit(&world, &id, 2)
}

/// statechart-kinds' "The exit is read before the failure".
fn the_exit_is_read_before_the_failure(_: &()) -> Outcome {
    let world = World::new();
    let id = held_back(&world, moving(&[PASSED, FAILED, NOTHING], None))?;
    ran_to(&world, &id, 1, 4);
    ensure_eq!(at(&world, &id, "main"), Some("passed".into()), "the place");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(failures_taken(&world, &id)?, 1, "the move's failures taken");
    Ok(())
}

/// statechart-kinds' "A kind that does not read the exit".
fn a_kind_that_does_not_read_the_exit(_: &()) -> Outcome {
    let world = World::new();
    let id = held_back(&world, moving(&[PASSED, FAILED], None))?;
    ran_to(&world, &id, 1, 4);
    fixes_the_exit(&world, &id, 4)
}

/// statechart-kinds' "A start that differed".
fn a_start_that_differed(_: &()) -> Outcome {
    let world = World::new();
    let id = held_back(&world, moving(&[PASSED, NOTHING, FAILED], None))?;
    launcher_says(&world, "a", 1, 1, false);
    exits(&world, "a", 1, 1, 4);
    settles(&world, &id, 3);
    ensure_eq!(at(&world, &id, "main"), Some("fix".into()), "the place");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

/// command-stages' "An exit sent to an agent".
fn an_exit_sent_to_an_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = held_back(&world, moving(&[PASSED, EXIT_TO_FIX], None))?;
    ran_to(&world, &id, 1, 2);
    fixes_the_exit(&world, &id, 2)
}

/// command-stages' "Past the bound by its exit".
fn past_the_bound_by_its_exit(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = moving(&[PASSED, EXIT_TO_FIX], Some(1));
    let statechart = kind.statechart.as_mut().ok_or("no statechart")?;
    statechart.text = statechart.text.replace(
        &format!("transitions = [{PASSED}]"),
        r#"transitions = [{ when = { final = "passed" }, to = "move" }]"#,
    );
    let id = held_back(&world, kind)?;
    ran_to(&world, &id, 1, 2);
    fixes_the_exit(&world, &id, 2)?;
    world.commit("update/a", &["fixed.rs"]);
    settles(&world, &id, 3);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("move".into()),
        "the place after the fix"
    );
    ran_to(&world, &id, 2, 2);
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    waits_for_the_move(&world, &id, "main.move#2/1")
}

/// command-stages' "An exit that nothing takes".
fn an_exit_that_nothing_takes(_: &()) -> Outcome {
    let world = World::new();
    let id = held_back(&world, moving(&[PASSED, EXIT_TO_FIX], None))?;
    launcher_says(&world, "a", 1, 1, true);
    exits(&world, "a", 1, 1, 5);
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    waits_for_the_move(&world, &id, "main.move#1/1")
}

/// Design 2's guard that joins the exit and the failure: the failure that
/// spends the bound is read by both at the tick after it was taken.
fn a_guard_that_joins_the_exit_and_the_failure(_: &()) -> Outcome {
    let world = World::new();
    let both =
        r#"{ when = { all = [{ ev = "stage.exit", is = 2 }, { final = "failed" }] }, to = "fix" }"#;
    let id = held_back(&world, moving(&[PASSED, both], Some(1)))?;
    ran_to(&world, &id, 1, 2);
    fixes_the_exit(&world, &id, 2)
}
