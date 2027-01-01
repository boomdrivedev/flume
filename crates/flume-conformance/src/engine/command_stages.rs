//! Command stages: a statechart kind's state that runs the command
//! template runs one declared command in place of an agent, filled from
//! the launch's parameters, through the stream's terminal by flume's
//! launcher, ended by its recorded exit and the place's branch, its
//! failure taken on as the kind says or waited on, and run again by a
//! retry (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
//! Each scenario runs update@1, the update ladder's kind: its move a
//! command, and its fix a stage of one agent.

use super::selected::{STAGE_ENDED, STAGE_STARTED};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

/// update@1's statechart: `main.move` runs the command template, on to
/// `passed` once it passes and to `main.fix` once it fails; `main.fix` a
/// stage of agents, on to `passed` once it passes; landing.
pub const UPDATE: &str = r#"[kinds.update]
title = "An update's move"
lands = true

[kinds.update.regions.main]
initial = "move"

[kinds.update.regions.main.states.move]
machine = "command"
transitions = [
  { when = { final = "passed" }, to = "passed" },
  { when = { final = "failed" }, to = "fix" },
]

[kinds.update.regions.main.states.fix]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "passed" }]

[kinds.update.regions.main.states.passed]
final = true
"#;

/// The program update@1's move runs, as the kinds profile finds `bin/move`
/// beside the repository's declaration.
pub const MOVE: &str = ".config/bin/move";

/// A command stage's parameters: `program` and then `arguments`, its
/// failures taken on no more than `limit` times where it names one.
pub fn command_stage(
    program: CommandProgram,
    arguments: &[&str],
    limit: Option<u32>,
) -> ChartStage {
    ChartStage {
        policy: Policy::Auto,
        agents: ChartAgents::Entries(vec![]),
        join: Join::All,
        deliverables: vec![],
        prompt: None,
        on_fail: None,
        send_back_limit: limit,
        command: Some(StageCommand {
            program,
            arguments: arguments.iter().map(|word| word.to_string()).collect(),
        }),
        standing: None,
        context: None,
    }
}

/// update@1 of the statechart `text`, its `main.move` the command stage
/// `moves` and its `main.fix` a stage of one agent delivering commits,
/// prompted with the brief.
pub fn update_of(text: &str, moves: ChartStage) -> Kind {
    chart_kind(
        "update",
        text,
        vec![
            ("main.move", moves),
            (
                "main.fix",
                chart_stage(
                    listed(1),
                    Deliverable::Commits,
                    "Fix the move: {{brief}}.{{#words}} {{words}}{{/words}}",
                ),
            ),
        ],
    )
}

/// update@1, its move `bin/move --level {{params}}` beside the
/// repository's declaration, its failures taken on as flume's default
/// bound allows.
pub fn update() -> Kind {
    update_of(
        UPDATE,
        command_stage(
            CommandProgram::Repository(MOVE.into()),
            &["--level", "{{params}}"],
            None,
        ),
    )
}

/// A launch of update@1 named `name`, its brief the update's, with
/// `params` where given.
pub fn update_launch(name: &str, params: Option<&str>) -> Launch {
    Launch {
        params: params.map(str::to_string),
        ..launch("update", name, Some("bump the pins"))
    }
}

/// The parameters a caller gives update@1: JSON with a trailing line.
pub const PARAMS: &str = "{\"level\": \"patch\", \"pins\": [\"weir\"]}\n";

