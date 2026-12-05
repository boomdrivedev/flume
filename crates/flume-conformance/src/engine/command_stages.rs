//! Command stages (223, 224, S130): a statechart kind's state that runs
//! the command template runs one declared command in place of an agent,
//! filled from the launch's parameters, through the stream's terminal by
//! flume's launcher, ended by its recorded exit and the place's branch,
//! its failure taken on as the kind says or waited on, and run again by a
//! retry. Each scenario runs update@1, the update ladder's kind: its move
//! a command, and its fix a stage of one agent.

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

/// update@1's statechart: `main.move` runs the command template, on to
/// `passed` once it passes and to `main.fix` once it fails; `main.fix` a
/// stage of agents, on to `passed` once it passes; landing (223, 224).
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
/// beside the repository's declaration (223).
pub const MOVE: &str = ".config/bin/move";

/// A command stage's parameters: `program` and then `arguments`, its
/// failures taken on no more than `limit` times where it names one (223,
/// 224).
pub fn command_stage(
    program: CommandProgram,
    arguments: &[&str],
    limit: Option<u32>,
) -> ChartStage {
    ChartStage {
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
    }
}

/// update@1 of the statechart `text`, its `main.move` the command stage
/// `moves` and its `main.fix` a stage of one agent delivering commits,
/// prompted with the brief (223, 224).
pub fn update_of(text: &str, moves: ChartStage) -> Kind {
    chart_kind(
        "update",
        text,
        vec![
            ("main.move", moves),
            (
                "main.fix",
                chart_stage(listed(1), Deliverable::Commits, "Fix the move: {{brief}}."),
            ),
        ],
    )
}

/// update@1, its move `bin/move --level {{params}}` beside the
/// repository's declaration, its failures taken on as flume's default
/// bound allows (223).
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
    ]
}

/// The session `main.move#<entry>/1` of update@1's place `name`.
fn the_move(world: &World, name: &str, entry: u32) -> Result<StageHeld, String> {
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
fn launched_update(world: &World, name: &str) -> Result<PlaceId, String> {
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
    let document = serde_json::to_string(&HeldDocument::of(&held)).unwrap_or_default();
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
        .map(|event| event.json().to_string())
        .collect();
    let words = the_move(&world, "a", 1)?
        .session
        .map(|session| session.command)
        .unwrap_or_default();
    for text in ["\"level\"", "patch", "weir\"]"] {
        ensure!(!document.contains(text), "the held document holds {text}");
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
fn params_of(world: &World, place: &PlaceId) -> String {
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
    let document = serde_json::to_string(&HeldDocument::of(&held)).unwrap_or_default();
    for line in text.lines() {
        ensure!(
            !document.contains(line),
            "the held document holds the parameters' line {line:?}"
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
/// made: no place, no held state, no agent opened and no command run (4;
/// core.8).
fn refused_whole(world: &World, kind: Kind) -> Result<String, String> {
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let reason = refused(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    nothing_made(world)?;
    Ok(reason)
}

/// Nothing made of a refused launch: no place, no held state, no agent
/// opened and no command run (4; core.8).
fn nothing_made(world: &World) -> Outcome {
    ensure_eq!(world.place.log.count("make"), 0, "places made");
    ensure_eq!(world.store.log.count("write"), 0, "held states written");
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
