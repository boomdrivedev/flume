//! A script that finds nothing left to do: a statechart kind's guard that
//! reads its command's exit, taken before one on the run's failure and
//! within the one bound
//! (a-command-stages-failure-goes-on-only-where-its-kind-reads-it); a
//! landing place that holds no change against its base, over as done in
//! place of its submission
//! (a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict);
//! and the end that tells its launcher so
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
//! A scenario of a script runs update@1 of
//! [`command_stages`](super::command_stages), its move's transitions as the
//! scenario says.

use super::carried_conversations::{by_hand, research, talk};
use super::command_stages::{
    command_stage, exits, launcher_says, the_move, update_launch, update_of, MOVE, PARAMS, UPDATE,
};
use super::conflict_commands::{conflict, conflict_to};
use super::end_delivery::{any_run, collected, end_keyed, fix_with, kept_pending_for, tidied};
use super::kept_branches::record;
use super::selected::PLACE_ENDED;
use super::statecharts::{at, one, one_stage, settles, ON_PASSED};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, BranchKept};
use flume_fakes::Plan;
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
            name: "nothing left: a move whose exit 4 its kind takes to passed reads exited with 4, went to passed, in status, its JSON, its end's words and its delivery, and never failed, while the store holds its end as a failed run's",
            cites: &["224"],
            run: an_exit_that_its_kind_takes_is_no_failure,
        },
        Scenario {
            name: "nothing left: a move that exits 0 with nothing committed, whose kind takes the exit 0 to passed, reads exited with 0, went to passed, and the store holds its end as a delivered run's",
            cites: &["224"],
            run: an_exit_0_that_its_kind_takes,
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
        Scenario {
            name: "nothing left: a move whose bound of one is spent, run again after a conflict, takes its exit 4 to the kind's final state: the place is over as done, and nothing more is submitted",
            cites: &["66", "176", "224"],
            run: nothing_left_past_the_bound,
        },
        Scenario {
            name: "nothing left: a move whose bound of one is spent and whose exit 4 leads to main.fix keeps its stage working, no agent opened for it, and the place waits on its caller",
            cites: &["130", "224"],
            run: an_exit_to_another_try_past_the_bound,
        },
        Scenario {
            name: "nothing left: a move that reads its exit 4 to the final state and its exit 2 to main.fix waits on its caller where it exits 2 past its bound",
            cites: &["130", "224"],
            run: two_exits_past_the_bound,
        },
        Scenario {
            name: "nothing left: a move that takes its failure to the final state waits on its caller where it fails past its bound",
            cites: &["130", "224"],
            run: a_failure_to_an_end_past_the_bound,
        },
        Scenario {
            name: "nothing left: a command stage in a nested region, whose exit 4 leads to that region's final state, waits on its caller where it exits 4 past its bound",
            cites: &["130", "224"],
            run: a_nested_end_past_the_bound,
        },
    ]
}

/// update@1 whose move takes `transitions`, in their order, its failures
/// taken on no more than `limit` times where it names one.
fn moving(transitions: &[&str], limit: Option<u32>) -> Kind {
    moving_in(UPDATE, transitions, limit)
}