/// Every command stage scenario.
pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "command stages: a move whose program is absolute, goes through `..`, or is not where its declaration's folder puts it refuses the launch naming main.move and the program, nothing made",
            cites: &["4", "223"],
            run: a_program_outside_the_declarations_folder,
        },
        Scenario {
            name: "command stages: a move naming a part other than {{params}}, or giving a parameter of the stage template, refuses the launch naming main.move and the part or the parameter, nothing made",
            cites: &["4", "27", "223"],
            run: a_part_or_a_parameter_a_command_does_not_take,
        },
        Scenario {
            name: "command stages: a state running the command template with no command refuses the launch naming the state and `command`, nothing made",
            cites: &["4", "223"],
            run: no_command,
        },
        Scenario {
            name: "command stages: a launch's parameters, quotes, {{brief}}, $HOME and a line that is no JSON among them, are kept byte for byte in the place's own `params`, and the held document holds none of them",
            cites: &["2", "62", "223"],
            run: parameters_kept_whole,
        },
        Scenario {
            name: "command stages: a kind with no command stage is launched with parameters or without, and only the place launched with them holds `params`",
            cites: &["2", "223"],
            run: a_kind_with_no_command_stage,
        },
        Scenario {
            name: "command stages: a launch refused after its parameters were read leaves no `params` file and no folder of the place",
            cites: &["2", "62", "223"],
            run: a_launch_refused_after_its_parameters_were_read,
        },
        Scenario {
            name: "command stages: a launch whose command asks for {{params}} and gives no parameters is refused naming the stage and the parameters, nothing made",
            cites: &["4", "27", "223"],
            run: no_parameters_for_a_command_that_asks_for_them,
        },
        Scenario {
            name: "command stages: a move's program beside the repository's declaration runs from within the place, its arguments `--level` and the path of the place's parameters",
            cites: &["223"],
            run: a_program_beside_the_repositorys_declaration,
        },
        Scenario {
            name: "command stages: the run's words are the program's path, `--level` and the path of the place's `params`, and no word, prompt, held document or event committed holds the parameters' text",
            cites: &["223", "27"],
            run: the_runs_words,
        },
        Scenario {
            name: "command stages: a move launched on a host whose bound of one another place's working agent spends starts its run at that launch, taking no account, sending no prompt and opening no agent, and the host counts one agent running",
            cites: &["70", "223"],
            run: a_host_whose_bound_is_spent,
        },
        Scenario {
            name: "command stages: the move's session holds start 1, marked a command's with no account and a record naming its program, its StageStarted committed before the terminal runs it",
            cites: &["30", "33", "102", "223"],
            run: the_runs_start,
        },
        Scenario {
            name: "command stages: the terminal logs one run and no open, the run's command `/bin/sh` and its script, which holds flume's launcher, the program's path and the place's `params`, each quoted whole, written as the command's one file",
            cites: &["94", "196", "223"],
            run: one_run_no_agent,
        },
        Scenario {
            name: "command stages: the run of main.move#1/1 is given FLUME_PLACE_ID, the place's store_id as status gives it and its StageStarted names as its place, and its start's record holds the variable's digest",
            cites: &["161", "223"],
            run: the_runs_place_id,
        },
        Scenario {
            name: "command stages: a move whose launcher's word stands, that commits on the place's branch and whose exit 0 is recorded is delivered, its stage passes and the place goes on to its next state",
            cites: &["25", "223"],
            run: a_move_that_commits,
        },
        Scenario {
            name: "command stages: a move that exits 0 with nothing committed since it started fails, its words saying so",
            cites: &["25", "224"],
            run: a_move_that_commits_nothing,
        },
        Scenario {
            name: "command stages: a move whose launcher's word says it began otherwise fails, and one the terminal reads stopped with its launcher's word standing and no exit recorded fails, each with words saying why",
            cites: &["35", "96", "224"],
            run: began_otherwise_and_stopped_with_no_exit,
        },
        Scenario {
            name: "command stages: a move whose exit is told in each order with the two reads of it and the end of its program ends by that exit, one told after both reads leaves it failed once with status giving the exit, and one never told is failed at the settle that hears its program gone",
            cites: &["96", "224"],
            run: an_exit_told_in_each_order,
        },
        Scenario {
            name: "command stages: a move a terminal reads as unknown, no exit recorded, stays begun and nothing fails it",
            cites: &["96", "224"],
            run: a_terminal_that_reads_nothing,
        },
        Scenario {
            name: "command stages: a move that exits 2 commits v10.StageEnded `failed`, end 1 of its run 1, in the write that records its end, and the store and status both give the run's end failed",
            cites: &["102", "224"],
            run: a_failed_run_in_the_store,
        },
        Scenario {
            name: "command stages: a command stage's end read passed, and in another place failed, moves its template's region to that final state at that settle's tick, and the kind's transition reading it moves at the next tick, which the same settle takes",
            cites: &["175", "176", "223", "224"],
            run: the_command_templates_ends,
        },
        Scenario {
            name: "command stages: a move that exits 2, which its state takes to main.fix, starts the fix's one agent with a prompt holding the brief and the move's failure, and the fix's delivery passes the place on to its submission (S130)",
            cites: &["224", "S130"],
            run: the_fix_starts_with_the_failure,
        },
        Scenario {
            name: "command stages: a move that exits 2 reads failed, status gives its exit and its output's path, its end is pending for the place's recipients, and its words say how it exited and where its output lies",
            cites: &["43", "56", "224"],
            run: a_move_that_exits_two,
        },
        Scenario {
            name: "command stages: a_program_that_is_missing: a move whose launcher found not its program fails with the program's name and where it was looked for, whether its kind takes the exit or not, and with no word of a setup",
            cites: &["43", "56", "224"],
            run: a_program_that_is_missing,
        },
        Scenario {
            name: "command stages: a move whose failures taken reached its bound keeps its stage working, the place waiting on its caller for the failed command stage with the second failure's words, stalled five minutes later",
            cites: &["130", "224"],
            run: past_its_bound,
        },
        Scenario {
            name: "command stages: a command stage no transition of which reads its failure leaves the place waiting on its caller for the failed command stage at once",
            cites: &["130", "224"],
            run: a_kind_that_takes_no_failure,
        },
        Scenario {
            name: "command stages: a retry with words naming a move failed past its bound is refused naming its session as a command stage's, and one with none runs its command again under start 2, which commits its own StageStarted",
            cites: &["49", "224"],
            run: a_retry_with_words_then_without,
        },
        Scenario {
            name: "command stages: a caller's stop with no force ends a move's working run, the terminal closing it, its session stopped and its template region working, and a retry naming main.move runs it again",
            cites: &["49", "51", "224"],
            run: a_stop_and_a_retry,
        },
        Scenario {
            name: "command stages: a command's start says it runs a command",
            cites: &["102", "224"],
            run: a_commands_start_says_it_runs_a_command,
        },
    ]
}

/// drive-stores' "A command's run": a place whose first stage runs a
/// command that exits 0 and whose second runs an agent holds the first's
/// start `command` and the second's `agent`.
fn a_commands_start_says_it_runs_a_command(_: &()) -> Outcome {
    let world = World::new();
    let on_to_the_fix = UPDATE.replacen(
        r#"{ when = { final = "passed" }, to = "passed" }"#,
        r#"{ when = { final = "passed" }, to = "fix" }"#,
        1,
    );
    world.kinds.set_kinds(
        REPOSITORY,
        vec![update_of(
            &on_to_the_fix,
            command_stage(CommandProgram::Repository(MOVE.into()), &[], None),
        )],
    );
    launched(&world.engine.launch(&update_launch("a", None)))?;
    let id = World::id("update", "a");
    launcher_says(&world, "a", 1, 1, true);
    world.settle(&id);
    exits(&world, "a", 1, 1, 0);
    super::statecharts::settles(&world, &id, 3);
    let starts: Vec<(String, Option<bool>)> = world
        .drive
        .events()
        .iter()
        .filter(|event| event.name() == STAGE_STARTED)
        .map(|event| event.args())
        .map(|start| {
            let stage = start["stage"].as_str().unwrap_or_default().to_string();
            (stage, start["runs_command"].as_bool())
        })
        .collect();
    ensure_eq!(
        starts,
        vec![
            ("main.move#1/1".to_string(), Some(true)),
            ("main.fix#1/1".to_string(), Some(false)),
        ],
        "each run's start, with whether it runs a command"
    );
    Ok(())
}

/// Each run of `main.move#1/1` the fake drive store took, by its number.
fn runs_committed(world: &World) -> Vec<i64> {
    world
        .drive
        .events()
        .iter()
        .filter(|event| event.name() == STAGE_STARTED)
        .map(|event| event.args())
        .filter(|json| json["stage"] == "main.move#1/1")
        .filter_map(|json| json["run_number"].as_i64())
        .collect()
}

fn a_retry_with_words_then_without(_: &()) -> Outcome {
    use flume_core::Retry;
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![update_of(
            UPDATE,
            command_stage(
                CommandProgram::Repository(MOVE.into()),
                &["--level", "{{params}}"],
                Some(0),
            ),
        )],
    );
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let id = World::id("update", "a");
    launcher_says(&world, "a", 1, 1, true);
    exits(&world, "a", 1, 1, 2);
    world.settle(&id);
    ensure_eq!(
        waits_on(&world, &id)?.map(|on| on.why),
        Some(Waits::Failed),
        "the place's wait past the move's bound"
    );
    let reason = refused(&world.engine.retry(
        &id,
        Retry::Stage("main.move".into()),
        Some("try the minor level".into()),
        false,
    ))?;
    ensure!(
        reason.contains("main.move#1/1") && reason.contains("command stage"),
        "the refusal names not the session as a command stage's: {reason}"
    );
    ensure_eq!(
        runs_committed(&world),
        vec![1],
        "the runs committed after the refusal"
    );
    let answer = world
        .engine
        .retry(&id, Retry::Stage("main.move".into()), None, false);
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    let run = the_move(&world, "a", 1)?;
    let start = run.start.ok_or("the move has no start")?;
    ensure_eq!(start.n, 2, "the move's start");
    ensure!(
        !start.exited() && start.command,
        "the move's second start: {start:?}"
    );
    ensure!(
        world.terminal.ran(&start.identity).is_some(),
        "the terminal ran no second start"
    );
    ensure_eq!(runs_committed(&world), vec![1, 2], "the runs committed");
    Ok(())
}

