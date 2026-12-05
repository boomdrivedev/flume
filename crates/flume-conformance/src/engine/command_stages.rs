//! Command stages (223, 224, S130): a statechart kind's state that runs
//! the command template runs one declared command in place of an agent,
//! filled from the launch's parameters, through the stream's terminal by
//! flume's launcher, ended by its recorded exit and the place's branch,
//! its failure taken on as the kind says or waited on, and run again by a
//! retry. Each scenario runs update@1, the update ladder's kind: its move
//! a command, and its fix a stage of one agent.

use super::world::*;
use crate::Scenario;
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
    vec![]
}