/// As [`moving`], of the statechart `text`, whose move takes update@1's
/// transitions.
fn moving_in(text: &str, transitions: &[&str], limit: Option<u32>) -> Kind {
    let listed: Vec<String> = transitions
        .iter()
        .map(|transition| format!("  {transition},\n"))
        .collect();
    let text = text.replace(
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

/// The place `a` of `kind`, launched, its branch one commit past its base
/// and the merge queue keeping its submission open, so it stands once its
/// run is over.
fn stands_once_over(world: &World, kind: Kind) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let id = World::id("update", "a");
    world.commit("update/a", &["moved.txt"]);
    world.queue.plan_submits(vec![Plan::Hold]);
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
    let id = stands_once_over(&world, moving(&[PASSED, NOTHING], None))?;
    ran_to(&world, &id, 1, 4);
    ensure_eq!(at(&world, &id, "main"), Some("passed".into()), "the place");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    went(&world, &id, 1, "exited with 4, went to passed")
}

/// The move's run at `entry` read as an exit that its kind took, `taken`,
/// in status, its JSON, its words and its end, and nowhere as failed.
fn went(world: &World, id: &PlaceId, entry: u32, taken: &str) -> Outcome {
    let session = format!("main.move#{entry}/1");
    let status = world.status(id)?;
    let stage = status
        .stages
        .iter()
        .find(|stage| stage.name == session)
        .ok_or("status gives no move")?;
    ensure_eq!(stage.state, StageState::Exited, "the move's session");
    let end = stage.end.as_ref().ok_or("status gives the move no end")?;
    ensure_eq!(
        end.ran.as_ref().and_then(Ran::taken),
        Some(taken.to_string()),
        "where the exit went"
    );
    let words = end.words.as_deref().unwrap_or_default();
    ensure!(
        words.starts_with(&format!("`{session}` {taken}; its output is at ")),
        "the end's words: {words}"
    );
    let json = serde_json::to_string(stage).map_err(|error| error.to_string())?;
    ensure!(
        json.contains(r#""state":"exited""#) && !json.contains("failed"),
        "the stage's JSON: {json}"
    );
    let ended = end_keyed(world, id, &format!("stage/{session}/1/exited"))?;
    ensure_eq!(
        flume_core::what_ended(&ended.end.of),
        format!("{session} {taken}"),
        "what ended"
    );
    Ok(())
}

/// command-stages' "An exit that its kind takes".
fn an_exit_that_its_kind_takes_is_no_failure(_: &()) -> Outcome {
    let world = World::new();
    let id = stands_once_over(&world, moving(&[PASSED, NOTHING, FAILED], None))?;
    ran_to(&world, &id, 1, 4);
    let taken = "exited with 4, went to passed";
    went(&world, &id, 1, taken)?;
    let inbox = collected(&world.engine().inbox(CALLER, None, true))?;
    ensure!(
        inbox
            .iter()
            .any(|end| end.contains(&format!("main.move#1/1 {taken}"))),
        "what the caller collected: {inbox:?}"
    );
    ensure_eq!(
        outcomes(&world),
        vec!["failed"],
        "the outcomes that the store holds"
    );
    Ok(())
}

/// command-stages' "An exit 0 that its kind takes".
fn an_exit_0_that_its_kind_takes(_: &()) -> Outcome {
    let world = World::new();
    let nothing = NOTHING.replace("is = 4", "is = 0");
    world
        .kinds
        .set_kinds(REPOSITORY, vec![moving(&[PASSED, &nothing, FAILED], None)]);
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    launcher_says(&world, "a", 1, 1, true);
    exits(&world, "a", 1, 1, 0);
    let id = World::id("update", "a");
    // One step past the run's end, the place holds no change and its work
    // is over, so its held state is read.
    world.settle(&id);
    let ends: Vec<String> = world
        .held(&id)
        .or_else(|| tidied(&world).into_iter().next())
        .ok_or("the place holds no state")?
        .ends
        .iter()
        .map(|end| flume_core::what_ended(&end.of))
        .collect();
    ensure!(
        ends.contains(&"main.move#1/1 exited with 0, went to passed".to_string()),
        "the place's ends: {ends:?}"
    );
    ensure_eq!(
        outcomes(&world),
        vec!["delivered"],
        "the outcomes that the store holds"
    );
    Ok(())
}

/// The outcome of each stage's end that the store holds.
fn outcomes(world: &World) -> Vec<serde_json::Value> {
    world
        .drive
        .events()
        .into_iter()
        .filter(|event| event.name() == "v10.StageEnded")
        .map(|event| event.args()["outcome"].clone())
        .collect()
}

/// statechart-kinds' "An exit no guard names".
fn an_exit_no_guard_names(_: &()) -> Outcome {
    let world = World::new();
    let id = stands_once_over(&world, moving(&[PASSED, NOTHING, FAILED], None))?;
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
    let id = stands_once_over(&world, moving(&[PASSED, FAILED, NOTHING], None))?;
    ran_to(&world, &id, 1, 4);
    ensure_eq!(at(&world, &id, "main"), Some("passed".into()), "the place");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(failures_taken(&world, &id)?, 1, "the move's failures taken");
    Ok(())
}

/// statechart-kinds' "A kind that does not read the exit".
fn a_kind_that_does_not_read_the_exit(_: &()) -> Outcome {
    let world = World::new();
    let id = stands_once_over(&world, moving(&[PASSED, FAILED], None))?;
    ran_to(&world, &id, 1, 4);
    fixes_the_exit(&world, &id, 4)
}

/// statechart-kinds' "A start that differed".
fn a_start_that_differed(_: &()) -> Outcome {
    let world = World::new();
    let id = stands_once_over(&world, moving(&[PASSED, NOTHING, FAILED], None))?;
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
    let id = stands_once_over(&world, moving(&[PASSED, EXIT_TO_FIX], None))?;
    ran_to(&world, &id, 1, 2);
    fixes_the_exit(&world, &id, 2)?;
    went(&world, &id, 1, "exited with 2, went to fix")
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
    let id = stands_once_over(&world, kind)?;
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
    let id = stands_once_over(&world, moving(&[PASSED, EXIT_TO_FIX], None))?;
    launcher_says(&world, "a", 1, 1, true);
    exits(&world, "a", 1, 1, 5);
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let run = the_move(&world, "a", 1)?;
    ensure_eq!(run.state, StageState::Failed, "the move's session");
    let words = run.end.and_then(|end| end.words).unwrap_or_default();
    ensure!(
        words.contains("exited with 5; its output is at"),
        "the failure's words: {words}"
    );
    waits_for_the_move(&world, &id, "main.move#1/1")
}

/// Design 2's guard that joins the exit and the failure: the failure that
/// spends the bound is read by both at the tick after it was taken.
fn a_guard_that_joins_the_exit_and_the_failure(_: &()) -> Outcome {
    let world = World::new();
    let both =
        r#"{ when = { all = [{ ev = "stage.exit", is = 2 }, { final = "failed" }] }, to = "fix" }"#;
    let id = stands_once_over(&world, moving(&[PASSED, both], Some(1)))?;
    ran_to(&world, &id, 1, 2);
    fixes_the_exit(&world, &id, 2)?;
    went(&world, &id, 1, "exited with 2, went to fix")
}

/// The place `a` of update@1 whose move takes `transitions`, its bound one
/// and its final state sending a conflict back to it, once its first run
/// exited 2 and was fixed, the submission conflicted, and the move's second
/// run took in the revision it conflicted with and exited `code`.
fn spent_then(world: &World, transitions: &[&str], code: i32) -> Result<PlaceId, String> {
    world.queue.plan_submits(vec![conflict(1), Plan::Hold]);
    let id = due(world, moving_in(&conflict_to("move"), transitions, Some(1)))?;
    ran_to(world, &id, 1, 2);
    fixes_the_exit(world, &id, 2)?;
    world.commit("update/a", &[PIN]);
    let onto = world.git.commit(REPOSITORY, "main", &[PIN]);
    settles(world, &id, 4);
    ensure_eq!(
        at(world, &id, "main"),
        Some("move".into()),
        "the place after the conflict"
    );
    let merge = world.git.merge(REPOSITORY, "update/a", &onto);
    world.git.holds_files_of(&merge, &onto);
    ran_to(world, &id, 2, code);
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(id)
}

/// command-stages' "Nothing left to do past the bound".
fn nothing_left_past_the_bound(_: &()) -> Outcome {
    let world = World::new();
    let id = spent_then(&world, &[PASSED, NOTHING, FAILED], 4)?;
    over_with_nothing(&world, &id, 1)
}

/// command-stages' "Past the bound by its exit", of the kind whose exit 4
/// would end the work were it to lead to a final state.
fn an_exit_to_another_try_past_the_bound(_: &()) -> Outcome {
    let world = World::new();
    let again = NOTHING.replace(r#"to = "passed""#, r#"to = "fix""#);
    let id = spent_then(&world, &[PASSED, &again, FAILED], 4)?;
    waits_for_the_move(&world, &id, "main.move#2/1")
}

/// command-stages' "Two exits past the bound".
fn two_exits_past_the_bound(_: &()) -> Outcome {
    let world = World::new();
    let id = spent_then(&world, &[PASSED, NOTHING, EXIT_TO_FIX], 2)?;
    ensure_eq!(
        the_move(&world, "a", 2)?.state,
        StageState::Failed,
        "the move that its bound held back"
    );
    waits_for_the_move(&world, &id, "main.move#2/1")
}

/// command-stages' "A failure to a final state past the bound".
fn a_failure_to_an_end_past_the_bound(_: &()) -> Outcome {
    let world = World::new();
    let ends = FAILED.replace(r#"to = "fix""#, r#"to = "passed""#);
    let id = spent_then(&world, &[PASSED, EXIT_TO_FIX, &ends], 3)?;
    waits_for_the_move(&world, &id, "main.move#2/1")
}

/// A kind whose command stage lies in a region nested in `main.work`: its
/// exit 2 runs it again, and its exit 4 leads to that region's final state.
const NESTED: &str = r#"[kinds.nested]
title = "A move inside a state"
lands = true

[kinds.nested.regions.main]
initial = "work"

[kinds.nested.regions.main.states.work]
transitions = [{ when = { region = { name = "main.work.inner", in = ["done"] } }, to = "passed" }]

[kinds.nested.regions.main.states.work.regions.inner]
initial = "move"

[kinds.nested.regions.main.states.work.regions.inner.states.move]
machine = "command"
transitions = [
  { when = { final = "passed" }, to = "done" },
  { when = { ev = "stage.exit", is = 4 }, to = "done" },
  { when = { ev = "stage.exit", is = 2 }, to = "again" },
]

[kinds.nested.regions.main.states.work.regions.inner.states.again]
transitions = [{ when = { always = true }, to = "move" }]

[kinds.nested.regions.main.states.work.regions.inner.states.done]
final = true

[kinds.nested.regions.main.states.passed]
final = true
"#;

/// command-stages' "A nested region's final state past the bound".
fn a_nested_end_past_the_bound(_: &()) -> Outcome {
    let world = World::new();
    let stage = "main.work.inner.move";
    let runs = command_stage(CommandProgram::Repository(MOVE.into()), &[], Some(1));
    let kind = chart_kind("nested", NESTED, vec![(stage, runs)]);
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(
        &world
            .engine
            .launch(&launch("nested", "a", Some("bump the pins"))),
    )?;
    let id = World::id("nested", "a");
    for (entry, code) in [(1, 2), (2, 4)] {
        let identity = World::identity("nested", "a", &format!("{stage}#{entry}/1"), 1);
        let folder = flume_core::command::run_folder(&world.store.folder(&id), &identity);
        let put = |file: &str, text: String| {
            world
                .store
                .put_file(&id, &format!("{folder}/{file}"), &text)
        };
        put(
            flume_core::command::LAUNCHED,
            "{\"at\":1,\"matched\":true}\n".into(),
        );
        put(flume_core::command::EXIT, format!("{{\"exit\":{code}}}\n"));
        settles(&world, &id, 3);
    }
    ensure_eq!(
        at(&world, &id, "main.work.inner"),
        Some("move".into()),
        "the nested region"
    );
    let on = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on no move")?;
    ensure_eq!(
        (on.why, on.stage),
        (Waits::Failed, Some(format!("{stage}#2/1"))),
        "what the place waits for"
    );
    Ok(())
}

/// Every scenario of a landing place with no change.
pub fn not_submitted() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "nothing left: a move whose exit 4 goes to passed with nothing committed makes the place's work over as done, no agent opened, the merge queue asked for no submission, the store holding the end, and the worktree and the branch removed",
            cites: &["66", "113"],
            run: a_script_with_nothing_to_do,
        },
        Scenario {
            name: "nothing left: a fix whose agent committed a change and then took it back is over as done with nothing submitted, its worktree and its branch removed and no branch named as kept",
            cites: &["66", "67", "113"],
            run: commits_that_add_up_to_nothing,
        },
        Scenario {
            name: "nothing left: a place that changed nothing, whose base gained a commit it never took in, is over as done with nothing submitted",
            cites: &["66", "113"],
            run: the_base_moved_on,
        },
        Scenario {
            name: "nothing left: a place that holds a change of one file, and merged a newer revision of its base that changed another, is submitted",
            cites: &["66", "113"],
            run: the_bases_own_change_taken_in,
        },
        Scenario {
            name: "nothing left: a place whose head's files git's history cannot give is submitted",
            cites: &["66", "113"],
            run: files_that_cannot_be_compared,
        },
        Scenario {
            name: "nothing left: where the drive store refuses the end of a place that changed nothing, the place stays live with nothing submitted, and the next settle makes its work over once",
            cites: &["66", "102"],
            run: a_store_that_refuses_the_end,
        },
        Scenario {
            name: "nothing left: a statechart kind's place that reached its final state by a stage that delivered a report, its branch holding no commit, is over as done and the merge queue is asked for no submission",
            cites: &["66", "130"],
            run: nothing_changed,
        },
    ]
}

/// The place `id` over as done with nothing left to do, once: its document
/// kept for its caller alone, its end `over/nothing` and no `over/done`,
/// one end in the store, and the merge queue asked for `submits`
/// submissions.
fn over_with_nothing(world: &World, id: &PlaceId, submits: usize) -> Outcome {
    ensure_eq!(world.queue.log.count("submit"), submits, "submissions");
    let kept = tidied(world);
    ensure_eq!(kept.len(), 1, "tidied documents");
    ensure!(
        matches!(
            kept[0].phase,
            Phase::Tidied {
                over: Over::Done,
                ..
            }
        ),
        "the place's phase: {:?}",
        kept[0].phase
    );
    ensure_eq!(
        world.ended(&kept[0]),
        Some("done".into()),
        "the store's end"
    );
    let over: Vec<String> = kept[0]
        .ends
        .iter()
        .map(|end| end.of.end_key().to_string())
        .filter(|key| key.starts_with("over/"))
        .collect();
    ensure_eq!(over, vec!["over/nothing".to_string()], "the work's ends");
    ensure_eq!(ends_in_the_store(world), 1, "the ends in the store");
    ensure!(!world.place.exists(&id.0), "the worktree stands");
    Ok(())
}

/// How many ends of places the drive store holds.
fn ends_in_the_store(world: &World) -> usize {
    world
        .drive
        .events()
        .iter()
        .filter(|event| event.name() == PLACE_ENDED)
        .count()
}

/// A fix `one` launched for its caller and begun.
fn a_fix(world: &World) -> Result<PlaceId, String> {
    fix_with(world, "one", &[CALLER])
}

/// A fix `one` whose agent commits a change and then takes it back.
fn a_fix_taken_back(world: &World) -> Result<(PlaceId, Revision), String> {
    let id = a_fix(world)?;
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.commit("fix/one", &["fixed.rs"]);
    let back = world.commit("fix/one", &["fixed.rs"]);
    world.git.holds_files_of(&back, &base);
    Ok((id, back))
}

/// The place settled three times: the branches its tidies kept and named.
fn kept_branches(world: &World, id: &PlaceId) -> Result<Vec<BranchKept>, String> {
    let mut kept = vec![];
    for _ in 0..3 {
        match world.engine().settle(Some(id)) {
            Answer::Settled { tidy, .. } => {
                kept.extend(tidy.branches_kept);
            }
            other => return Err(format!("the settle answered {other:?}")),
        }
    }
    Ok(kept)
}

/// The place `a` of `kind` launched, its submission due once its run is
/// over.
fn due(world: &World, kind: Kind) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    Ok(World::id("update", "a"))
}