fn a_stop_and_a_retry(_: &()) -> Outcome {
    use flume_core::Retry;
    let world = World::new();
    let id = begun_move(&world, "a")?;
    let identity = World::identity("update", "a", "main.move#1/1", 1);
    let answer = world.engine.stop(&id, false);
    ensure!(
        answer.refusal().is_none(),
        "the stop was refused: {answer:?}"
    );
    ensure!(
        world
            .terminal
            .log
            .calls()
            .contains(&format!("close {identity}")),
        "the terminal did not close the run"
    );
    ensure_eq!(
        the_move(&world, "a", 1)?.state,
        StageState::Stopped,
        "the move's session"
    );
    world.settle(&id);
    ensure_eq!(
        super::statecharts::at(&world, &id, "main.move.run"),
        Some("working".to_string()),
        "the move's template region"
    );
    ensure_eq!(
        the_move(&world, "a", 1)?.state,
        StageState::Stopped,
        "the move's session after a settle"
    );
    let answer = world
        .engine
        .retry(&id, Retry::Stage("main.move".into()), None, false);
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    let start = the_move(&world, "a", 1)?
        .start
        .ok_or("the move has no start")?;
    ensure_eq!(start.n, 2, "the move's start after the retry");
    ensure!(!start.exited(), "the move's second start is not live");
    Ok(())
}

/// update@1 whose fix, once it passes, moves again: `max_send_backs = 1`
/// on its move.
const UPDATE_AGAIN: &str = r#"[kinds.update]
title = "An update's move, again after its fix"
lands = true

[kinds.update.regions.main]
initial = "move"

[kinds.update.regions.main.states.move]
machine = "command"
transitions = [
  { when = { final = "passed" }, to = "passed" },
  { when = { final = "failed" }, to = "fix" },
]

[kinds.update.regions.main.states.fix]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "move" }]

[kinds.update.regions.main.states.passed]
final = true
"#;

/// update@1 whose move takes no failure: on to `passed` alone.
pub const UPDATE_UNTAKEN: &str = r#"[kinds.update]
title = "An update's move, its failure taken by no stage"
lands = true

[kinds.update.regions.main]
initial = "move"

[kinds.update.regions.main.states.move]
machine = "command"
transitions = [{ when = { final = "passed" }, to = "passed" }]

[kinds.update.regions.main.states.passed]
final = true
"#;

/// What the place `id` waits on its caller for, as status gives it.
fn waits_on(world: &World, id: &PlaceId) -> Result<Option<flume_seams::WaitingOn>, String> {
    Ok(world.status(id)?.waiting_on)
}

fn a_move_that_exits_two(_: &()) -> Outcome {
    let world = World::new();
    let id = begun_move(&world, "a")?;
    exits(&world, "a", 1, 1, 2);
    world.settle(&id);
    let status = world.status(&id)?;
    let stage = status
        .stages
        .iter()
        .find(|stage| stage.name == "main.move#1/1")
        .ok_or("status gives no move")?;
    ensure_eq!(stage.state, StageState::Failed, "the move's session");
    let end = stage.end.clone().ok_or("status gives the move no end")?;
    let output = ran_file(&world, "a", 1, 1, flume_core::command::OUTPUT);
    ensure_eq!(
        end.ran,
        Some(Ran {
            exit: Some(2),
            output: output.clone(),
            went_to: None,
        }),
        "what the run ran to"
    );
    let words = end.words.unwrap_or_default();
    ensure!(
        words.contains("main.move#1/1")
            && words.contains("exited with 2")
            && words.contains(&output),
        "the failure's words: {words}"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    let ended = held
        .ends
        .iter()
        .find(|end| matches!(&end.of, EndOf::Stage { stage, state: StageState::Failed, .. } if stage == "main.move#1/1"))
        .ok_or("the move's failure was not recorded as an end")?;
    ensure!(
        !world.end_status(&held, ended).pending_for.is_empty(),
        "the end is pending for no recipient"
    );
    Ok(())
}

fn past_its_bound(_: &()) -> Outcome {
    use super::statecharts::{at, settles};
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![update_of(
            UPDATE_AGAIN,
            command_stage(
                CommandProgram::Repository(MOVE.into()),
                &["--level", "{{params}}"],
                Some(1),
            ),
        )],
    );
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let id = World::id("update", "a");
    launcher_says(&world, "a", 1, 1, true);
    exits(&world, "a", 1, 1, 2);
    settles(&world, &id, 3);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("fix".to_string()),
        "the place after the first failure"
    );
    world.commit("update/a", &["fixed.rs"]);
    settles(&world, &id, 3);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("move".to_string()),
        "the place after the fix"
    );
    launcher_says(&world, "a", 2, 1, true);
    exits(&world, "a", 2, 1, 3);
    settles(&world, &id, 2);
    ensure_eq!(
        at(&world, &id, "main.move.run"),
        Some("working".to_string()),
        "the move's template region past its bound"
    );
    let on = waits_on(&world, &id)?.ok_or("the place waits on no move")?;
    ensure_eq!(on.why, Waits::Failed, "why the place waits");
    ensure_eq!(
        on.stage.as_deref(),
        Some("main.move#2/1"),
        "the stage it waits on"
    );
    ensure!(
        on.words
            .as_deref()
            .is_some_and(|words| words.contains("exited with 3")),
        "the wait's words: {:?}",
        on.words
    );
    world.host.advance(5 * 60 + 1);
    world.settle(&id);
    ensure!(
        world.status(&id)?.stalled,
        "the place is not stalled five minutes later"
    );
    Ok(())
}

fn a_kind_that_takes_no_failure(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![update_of(
            UPDATE_UNTAKEN,
            command_stage(
                CommandProgram::Repository(MOVE.into()),
                &["--level", "{{params}}"],
                None,
            ),
        )],
    );
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let id = World::id("update", "a");
    launcher_says(&world, "a", 1, 1, true);
    exits(&world, "a", 1, 1, 2);
    world.settle(&id);
    let on = waits_on(&world, &id)?.ok_or("the place waits on no move")?;
    ensure_eq!(on.why, Waits::Failed, "why the place waits");
    ensure_eq!(
        on.stage.as_deref(),
        Some("main.move#1/1"),
        "the stage it waits on"
    );
    Ok(())
}

