# Verification

The work was read at `1c8872e2a4`, the head of `bolt/flume-next`, with the two commits of this stage on it. It holds each requirement of this change.

## Checks

- The tests were not run by me. They ran whole and green for conformance, core and the program at `e69fe80cb1`, on another computer. `crates/` is the same there as at `1c8872e2a4`, so that run read all the code of this change but this stage's commit.
- Owed, on the bolt's newest head before main: the whole tests. No run has read this stage's one new test, `a_rules_help_says_who_gets_its_name`, or its change to the scenario "piece rules: status names them".
- The merge queue's whole checks were not run by hand here. Run once: the format of the tree, and clippy with warnings denied over all targets of `flume` and `flume-conformance`, which type checks both. Both passed.
- `openspec validate each-rule-of-a-piece-stands-whole-at-its-start --strict`: valid. `openspec instructions apply`: 19 of 19 tasks done.

## Requirements

| Requirement | Code | Test |
|---|---|---|
| launching: A launch may name rules | `flume-core/src/machine/files.rs`, `launch_ids.rs` | "piece rules: a place keeps its launch's rules", "piece rules: a launch's id with other rules is told so" |
| launching: A launch whose rules cannot stand is refused | `flume-core/src/context.rs` (`refused_rules`), `launch.rs` | "piece rules: a rule that is none refuses the launch", "piece rules: a rule that holds a start's secret refuses the launch" |
| piece-rules: The names of the work's rules go to each source | `flume-core/src/context.rs` (`asked`) | "stage context: a source gets its entry and the work's rules", "stage context: each stage of a statechart gets its own list" |
| place-profile: A command of the repository answers in a place; A command that gives no whole text answers why | `flume/src/profiles/place/git_worktree/mod.rs` (`printed`) | `a_command_of_the_repository_answers_in_its_place` |
| host-queue: A stage waiting for room gives the first reason that holds it | `flume-core/src/room.rs` (`wants`, `room_wanted`) | `each_reason_in_the_persons_form`, "stage context: an unasked source comes before room" |
| place-status: Status gives the rules of a place | `flume-core/src/status.rs`, `flume/src/commands/print.rs` | "piece rules: status names them", `a_places_rules_line` |
| base-places: A fix carries its base place's rules | `flume-core/src/fixes.rs` | "piece rules: a bolt's fix gets them" |
| command-line: launch takes the rules of the work | `flume/src/commands/mod.rs`, `mcp.rs` | `launch_passes_its_rules_to_the_core`, `the_launch_tools_input_takes_rules`, `a_rules_help_says_who_gets_its_name` |

## Mended here

- **The code departed from both changes in one place.** The `launch` tool over MCP said that each agent gets the full text of each rule. Flume hands the names to the command of each source that a stage's `context` asks, as `4645144a05` decided. The tool says so now, and a test holds its words beside the help of `--rule`.
- **A scenario claimed what its test did not hold.** "Rules in status" says that status runs no command. Its test now has a stage that asks one, and counts the commands.

## Text put right

`4645144a05` (each stage lists what its agent starts with) holds where it changed what this change said:

- `specs/command-line/spec.md`: the help of the flag and of the tool both say who gets the names, with a scenario.
- `specs/place-profile/spec.md`: the command reads what the core hands it on its standard input, with a scenario.
- `specs/place-status/spec.md`: the scenario names a stage that asks a command.
- `specs/host-queue/spec.md`: line breaks alone.
- `design.md` and `proposal.md`: the accepted versions of the claims. `flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands@68308b25f726` allows a source's command, so the design departs from no claim.
- `tasks.md` 1.2, 1.3, 1.4, 2.1, 2.3, 2.5, 3.2, 3.7 and 3.9, and each check that names the rules' scenarios: the tests that stand.