/// settling's "A script with nothing to do".
fn a_script_with_nothing_to_do(_: &()) -> Outcome {
    let world = World::new();
    let id = due(&world, moving(&[PASSED, NOTHING], None))?;
    ran_to(&world, &id, 1, 4);
    over_with_nothing(&world, &id, 0)?;
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure!(
        !world.git.branch_exists(REPOSITORY, "update/a"),
        "the branch stands"
    );
    Ok(())
}

/// settling's "Commits that add up to nothing".
fn commits_that_add_up_to_nothing(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = a_fix_taken_back(&world)?;
    ensure_eq!(
        kept_branches(&world, &id)?,
        vec![],
        "the branches kept and named"
    );
    over_with_nothing(&world, &id, 0)?;
    ensure!(
        !world.git.branch_exists(REPOSITORY, "fix/one"),
        "the branch stands"
    );
    Ok(())
}

/// settling's "The base moved on".
fn the_base_moved_on(_: &()) -> Outcome {
    let world = World::new();
    let id = due(&world, moving(&[PASSED, NOTHING], None))?;
    world.git.commit(REPOSITORY, "main", &["later.rs"]);
    ran_to(&world, &id, 1, 4);
    over_with_nothing(&world, &id, 0)
}

/// settling's "The base's own change taken in".
fn the_bases_own_change_taken_in(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = a_fix(&world)?;
    world.commit("fix/one", &["fixed.rs"]);
    let base = world.git.commit(REPOSITORY, "main", &["later.rs"]);
    world.git.merge(REPOSITORY, "fix/one", &base);
    settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    ensure!(tidied(&world).is_empty(), "the place is over");
    Ok(())
}