fn the_command_templates_ends(_: &()) -> Outcome {
    use super::statecharts::at;
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let passing = begun_move(&world, "p")?;
    world.commit("update/p", &["pins.lock"]);
    exits(&world, "p", 1, 1, 0);
    world.settle(&passing);
    ensure_eq!(
        (
            at(&world, &passing, "main.move.run"),
            at(&world, &passing, "main")
        ),
        (Some("passed".to_string()), Some("passed".to_string())),
        "the passing move's regions at the settle it ended, the kind's transition taken at its next tick"
    );

    let failing = begun_move(&world, "f")?;
    exits(&world, "f", 1, 1, 2);
    world.settle(&failing);
    ensure_eq!(
        (
            at(&world, &failing, "main.move.run"),
            at(&world, &failing, "main")
        ),
        (Some("failed".to_string()), Some("fix".to_string())),
        "the failing move's regions at the settle it ended, the kind's transition taken at its next tick"
    );
    let held = world.held(&failing).ok_or("the place holds no state")?;
    ensure_eq!(
        held.chart
            .as_ref()
            .and_then(|chart| chart.stages.get("main.move"))
            .map(|stage| stage.send_backs),
        Some(1),
        "the move's failures taken"
    );
    ensure_eq!(
        world.sent_backs(),
        vec![(Some("main.fix".into()), "later_stage".into(), 1)],
        "the work sent back, as the events say it"
    );
    world.store.restart();
    let chart = world.held(&failing).and_then(|held| held.chart);
    ensure_eq!(
        chart.and_then(|chart| chart.stages.get("main.move").map(|stage| stage.send_backs)),
        Some(1),
        "the move's failures taken, read from the events"
    );
    Ok(())
}

fn the_fix_starts_with_the_failure(_: &()) -> Outcome {
    use super::statecharts::{at, settles};
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let id = begun_move(&world, "a")?;
    exits(&world, "a", 1, 1, 2);
    settles(&world, &id, 3);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("fix".to_string()),
        "the place"
    );
    let fix = World::identity("update", "a", "main.fix#1/1", 1);
    let prompt = world
        .prompt(&id, &fix)
        .ok_or("the fix was given no prompt")?;
    ensure!(
        prompt.contains("bump the pins")
            && prompt.contains("main.move#1/1")
            && prompt.contains("exited with 2"),
        "the fix's prompt holds not the brief and the move's failure: {prompt}"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    ensure_eq!(
        world
            .held(&id)
            .and_then(|held| held.chart)
            .and_then(|chart| chart.words),
        None,
        "the words held once given"
    );
    world.commit("update/a", &["fixed.rs"]);
    settles(&world, &id, 3);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("passed".to_string()),
        "the place once the fix delivered"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    Ok(())
}

/// The path of `file` in the run's folder of `main.move`'s start `start`
/// at its entry `entry` in update@1's place `name`.
pub fn ran_file(world: &World, name: &str, entry: u32, start: u32, file: &str) -> String {
    let id = World::id("update", name);
    let identity = World::identity("update", name, &format!("main.move#{entry}/1"), start);
    format!(
        "{}/{file}",
        flume_core::command::run_folder(&world.store.folder(&id), &identity)
    )
}

/// The launcher's word for `main.move`'s start `start` at entry `entry`,
/// put in the run's folder as the launcher writes it: matched, or
/// `FLUME_STAGE` differed.
pub fn launcher_says(world: &World, name: &str, entry: u32, start: u32, matched: bool) {
    let word = if matched {
        r#"{"at":1,"matched":true}"#
    } else {
        r#"{"at":1,"matched":false,"differed":["FLUME_STAGE"]}"#
    };
    world.store.put_file(
        &World::id("update", name),
        &ran_file(world, name, entry, start, flume_core::command::LAUNCHED),
        &format!("{word}\n"),
    );
}

/// The exit `code` of `main.move`'s start `start` at entry `entry`, put in
/// the run's folder as `flume ack exited` writes it.
pub fn exits(world: &World, name: &str, entry: u32, start: u32, code: i32) {
    world.store.put_file(
        &World::id("update", name),
        &ran_file(world, name, entry, start, flume_core::command::EXIT),
        &format!("{{\"exit\":{code}}}\n"),
    );
}

/// update@1's place `name`, launched, its move's launcher's word standing
/// and its run read begun.
pub fn begun_move(world: &World, name: &str) -> Result<PlaceId, String> {
    let id = launched_update(world, name)?;
    launcher_says(world, name, 1, 1, true);
    world.settle(&id);
    ensure_eq!(
        the_move(world, name, 1)?.state,
        StageState::Begun,
        "the move once its launcher's word stands"
    );
    Ok(id)
}

fn a_move_that_commits(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let id = begun_move(&world, "a")?;
    world.commit("update/a", &["pins.lock"]);
    exits(&world, "a", 1, 1, 0);
    world.settle(&id);
    let run = the_move(&world, "a", 1)?;
    ensure_eq!(run.state, StageState::Delivered, "the move's session");
    let end = run.end.ok_or("the move's end was not recorded")?;
    ensure_eq!(
        end.ran.as_ref().and_then(|ran| ran.exit),
        Some(0),
        "the exit recorded"
    );
    ensure!(
        !run.start.is_some_and(|start| !start.exited()),
        "the run is still live"
    );
    ensure!(
        world
            .terminal
            .log
            .calls()
            .iter()
            .any(|call| call.starts_with("close ") && call.contains("main.move#1/1")),
        "the run was not closed"
    );
    ensure_eq!(
        (
            super::statecharts::at(&world, &id, "main.move.run"),
            super::statecharts::at(&world, &id, "main"),
        ),
        (Some("passed".to_string()), Some("passed".to_string())),
        "the regions at the settle the move was delivered, the place gone on to its next state at its next tick"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    Ok(())
}

fn a_move_that_commits_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = begun_move(&world, "a")?;
    exits(&world, "a", 1, 1, 0);
    world.settle(&id);
    let run = the_move(&world, "a", 1)?;
    ensure_eq!(run.state, StageState::Failed, "the move's session");
    let words = run.end.and_then(|end| end.words).unwrap_or_default();
    ensure!(
        words.contains("main.move#1/1")
            && words.contains("exited with 0")
            && words.contains("committed nothing"),
        "the failure's words: {words}"
    );
    Ok(())
}