/// settling's "Files that cannot be compared".
fn files_that_cannot_be_compared(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let (id, head) = a_fix_taken_back(&world)?;
    world.git.files_unread(&head);
    settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    ensure!(tidied(&world).is_empty(), "the place is over");
    Ok(())
}

/// settling's "A store that refuses the end".
fn a_store_that_refuses_the_end(_: &()) -> Outcome {
    let world = World::new();
    let id = due(&world, moving(&[PASSED, NOTHING], None))?;
    world
        .drive
        .refuse_holding(PLACE_ENDED, Some("the store is full"));
    ran_to(&world, &id, 1, 4);
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(held.phase, Phase::Live, "the place, its end refused");
    ensure!(
        !held
            .ends
            .iter()
            .any(|end| matches!(end.of, EndOf::Nothing { .. })),
        "an end recorded that the store refused"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    world.drive.refuse_holding(PLACE_ENDED, None);
    world.settle(&id);
    over_with_nothing(&world, &id, 0)
}

/// statechart-kinds' "Nothing changed": the kind's one stage delivers a
/// report outside its branch.
fn nothing_changed(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = one(&one_stage(true, "stage", ON_PASSED), listed(1));
    let stages = &mut kind.statechart.as_mut().ok_or("no statechart")?.stages;
    for stage in stages.values_mut() {
        stage.deliverables = vec![Deliverable::Report {
            path: "{{state}}/notes.md".into(),
        }];
    }
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(&world.engine.launch(&launch("one", "a", Some("read it"))))?;
    let id = World::id("one", "a");
    settles(&world, &id, 2);
    world.host.advance(60);
    world
        .host
        .write_file(&format!("{}/notes.md", world.store.folder(&id)));
    settles(&world, &id, 3);
    over_with_nothing(&world, &id, 0)
}

/// Every scenario of a script that merged its base and left no change.
pub fn quick_versions() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "nothing left: of two places that each move one pin the newer lands and the older conflicts, and the older's move, run again, merges the revision it conflicted with, takes its side and exits 4: the older is over as done with one submission of it and no second, no agent opened, its branch removed and none named as kept",
            cites: &["66", "67", "112"],
            run: two_quick_versions_of_one_tool,
        },
        Scenario {
            name: "nothing left: where the older place's branch also holds an agent's repair of another file, the merge that takes the revision's side of the pin leaves it a change, and the place is submitted again at its head",
            cites: &["66", "112"],
            run: an_agents_repair_is_still_in_the_files,
        },
    ]
}

/// The file whose pin both places of these scenarios move.
const PIN: &str = "pins.lock";

/// Two places of update@1, `a` the older and `b` the newer, each
/// committing the pin: `b` lands, `a` conflicts at the base's revision
/// that holds it, and `a`'s move runs again, while the copy the host holds
/// of the base still stands where it was before `b` landed. The older
/// place and the revision it conflicted with.
fn the_older_conflicts(world: &World) -> Result<(PlaceId, Revision), String> {
    let kind = moving_in(&conflict_to("move"), &[PASSED, NOTHING], None);
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    world
        .queue
        .plan_submits(vec![Plan::Land, conflict(2), Plan::Hold]);
    for name in ["a", "b"] {
        launched(&world.engine.launch(&update_launch(name, Some(PARAMS))))?;
    }
    let (older, newer) = (World::id("update", "a"), World::id("update", "b"));
    let before = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    launcher_says(world, "b", 1, 1, true);
    world.commit("update/b", &[PIN]);
    exits(world, "b", 1, 1, 0);
    settles(world, &newer, 4);
    let onto = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    ensure!(onto != before, "the newer place did not land");
    launcher_says(world, "a", 1, 1, true);
    world.commit("update/a", &[PIN]);
    exits(world, "a", 1, 1, 0);
    settles(world, &older, 4);
    let held = world.held(&older).ok_or("the older place is gone")?;
    ensure_eq!(
        held.submission.onto,
        Some(onto.clone()),
        "the revision it conflicted with"
    );
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions of both");
    // The host's copy lags behind the landing.
    world
        .queue
        .set_base(REPOSITORY, "main", BaseRevision::At { revision: before });
    Ok((older, onto))
}