fn began_otherwise_and_stopped_with_no_exit(_: &()) -> Outcome {
    let world = World::new();
    let id = launched_update(&world, "a")?;
    launcher_says(&world, "a", 1, 1, false);
    world.settle(&id);
    let run = the_move(&world, "a", 1)?;
    ensure_eq!(
        run.state,
        StageState::Failed,
        "the move that began otherwise"
    );
    let words = run.end.and_then(|end| end.words).unwrap_or_default();
    ensure!(
        words.contains("began otherwise") && words.contains("FLUME_STAGE"),
        "the failure's words: {words}"
    );

    let world = World::new();
    let id = begun_move(&world, "b")?;
    world.terminal.set_state(
        &World::identity("update", "b", "main.move#1/1", 1),
        AgentState::Stopped,
    );
    world.settle(&id);
    let run = the_move(&world, "b", 1)?;
    ensure_eq!(run.state, StageState::Failed, "the move that stopped");
    let end = run.end.ok_or("the move's end was not recorded")?;
    let words = end.words.unwrap_or_default();
    ensure!(
        words.contains("stopped with no exit recorded"),
        "the failure's words: {words}"
    );
    ensure_eq!(end.ran.and_then(|ran| ran.exit), None, "the exit recorded");
    Ok(())
}

/// When the exit of a run is told, of the settle that reads it twice: once
/// before it asks whether the run's program lives, and once after it heard
/// that program gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    /// Before the first read.
    BeforeBoth,
    /// After the first read and before the program ends.
    BetweenBeforeTheEnd,
    /// After the program was heard gone, as what the run left is taken in.
    BetweenAfterTheEnd,
    /// After the second read and before the end is written.
    AfterBoth,
    /// Once the run was judged, its end written.
    OnceJudged,
    /// Never: the run was killed.
    Never,
}

/// The place `name` whose move began and committed, settled once while the
/// program ends just after the first read of the exit, 0, which is told as
/// `told` says. No clock moves.
fn settled_as(world: &World, name: &str, told: Told) -> Result<PlaceId, String> {
    let id = begun_move(world, name)?;
    world.commit(&format!("update/{name}"), &["pins.lock"]);
    let identity = World::identity("update", name, "main.move#1/1", 1);
    let start = the_move(world, name, 1)?.start.ok_or("no start")?;
    let secret = start.secret.0;
    let path = ran_file(world, name, 1, 1, flume_core::command::EXIT);
    let tells = {
        let (engine, identity) = (world.engine(), identity.to_string());
        move || {
            engine
                .exited(&identity, &secret, 0)
                .expect("the exit is taken");
        }
    };
    let ends = {
        let terminal = world.terminal.clone();
        move || terminal.set_state(&identity, AgentState::Stopped)
    };
    let mut after = None;
    let engine = world.engine();
    let engine = match told {
        Told::BeforeBoth => {
            tells();
            ends();
            engine
        }
        Told::BetweenBeforeTheEnd => {
            world.store.after_next_read(&path, move || {
                tells();
                ends();
            });
            engine
        }
        Told::BetweenAfterTheEnd => {
            world.store.after_next_read(&path, ends);
            let tells = std::sync::Mutex::new(Some(tells));
            engine.with_left(std::sync::Arc::new(move |_, _| {
                if let Some(tells) = tells.lock().expect("what is left").take() {
                    tells();
                }
                vec![]
            }))
        }
        Told::AfterBoth => {
            let (store, again) = (world.store.clone(), path.clone());
            world.store.after_next_read(&path, move || {
                ends();
                store.after_next_read(&again, tells);
            });
            engine
        }
        Told::OnceJudged => {
            world.store.after_next_read(&path, ends);
            after = Some(tells);
            engine
        }
        Told::Never => {
            world.store.after_next_read(&path, ends);
            engine
        }
    };
    engine.settle(Some(&id));
    if let Some(tells) = after {
        tells();
    }
    Ok(id)
}

fn an_exit_told_in_each_order(_: &()) -> Outcome {
    for told in [
        Told::BeforeBoth,
        Told::BetweenBeforeTheEnd,
        Told::BetweenAfterTheEnd,
    ] {
        let world = World::new();
        world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
        settled_as(&world, "a", told)?;
        let run = the_move(&world, "a", 1)?;
        ensure_eq!(
            (
                run.state,
                run.end.and_then(|end| end.ran).and_then(|ran| ran.exit)
            ),
            (StageState::Delivered, Some(0)),
            format!("the move whose exit is told {told:?}")
        );
    }

    for (told, exit) in [
        (Told::AfterBoth, Some(0)),
        (Told::OnceJudged, Some(0)),
        (Told::Never, None),
    ] {
        let world = World::new();
        world.kinds.set_kinds(REPOSITORY, vec![update()]);
        let id = settled_as(&world, "a", told)?;
        let ends = |world: &World| {
            let events = world.drive.events();
            events
                .iter()
                .filter(|event| event.name() == STAGE_ENDED)
                .filter(|event| event.args()["stage"] == "main.move#1/1")
                .count()
        };
        // Judged at the settle that heard the program gone, and not again.
        for _ in 0..3 {
            let run = the_move(&world, "a", 1)?;
            ensure_eq!(run.state, StageState::Failed, format!("the move, {told:?}"));
            ensure_eq!(ends(&world), 1, format!("the ends of the move, {told:?}"));
            let status = world.status(&id)?;
            let end = status
                .stages
                .iter()
                .find(|stage| stage.name == "main.move#1/1")
                .and_then(|stage| stage.end.clone())
                .ok_or("status gives the move no end")?;
            ensure_eq!(
                end.ran.and_then(|ran| ran.exit),
                exit,
                format!("status's exit, {told:?}")
            );
            let words = end.words.unwrap_or_default();
            ensure!(
                words.contains("stopped with no exit recorded")
                    && words.contains("exited with 0") == exit.is_some(),
                "status's words, {told:?}: {words}"
            );
            world.settle(&id);
        }
    }
    Ok(())
}

fn a_terminal_that_reads_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = begun_move(&world, "a")?;
    world.terminal.set_state(
        &World::identity("update", "a", "main.move#1/1", 1),
        AgentState::Unknown,
    );
    for _ in 0..3 {
        world.settle(&id);
        world.host.advance(600);
    }
    ensure_eq!(
        the_move(&world, "a", 1)?.state,
        StageState::Begun,
        "the move a terminal reads nothing of"
    );
    Ok(())
}

/// Each write of the world's store from now on: how many `v10.StageEnded`
/// the fake drive store took before it, and whether the place's held state
/// recorded the move's failed end before it.
type Writes = std::sync::Arc<std::sync::Mutex<Vec<(usize, bool)>>>;