/// settling's "Two quick versions of one tool".
fn two_quick_versions_of_one_tool(_: &()) -> Outcome {
    let world = World::new();
    let (id, onto) = the_older_conflicts(&world)?;
    let merge = world.git.merge(REPOSITORY, "update/a", &onto);
    world.git.holds_files_of(&merge, &onto);
    launcher_says(&world, "a", 2, 1, true);
    exits(&world, "a", 2, 1, 4);
    ensure_eq!(
        kept_branches(&world, &id)?,
        vec![],
        "the branches kept and named"
    );
    ensure!(
        !world.git.branch_exists(REPOSITORY, "update/a"),
        "the branch stands"
    );
    ensure_eq!(
        world.queue.submissions(REPOSITORY, "update/a").len(),
        1,
        "submissions of the older place"
    );
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions of both");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let kept = tidied(&world)
        .into_iter()
        .find(|held| held.place.name == "a")
        .ok_or("the older place is not over")?;
    ensure_eq!(world.ended(&kept), Some("done".into()), "the store's end");
    let short: String = onto.0.chars().take(7).collect();
    let words = kept.ends.iter().find_map(|end| match &end.of {
        EndOf::Nothing { words, .. } => Some(words.clone()),
        _ => None,
    });
    ensure_eq!(
        words,
        Some(format!(
            "nothing was left to do: update--a holds the files of main at {short}, so nothing is submitted; the last commit of its branch update/a is {merge}"
        )),
        "the end's words"
    );
    Ok(())
}

/// settling's "An agent's repair is still in the files".
fn an_agents_repair_is_still_in_the_files(_: &()) -> Outcome {
    let world = World::new();
    let (id, onto) = the_older_conflicts(&world)?;
    world.commit("update/a", &["repaired.rs"]);
    // The merge holds the repair beside the revision's own files.
    let head = world.git.merge(REPOSITORY, "update/a", &onto);
    launcher_says(&world, "a", 2, 1, true);
    exits(&world, "a", 2, 1, 4);
    settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 3, "submissions of both");
    ensure!(
        world
            .queue
            .log
            .calls()
            .contains(&format!("submit update/a {head} main at 0")),
        "no submission at the head {head}: {:?}",
        world.queue.log.calls()
    );
    let held = world.held(&id).ok_or("the older place is gone")?;
    ensure_eq!(held.phase, Phase::Live, "the older place");
    Ok(())
}

/// Every scenario of the end that tells a launcher nothing was left to do.
pub fn told() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "nothing left: ops, waiting in the fake terminal, gets a notice of over/nothing that says nothing was left to do, its inbox gives the end with the base, its revision and the full id of the commit that the branch stood at, and no end over/done is recorded",
            cites: &["42", "66"],
            run: a_launcher_in_a_pane,
        },
        Scenario {
            name: "nothing left: a caller that confirmed the place's earlier ends and waits on its submission as it ends with no change is answered with over/nothing, and exits 0",
            cites: &["42", "66"],
            run: a_launcher_that_waits,
        },
        Scenario {
            name: "nothing left: the end of a place whose one recipient is east/planner, which acme declares with a run, launches a run of it, and the tidied document stays until the end is confirmed",
            cites: &["42", "66"],
            run: a_role_alone,
        },
        Scenario {
            name: "nothing left: a place settled again after its end was recorded records no second end and commits nothing more to the store",
            cites: &["42", "102"],
            run: a_settle_repeated,
        },
    ]
}