/// Arms the world's store's next write to record [`Writes`], and the one
/// after it.
fn watch(
    store: std::sync::Arc<crate::kept::Kept>,
    drive: std::sync::Arc<flume_fakes::FakeDriveStore>,
    id: PlaceId,
    seen: Writes,
) {
    let hooked = store.clone();
    hooked.before_next_write(move || {
        let taken = drive
            .events()
            .iter()
            .filter(|event| event.name() == STAGE_ENDED)
            .count();
        let recorded = store
            .held(&id)
            .is_some_and(|held| failed_end_recorded(&held));
        seen.lock().expect("the writes").push((taken, recorded));
        watch(store, drive, id, seen);
    });
}

/// Whether `held` records the move's failed end.
fn failed_end_recorded(held: &HeldState) -> bool {
    held.ends.iter().any(|end| {
        matches!(&end.of, EndOf::Stage { stage, state: StageState::Failed, .. } if stage == "main.move#1/1")
    })
}

fn a_failed_run_in_the_store(_: &()) -> Outcome {
    let world = World::new();
    let id = begun_move(&world, "a")?;
    let seen = Writes::default();
    watch(
        world.store.clone(),
        world.drive.clone(),
        id.clone(),
        seen.clone(),
    );
    exits(&world, "a", 1, 1, 2);
    world.settle(&id);
    world.settle(&id);
    let writes = seen.lock().expect("the writes").clone();
    ensure_eq!(
        writes.first(),
        Some(&(0, false)),
        "the ends taken and recorded before the first write watched"
    );
    ensure!(
        writes
            .iter()
            .all(|(taken, recorded)| *taken == usize::from(*recorded)),
        "a write apart holds v10.StageEnded or the end that it records: {writes:?}"
    );
    ensure!(
        world.held(&id).as_ref().is_some_and(failed_end_recorded),
        "no write recorded the failed end"
    );
    let events = world.drive.events();
    let ended = events
        .iter()
        .find(|event| event.name() == STAGE_ENDED)
        .ok_or("no v10.StageEnded committed")?;
    ensure_eq!(
        ended.args()["end_number"],
        serde_json::json!(1),
        "the end's number"
    );
    ensure_eq!(
        ended.args()["outcome"],
        serde_json::json!("failed"),
        "the end's outcome"
    );
    let place = world
        .drive
        .place(
            &flume_core::drive::store_id(world.held(&id).and_then(|held| held.trace).as_ref())
                .ok_or("the place names no store id")?,
        )?
        .ok_or("the store holds no place")?;
    let run = place
        .run("main.move#1/1", 1)
        .ok_or("the store holds no run 1 of the move")?;
    ensure_eq!(
        run.ends
            .iter()
            .map(|end| end.outcome.as_str())
            .collect::<Vec<_>>(),
        vec!["failed"],
        "the store's ends of the run"
    );
    let status = world.status(&id)?;
    let stage = status
        .stages
        .iter()
        .find(|stage| stage.name == "main.move#1/1")
        .ok_or("status gives no move")?;
    ensure_eq!(stage.state, StageState::Failed, "status's move");
    ensure_eq!(
        stage
            .end
            .as_ref()
            .and_then(|end| end.ran.as_ref())
            .and_then(|ran| ran.exit),
        Some(2),
        "status's exit"
    );
    Ok(())
}

/// The status of the host's agents.
fn host_status(world: &World) -> Result<flume_core::HostStatus, String> {
    match world.engine.status(None) {
        flume_core::Answer::Status { host, .. } => Ok(host),
        other => Err(format!("status answered {other:?}")),
    }
}

fn a_host_whose_bound_is_spent(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    launched(&world.engine.launch(&launch("fix", "one", Some("the work"))))?;
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let id = launched_update(&world, "a")?;
    let run = the_move(&world, "a", 1)?;
    let start = run.start.ok_or("the move did not start")?;
    ensure!(
        !start.exited() && start.command,
        "the move's start: {start:?}"
    );
    ensure_eq!(start.account, None, "the run's account");
    ensure!(
        start.prompt.text.is_empty(),
        "the run was given a prompt: {}",
        start.prompt.text
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    ensure_eq!(world.terminal.log.count("run"), 1, "commands run");
    ensure_eq!(
        world.terminal.ran(&start.identity).is_some(),
        true,
        "the terminal ran the move"
    );
    ensure!(
        world
            .agent
            .log
            .calls()
            .iter()
            .all(|call| !call.contains("main.move")),
        "the agent seam was asked of the run: {:?}",
        world.agent.log.calls()
    );
    let host = host_status(&world)?;
    ensure_eq!(host.running, 1, "agents running");
    ensure!(host.queue.is_empty(), "the host's queue: {:?}", host.queue);
    world.settle(&id);
    ensure_eq!(
        host_status(&world)?.running,
        1,
        "agents running after a settle"
    );
    Ok(())
}

fn the_runs_start(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![update()]);
    let drive = world.drive.clone();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
    let at_run = seen.clone();
    world.terminal.before_next_open(move || {
        let started = drive
            .events()
            .iter()
            .filter(|event| event.name() == STAGE_STARTED)
            .count();
        *at_run.lock().expect("the count") = Some(started);
    });
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let run = the_move(&world, "a", 1)?;
    let start = run.start.ok_or("the move did not start")?;
    ensure_eq!(start.n, 1, "the start's number");
    ensure!(start.command, "the start is not marked a command's");
    ensure_eq!(start.account, None, "the run's account");
    ensure_eq!(
        start.identity,
        World::identity("update", "a", "main.move#1/1", 1),
        "the run's identity"
    );
    ensure_eq!(
        start.start_record.program,
        format!("{}/{MOVE}", World::id("update", "a").0),
        "the program its record names"
    );
    ensure_eq!(
        start.start_record.account,
        None,
        "the account its record names"
    );
    let mut names: Vec<&str> = start.start_record.env.keys().map(String::as_str).collect();
    names.sort_unstable();
    ensure_eq!(
        names,
        vec![
            "FLUME_AGENT",
            "FLUME_PLACE",
            "FLUME_PLACE_ID",
            "FLUME_RECIPIENT",
            "FLUME_STAGE"
        ],
        "the variables its record holds"
    );
    ensure_eq!(
        *seen.lock().expect("the count"),
        Some(1),
        "the runs committed when the terminal ran the move"
    );
    Ok(())
}

fn one_run_no_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = launched_update(&world, "a")?;
    ensure_eq!(world.terminal.log.count("run"), 1, "commands run");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let identity = World::identity("update", "a", "main.move#1/1", 1);
    let command = world
        .terminal
        .ran(&identity)
        .ok_or("the terminal ran no move")?;
    ensure_eq!(command.program.as_str(), "/bin/sh", "the run's program");
    ensure_eq!(command.kind, None, "the run's kind");
    ensure!(command.prompt_args.is_empty(), "the run carries a prompt");
    let script = command.args.first().ok_or("the run names no script")?;
    ensure_eq!(command.args.len(), 1, "the run's arguments");
    ensure!(
        script.starts_with(&world.store.folder(&id)),
        "the script lies outside the place's folder: {script}"
    );
    let (text, mode) = world
        .store
        .file(script)
        .ok_or("the script was not written")?;
    ensure_eq!(mode, 0o600, "the script's mode");
    ensure_eq!(
        command.files.get(script),
        Some(&text),
        "the script among the command's files"
    );
    for word in [
        flume_fakes::LAUNCHER.to_string(),
        format!("{}/{MOVE}", id.0),
        params_of(&world, &id),
    ] {
        ensure!(
            text.contains(&format!("'{word}'")),
            "the script holds not {word} quoted whole: {text}"
        );
    }
    let mut names: Vec<&str> = command.env.keys().map(String::as_str).collect();
    names.sort_unstable();
    ensure_eq!(
        names,
        vec![
            "FLUME_AGENT",
            "FLUME_PLACE",
            "FLUME_PLACE_ID",
            "FLUME_RECIPIENT",
            "FLUME_RECORD",
            "FLUME_SECRET",
            "FLUME_STAGE"
        ],
        "the run's environment"
    );
    Ok(())
}

/// command-stages' "The run's place id".
fn the_runs_place_id(_: &()) -> Outcome {
    let world = World::new();
    let id = launched_update(&world, "a")?;
    let store_id = world
        .status(&id)?
        .store_id
        .ok_or("status gives the place no store_id")?;
    let identity = World::identity("update", "a", "main.move#1/1", 1);
    let command = world
        .terminal
        .ran(&identity)
        .ok_or("the terminal ran no move")?;
    ensure_eq!(
        command.env.get(flume_core::PLACE_ID_VARIABLE),
        Some(&store_id),
        "the run's FLUME_PLACE_ID"
    );
    ensure_eq!(
        command.env.get(flume_core::RECIPIENT_VARIABLE),
        Some(&world.address(&id)?),
        "whom the run's commands act as"
    );
    let started: Vec<String> = world
        .drive
        .events()
        .iter()
        .filter(|event| event.name() == STAGE_STARTED)
        .filter(|event| event.args()["stage"] == "main.move#1/1")
        .filter_map(|event| event.place().map(str::to_string))
        .collect();
    ensure_eq!(
        started,
        vec![store_id.clone()],
        "the place the run's StageStarted names"
    );
    let start = the_move(&world, "a", 1)?
        .start
        .ok_or("the move did not start")?;
    ensure_eq!(
        start.start_record.env.get(flume_core::PLACE_ID_VARIABLE),
        Some(&flume_core::variable_digest(
            &start.secret,
            flume_core::PLACE_ID_VARIABLE,
            &store_id
        )),
        "the digest of FLUME_PLACE_ID its record holds"
    );
    ensure!(
        start
            .start_record
            .env
            .values()
            .all(|digest| !digest.contains(&store_id)),
        "the record holds the place's id: {:?}",
        start.start_record.env
    );
    Ok(())
}

/// The session `main.move#<entry>/1` of update@1's place `name`.
pub fn the_move(world: &World, name: &str, entry: u32) -> Result<StageHeld, String> {
    let held = world
        .held(&World::id("update", name))
        .ok_or("the place holds no state")?;
    let session = format!("main.move#{entry}/1");
    held.stages
        .into_iter()
        .find(|stage| stage.name == session)
        .ok_or(format!("no session {session}"))
}

/// update@1 launched as `name` with `PARAMS`.
pub fn launched_update(world: &World, name: &str) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![update()]);
    launched(&world.engine.launch(&update_launch(name, Some(PARAMS))))?;
    Ok(World::id("update", name))
}

fn a_program_beside_the_repositorys_declaration(_: &()) -> Outcome {
    let world = World::new();
    let id = launched_update(&world, "a")?;
    let session = the_move(&world, "a", 1)?
        .session
        .ok_or("the move holds no session")?;
    ensure_eq!(
        session.command,
        vec![
            format!("{}/{MOVE}", id.0),
            "--level".to_string(),
            params_of(&world, &id),
        ],
        "the run's words"
    );
    ensure_eq!(
        session.declared.deliverables,
        vec![Deliverable::Commits],
        "what the run delivers"
    );
    ensure!(
        session.declared.agents.is_empty() && session.declared.prompt.is_empty(),
        "the run has an agent or a prompt: {:?}",
        session.declared
    );
    Ok(())
}

fn the_runs_words(_: &()) -> Outcome {
    let world = World::new();
    let id = launched_update(&world, "a")?;
    world.settle(&id);
    let held = world.held(&id).ok_or("the place holds no state")?;
    let document = serde_json::to_string(&held).unwrap_or_default();
    let prompts: Vec<String> = held
        .stages
        .iter()
        .filter_map(|stage| stage.start.as_ref())
        .map(|start| start.prompt.text.clone())
        .collect();
    let events: Vec<String> = world
        .drive
        .events()
        .iter()
        .map(|event| event.args().to_string())
        .collect();
    let words = the_move(&world, "a", 1)?
        .session
        .map(|session| session.command)
        .unwrap_or_default();
    for text in ["\"level\"", "patch", "weir\"]"] {
        ensure!(!document.contains(text), "the held state holds {text}");
        ensure!(
            prompts.iter().all(|prompt| !prompt.contains(text)),
            "a prompt holds {text}"
        );
        ensure!(
            events.iter().all(|event| !event.contains(text)),
            "an event holds {text}"
        );
        ensure!(
            words.iter().all(|word| !word.contains(text)),
            "a word holds {text}"
        );
    }
    Ok(())
}

/// The path of the place's own `params` in the fake store's folder.
pub fn params_of(world: &World, place: &PlaceId) -> String {
    format!("{}/{}", world.store.folder(place), flume_core::PARAMS_FILE)
}

fn parameters_kept_whole(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![update()]);
    let text = "{\"level\": \"it's \\\"major\\\"\"}\n{{brief}} $HOME `date`\nnot JSON at all\n";
    launched(&world.engine.launch(&update_launch("a", Some(text))))?;
    let id = World::id("update", "a");
    let path = params_of(&world, &id);
    ensure_eq!(
        world.store.file(&path).map(|(kept, _)| kept),
        Some(text.to_string()),
        "the parameters kept"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(
        held.place.params.as_deref(),
        Some(path.as_str()),
        "the place records the file's path"
    );
    let document = serde_json::to_string(&held).unwrap_or_default();
    for line in text.lines() {
        ensure!(
            !document.contains(line),
            "the held state holds the parameters' line {line:?}"
        );
    }
    Ok(())
}