/// A fix `one` for `recipients` whose agent commits a change and takes it
/// back, so it ends with nothing left to do at its next settle.
fn a_fix_with_nothing_left(world: &World, recipients: &[&str]) -> Result<PlaceId, String> {
    let id = fix_with(world, "one", recipients)?;
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let back = world.commit("fix/one", &["fixed.rs"]);
    world.git.holds_files_of(&back, &base);
    Ok(id)
}

/// The words of the end of the fix `one`, whose base stands at `main`'s
/// head, its branch at its own: read before the end, whose tidy takes the
/// branch.
fn nothing_was_left(world: &World) -> Result<String, String> {
    let head = world
        .git
        .branch_head(REPOSITORY, "fix/one")
        .ok_or("no fix/one")?;
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let short: String = base.0.chars().take(7).collect();
    Ok(format!(
        "nothing was left to do: fix--one holds the files of main at {short}, so nothing is submitted; the last commit of its branch fix/one is {head}"
    ))
}

/// end-delivery's "A launcher in a pane".
fn a_launcher_in_a_pane(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = a_fix_with_nothing_left(&world, &["ops"])?;
    let words = nothing_was_left(&world)?;
    settles(&world, &id, 2);
    world.engine().settle(None);
    let notices = world.terminal.notices("ops");
    ensure_eq!(
        world.noticed("ops", &format!("{words} [over/nothing]")),
        1,
        format!("ops's notices of the end, of {notices:?}")
    );
    let inbox = collected(&world.engine().inbox("ops", None, true))?;
    ensure!(
        inbox.contains(&format!("fix--one {words}")),
        "what ops collected: {inbox:?}"
    );
    ensure!(
        end_keyed(&world, &id, "over/done").is_err(),
        "an end over/done was recorded"
    );
    Ok(())
}

/// end-delivery's "A launcher that waits": the store takes the place's end
/// only once its caller confirmed its code's, so the wait's own settle
/// makes the work over.
fn a_launcher_that_waits(_: &()) -> Outcome {
    let world = World::new();
    let id = a_fix_with_nothing_left(&world, &["ops"])?;
    world
        .drive
        .refuse_holding(PLACE_ENDED, Some("the store is full"));
    settles(&world, &id, 2);
    world.confirm("ops", "fix--one", &["stage/code/1/delivered"])?;
    world.drive.refuse_holding(PLACE_ENDED, None);
    let waited = world
        .engine()
        .wait(&id, &flume_core::WaitFor::Submission, "ops", Some(60), true);
    ensure_eq!(waited.exit(), 0, format!("the wait's exit, of {waited:?}"));
    ensure!(
        matches!(&waited, Answer::Waited { end: Some(end), delivered: true, .. }
            if end.key == EndKey::Nothing),
        "the wait: {waited:?}"
    );
    Ok(())
}

/// end-delivery's "A role alone": acme declares no role while the
/// code's end is owed and confirmed, so its one run is launched for the place's end.
fn a_role_alone(_: &()) -> Outcome {
    let world = World::new();
    let planner = "east/planner";
    let declare = || {
        super::role_waking::configure_at(
            &world,
            planner,
            "Read what is pending for you.",
            super::role_waking::planner_run(None, None),
        );
    };
    declare();
    let id = a_fix_with_nothing_left(&world, &[planner])?;
    world.host.set_role(planner, None);
    world
        .drive
        .refuse_holding(PLACE_ENDED, Some("the store is full"));
    world.settle(&id);
    world.confirm(planner, "fix--one", &["stage/code/1/delivered"])?;
    ensure!(!any_run(&world), "a run before the end");
    declare();
    world.drive.refuse_holding(PLACE_ENDED, None);
    // The settle that tidies the place keeps its document for the end, and
    // the next wakes the role for it, as for a landing's.
    settles(&world, &id, 1);
    world.engine().settle(None);
    ensure!(any_run(&world), "no run of {planner} was launched");
    ensure_eq!(
        kept_pending_for(&world)?,
        vec![planner.to_string()],
        "whom the document waits on"
    );
    ensure_eq!(
        end_keyed(&world, &id, "over/nothing")?.pending_for,
        vec![planner.to_string()],
        "whom the end waits on"
    );
    world.confirm(planner, "fix--one", &["over/nothing"])?;
    world.engine().settle(None);
    ensure!(
        tidied(&world).is_empty(),
        "the document kept once the end was confirmed"
    );
    Ok(())
}

/// end-delivery's "A settle repeated".
fn a_settle_repeated(_: &()) -> Outcome {
    let world = World::new();
    let id = a_fix_with_nothing_left(&world, &["ops"])?;
    settles(&world, &id, 2);
    world.engine().settle(None);
    let taken = world.drive.events().len();
    settles(&world, &id, 2);
    world.engine().settle(None);
    ensure_eq!(world.drive.events().len(), taken, "the store's events");
    over_with_nothing(&world, &id, 0)
}

/// Every scenario of a branch that stays though its commits add up to no
/// change.
pub fn kept_after_the_end() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "nothing left: a conversation's place over with nothing left to do, kept by a process that runs its session, a commit made on its branch since, is removed once the session ends, its branch kept and named with its commits, its record holding the new head",
            cites: &["66", "67"],
            run: a_commit_made_after_the_end,
        },
        Scenario {
            name: "nothing left: a fix whose agent committed a change and then took it back, dropped before its stage ends, is removed with the end over/dropped, its branch kept and named",
            cites: &["66", "67"],
            run: a_dropped_place_whose_commits_add_up_to_nothing,
        },
    ]
}

/// The place `id` over as done with nothing left to do and kept: its held
/// state, and the commit its end recorded.
fn over_and_kept(world: &World, id: &PlaceId) -> Result<(HeldState, Option<Revision>), String> {
    let held = world.held(id).ok_or("the place is gone")?;
    ensure!(
        matches!(
            held.phase,
            Phase::Over {
                over: Over::Done,
                ..
            }
        ),
        "the place's phase: {:?}",
        held.phase
    );
    ensure!(world.place.exists(&id.0), "the worktree is gone");
    let head = held
        .ends
        .iter()
        .find_map(|end| match &end.of {
            EndOf::Nothing { head, .. } => Some(head.clone()),
            _ => None,
        })
        .ok_or("no end over/nothing")?;
    Ok((held, head))
}

/// The place `id` removed, and its branch `branch` kept at `head`, named
/// once in `kept` with each commit its base lacks, and recorded.
fn branch_stays(
    world: &World,
    id: &PlaceId,
    branch: &str,
    head: &Revision,
    kept: Vec<BranchKept>,
) -> Outcome {
    ensure!(!world.place.exists(&id.0), "the worktree stands");
    let commits = world.git.lacking(REPOSITORY, branch, "main");
    ensure!(commits.contains(head), "the base lacks {commits:?}");
    ensure_eq!(
        kept,
        vec![BranchKept {
            place: id.clone(),
            branch: branch.into(),
            commits,
            reason: None,
        }],
        "the branches kept and named"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, branch),
        Some(head.clone()),
        "the branch's head"
    );
    ensure_eq!(
        record(world, branch).map(|record| record.head),
        Some(head.clone()),
        "the head of the branch's record"
    );
    Ok(())
}

/// tidying's "A commit made after the end".
fn a_commit_made_after_the_end(_: &()) -> Outcome {
    let world = World::new();
    let branch = "research/one";
    world.kinds.set_kinds(
        REPOSITORY,
        vec![Kind {
            lands: true,
            ..research()
        }],
    );
    world.agent.set_session(&talk(1), "s-1");
    launched(
        &world
            .engine
            .launch(&launch("research", "one", Some("weigh the options"))),
    )?;
    let id = World::id("research", "one");
    world.settle(&id);
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.commit(branch, &["weighed.rs"]);
    let back = world.commit(branch, &["weighed.rs"]);
    world.git.holds_files_of(&back, &base);
    world.terminal.kill(&talk(1));
    world.settle(&id);
    world.agent.live_runs("s-1", &[by_hand()]);
    let finished = world.engine().finish(&id, false);
    ensure!(
        finished.refusal().is_none(),
        "the finish was refused: {finished:?}"
    );
    ensure_eq!(
        kept_branches(&world, &id)?,
        vec![],
        "the branches named while the session runs"
    );
    let (_, head) = over_and_kept(&world, &id)?;
    ensure_eq!(head, Some(back), "the commit the end recorded");

    let after = world.commit(branch, &["later.rs"]);
    world.agent.live_ended("s-1");
    let kept = kept_branches(&world, &id)?;
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    branch_stays(&world, &id, branch, &after, kept)
}

/// tidying's "A dropped place whose commits add up to nothing".
fn a_dropped_place_whose_commits_add_up_to_nothing(_: &()) -> Outcome {
    let world = World::new();
    let (id, back) = a_fix_taken_back(&world)?;
    // The agent still works, so the drop's own settle ends no stage.
    world.terminal.set_state(
        &World::identity("fix", "one", "code", 1),
        AgentState::Working,
    );
    let answer = world.engine.drop_place(&id, true);
    let Answer::Acted {
        tidy: Some(tidy), ..
    } = answer
    else {
        return Err(format!("the drop answered {answer:?}"));
    };
    end_keyed(&world, &id, "over/dropped")?;
    ensure!(
        end_keyed(&world, &id, "over/nothing").is_err(),
        "an end over/nothing was recorded"
    );
    branch_stays(&world, &id, "fix/one", &back, tidy.branches_kept)
}