fn a_kind_with_no_command_stage(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("the work"))))?;
    launched(&world.engine.launch(&Launch {
        params: Some(PARAMS.into()),
        ..launch("fix", "two", Some("the work"))
    }))?;
    ensure_eq!(
        world
            .store
            .file(&params_of(&world, &World::id("fix", "one"))),
        None,
        "the place launched with no parameters holds none"
    );
    ensure_eq!(
        world
            .store
            .file(&params_of(&world, &World::id("fix", "two")))
            .map(|(kept, _)| kept),
        Some(PARAMS.to_string()),
        "the place launched with parameters holds them"
    );
    Ok(())
}

fn a_launch_refused_after_its_parameters_were_read(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![update()]);
    world.kinds.set_binding(
        REPOSITORY,
        Binding {
            place: Some("trees".into()),
            change: Some("plans".into()),
            merge_queue: None,
            claims: None,
        },
    );
    refused(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let id = World::id("update", "a");
    ensure_eq!(
        world.store.file(&params_of(&world, &id)),
        None,
        "a params file kept"
    );
    ensure!(
        world.store.every_text().iter().all(|text| text != PARAMS),
        "the store holds the parameters"
    );
    nothing_made(&world)
}

fn no_parameters_for_a_command_that_asks_for_them(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![update()]);
    let reason = refused(&world.engine.launch(&update_launch("a", None)))?;
    nothing_made(&world)?;
    ensure!(
        reason.contains("main.move") && reason.contains("parameters"),
        "the refusal names not the stage and the parameters: {reason}"
    );
    Ok(())
}

/// A launch of `kind` with parameters refused, its words, and nothing
/// made: no place, no held state, no agent opened and no command run
/// (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
fn refused_whole(world: &World, kind: Kind) -> Result<String, String> {
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let reason = refused(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    nothing_made(world)?;
    Ok(reason)
}

/// Nothing made of a refused launch: no place, no held state, no agent
/// opened and no command run.
fn nothing_made(world: &World) -> Outcome {
    ensure_eq!(world.place.log.count("make"), 0, "places made");
    ensure_eq!(world.store.events(), 0, "events written");
    ensure!(world.store.places().is_empty(), "held state was left");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(world.terminal.log.count("run"), 0, "commands run");
    Ok(())
}

/// update@1 whose move runs `program` with `arguments`.
fn moving(program: CommandProgram, arguments: &[&str]) -> Kind {
    update_of(UPDATE, command_stage(program, arguments, None))
}

fn a_program_outside_the_declarations_folder(_: &()) -> Outcome {
    for program in ["/usr/local/bin/move", "../bin/move"] {
        let world = World::new();
        let reason = refused_whole(
            &world,
            moving(CommandProgram::Repository(program.into()), &["{{params}}"]),
        )?;
        ensure!(
            reason.contains("main.move") && reason.contains(program),
            "the refusal names not the stage and {program}: {reason}"
        );
    }
    // A program the repository does not hold: the kinds profile's read
    // answers could not be read, naming the command.
    let world = World::new();
    world.kinds.unreadable_kinds(
        REPOSITORY,
        "kinds.update.regions.main.states.move.params.command: its program .config/bin/gone is not in main",
    );
    let reason = refused(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    nothing_made(&world)?;
    ensure!(
        reason.contains("params.command") && reason.contains("bin/gone"),
        "the refusal names not the command and its program: {reason}"
    );
    Ok(())
}

fn a_part_or_a_parameter_a_command_does_not_take(_: &()) -> Outcome {
    let world = World::new();
    let reason = refused_whole(
        &world,
        moving(CommandProgram::Repository(MOVE.into()), &["{{brief}}"]),
    )?;
    ensure!(
        reason.contains("main.move") && reason.contains("{{brief}}"),
        "the refusal names not the stage and the part: {reason}"
    );
    let world = World::new();
    let mut moves = command_stage(
        CommandProgram::Repository(MOVE.into()),
        &["{{params}}"],
        None,
    );
    moves.prompt = Some("Move the pins.".into());
    let reason = refused_whole(&world, update_of(UPDATE, moves))?;
    ensure!(
        reason.contains("main.move") && reason.contains("prompt"),
        "the refusal names not the stage and its prompt: {reason}"
    );
    Ok(())
}

fn no_command(_: &()) -> Outcome {
    let world = World::new();
    let mut moves = command_stage(CommandProgram::Repository(MOVE.into()), &[], None);
    moves.command = None;
    let reason = refused_whole(&world, update_of(UPDATE, moves))?;
    ensure!(
        reason.contains("main.move") && reason.contains("`command`"),
        "the refusal names not the state and its command: {reason}"
    );
    Ok(())
}

/// command-stages' "A program that is missing".
fn a_program_that_is_missing(_: &()) -> Outcome {
    let taken = UPDATE.replacen(
        r#"{ when = { final = "failed" }, to = "fix" }"#,
        r#"{ when = { ev = "stage.exit", is = 127 }, to = "fix" }"#,
        1,
    );
    for text in [UPDATE, &taken] {
        let world = World::new();
        let moves = command_stage(CommandProgram::Named("mover".into()), &[], None);
        world
            .kinds
            .set_kinds(REPOSITORY, vec![update_of(text, moves)]);
        launched(&world.engine.launch(&update_launch("a", None)))?;
        let word =
            r#"{"at":1,"matched":true,"missing":{"program":"mover","looked_in":"/usr/bin:/bin"}}"#;
        world.store.put_file(
            &World::id("update", "a"),
            &ran_file(&world, "a", 1, 1, flume_core::command::LAUNCHED),
            &format!("{word}\n"),
        );
        exits(&world, "a", 1, 1, 127);
        world.settle(&World::id("update", "a"));
        let end = the_move(&world, "a", 1)?.end.ok_or("the move has no end")?;
        let words = end.words.unwrap_or_default();
        ensure!(
            words.starts_with("`main.move#1/1` exited with 127")
                && words
                    .ends_with("; its program mover is in no folder of its PATH, /usr/bin:/bin"),
            "the end's words: {words}"
        );
        ensure!(
            ["equip", "readiness", "set up"]
                .iter()
                .all(|word| !words.contains(word)),
            "the end speaks of a setup: {words}"
        );
    }
    Ok(())
}
