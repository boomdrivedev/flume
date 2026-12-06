# Verify: a-statechart-kind-runs-a-command-stage

Verified on `change/a-statechart-kind-runs-a-command-stage` at
`f1402ea`, cut from `bolt/a-kinds-stage-runs-one-command` (merge base
`d389c44`), on 2026-12-05.

**Outcome: the work falls short, and the change is not archived.** The
whole checks pass, and so does OpenSpec. But two of the crates' tests
fail when they run as the repository runs its suites, through sluice:

1. `crates/flume-fakes/tests/fakes.rs:3466`
   `the_fake_kinds_reads_a_held_statechart`. Commit `007e7cef1` changed
   the fake kinds' refusal of unreadable templates' text to "the
   templates' text could not be read: …" (`crates/flume-fakes/src/kinds.rs:426`).
   The test still expects words holding `stage template`. It panics:
   `the templates' text could not be read: line 1, column 13: unclosed
   table, expected ']'`. The test fails the same way wherever it runs.
2. `crates/flume/tests/commands.rs:2593`
   `the_launcher_becomes_the_command_once_its_start_matches`. The test's
   stand-in program finds its parent with `ps -o comm= -p "$PPID"`.
   Sluice runs suites in a sandbox that refuses `/bin/ps`
   (`sh: /bin/ps: Operation not permitted`, exit 126), so the file holds
   nothing. The test panics with `the program's parent is no shell of
   its script: ` (empty). The rest of the test, "A start that differs"
   included, never runs under sluice. The same test passes when run
   directly (`devenv shell -- cargo test -p flume --test commands
   the_launcher_becomes_the_command_once_its_start_matches`: 1 passed),
   so the behavior holds. The fault is the test's: it needs a tool the
   suite's sandbox refuses.

The code stage must fix both. Every other test, scenario and check
below passes.

## The whole checks

`devenv shell -- sluice exec bolt/a-kinds-stage-runs-one-command` ran
the gate's checks, `#check-static`, for the projects that the branch's
changes affect. Its outcome: **passed: 14 tasks**, exit 0. Sluice
recorded the 14 results under their keys for `f1402ea`.

| task | outcome |
|---|---|
| `root:format` | passed |
| `nix:typecheck` | passed |
| `events:format`, `events:lint` | passed |
| `seams:format`, `seams:lint` | passed |
| `core:format`, `core:lint` | passed |
| `fakes:format`, `fakes:lint` | passed |
| `conformance:format`, `conformance:lint` | passed |
| `flume:format`, `flume:lint` | passed |

## OpenSpec

- `openspec instructions apply --change a-statechart-kind-runs-a-command-stage --json`:
  `state` is `all_done`, progress 38 of 38, no task left undone.
- `openspec validate a-statechart-kind-runs-a-command-stage --strict`:
  `Change 'a-statechart-kind-runs-a-command-stage' is valid`.

## The tests behind the scenarios

The gate runs no test. To show that each scenario holds, the crates'
tests ran through sluice beside the whole checks, as `CLAUDE.md` runs
suites (`sluice exec bolt/a-kinds-stage-runs-one-command -- …`):

| run | outcome |
|---|---|
| `moon run core:test` | 120 passed, 0 failed |
| `moon run seams:test` | 148 passed, 0 failed |
| `moon run events:test` | every binary passed (2, 11, 1, 14, 3) |
| `moon run conformance:test` | every binary passed (10, 3, 2, 15, 1), the engine's scenarios among them |
| `moon run conformance:coverage` | passed |
| `cargo test -p flume -p flume-fakes --no-fail-fast` | **2 targets failed**: `-p flume --test commands` (23 passed, 1 failed) and `-p flume-fakes --test fakes` (77 passed, 1 failed). lib 481, main 2, `command_line` 22, `host` 33, `profiles` 237, `scratch` 2, `socket` 29, `telemetry` 6 passed |
| `moon run site:build` | passed, 18 pages built |

The tools tests `a_command_runs_in_a_herdr_pane` and
`a_command_runs_in_a_rex_block` belong to the `check-tools` layer, which
needs the pinned herdr and Rex. They were not run here. Each one exists
where its task puts it.

## The specs against the work

Each delta spec was read against the test or scenario that its task
names. Every one of those exists where the task puts it.

### command-stages (ADDED)

The scenarios are in `crates/flume-conformance/src/engine/command_stages.rs`,
which runs among the engine's scenarios. update@1's `main.move` runs
`bin/move --level {{params}}` by `command`, and `main.fix` is a stage of
one agent. `crates/flume-core/src/command@1.toml` is the command
template: region `run`, initial `working`, `start_sessions` until
`stage.end` reads `passed` or `failed`, and both are final.

| requirement | scenario | held by | holds |
|---|---|---|---|
| flume binds the command template | The command template's ends | `the_command_templates_ends` (175, 176, 223, 224) | yes |
| A command stage declares its command | A program beside the repository's declaration | `a_program_beside_the_repositorys_declaration` (223) | yes |
| A command stage flume cannot run is refused | A program outside the declaration's folder | `a_program_outside_the_declarations_folder` (4, 223) | yes |
| | A part or a parameter a command does not take | `a_part_or_a_parameter_a_command_does_not_take` (4, 27, 223) | yes |
| | No command | `no_command` (4, 223) | yes |
| A command is filled from the launch's parameters alone | The run's words | `the_runs_words` (223, 27) | yes |
| A command's run takes no room, no account and no prompt | A host whose bound is spent | `a_host_whose_bound_is_spent` (70, 223) | yes |
| A command's run is a start of its own | The run's start | `the_runs_start` (30, 33, 102, 223) | yes |
| The stream's terminal runs a command as a program | One run, no agent | `one_run_no_agent` (94, 196, 223); `run_script` quotes each word (`command::tests::the_run_script_quotes_each_word`) | yes |
| A run delivers on its exit and its commit | A move that commits | `a_move_that_commits` (25, 223) | yes |
| A run fails on its exit, an empty run, a start that differs or a stop | A move that commits nothing | `a_move_that_commits_nothing` (25, 224) | yes |
| | A run that began otherwise, and one that stopped with no exit | `began_otherwise_and_stopped_with_no_exit` (35, 96, 224) | yes |
| | A terminal that reads nothing | `a_terminal_that_reads_nothing` (96, 224) | yes |
| A failed run is an end that status gives | A move that exits 2 | `a_move_that_exits_two` (43, 56, 224) | yes |
| The kind takes a failure on within its bound | The fix starts with the failure | `the_fix_starts_with_the_failure` (224, S130) | yes |
| A failure no stage takes waits on its caller | Past its bound | `past_its_bound` (130, 224) | yes |
| | A kind that takes no failure | `a_kind_that_takes_no_failure` (130, 224) | yes |
| A retry runs a command again | A retry with words, then without | `a_retry_with_words_then_without` (49, 224) | yes |
| A caller's stop ends a command's run | A stop and a retry | `a_stop_and_a_retry` (49, 51, 224) | yes |

### statechart-kinds (MODIFIED)

| scenario | held by | holds |
|---|---|---|
| A statechart kind launched | `engine/statecharts.rs`: "a statechart kind launched makes its place, holding its statechart, the text of both templates…" | yes |
| A place held with the stage template alone | `engine/statecharts.rs`: "a place held before flume bound `command`…" | yes |
| A template flume does not bind | `engine/statecharts.rs` (unchanged scenario) | yes |
| An atom flume does not bind | `engine/statecharts.rs` (unchanged scenario) | yes |
| A rule flume does not bind | `engine/statecharts.rs` (unchanged scenario) | yes |
| Both templates taken | `engine/statecharts.rs`: "a kind running one state by the stage template and another by the command template refuses neither template" | yes |

The fake kinds' own test of a held statechart,
`the_fake_kinds_reads_a_held_statechart`, fails: its refusal words no
longer match (failure 1 above). The fake reads both templates as the
spec says. The test was not changed to match.

### launching (ADDED)

| scenario | held by | holds |
|---|---|---|
| Parameters kept whole | `parameters_kept_whole` (2, 62, 223) | yes |
| A kind with no command stage | `a_kind_with_no_command_stage` (2, 223) | yes |
| A launch refused after its parameters were read | `a_launch_refused_after_its_parameters_were_read` (2, 62, 223) | yes |
| No parameters for a command that asks for them | `no_parameters_for_a_command_that_asks_for_them` (4, 27, 223) | yes |

### command-line (ADDED, MODIFIED)

| scenario | held by | holds |
|---|---|---|
| A parameters file kept whole | `a_launch_keeps_its_params_file_whole` | yes |
| The launcher becomes the command | `the_launcher_becomes_the_command_once_its_start_matches` | **not shown under sluice**: fails at its `ps` step (failure 2 above). Passes run directly |
| A start that differs | the same test, second half | **not shown under sluice**: never reached. Passes run directly |
| An exit recorded | `an_exit_is_recorded_and_the_place_settled` | yes |
| A commit | `a_commit_ask_commits_through_the_open_store` | yes |
| A commit the store refuses | `a_refused_commit_ask_commits_nothing` | yes |
| A failed run's end of version 2 | `served::tests::a_commit_ask_takes_a_failed_end_of_version_two` | yes |

### seam-contracts (ADDED)

| scenario | held by | holds |
|---|---|---|
| A terminal that keeps the seam's default | `a_terminal_that_keeps_the_seams_default_runs_no_command` | yes |
| A run read and closed | `seams/terminal.rs`: "a run is read and closed as an agent is", over the fake and the printed command | yes |
| A file of the folder read back | `seams/store.rs`: "a file of a place's folder is read back as written", over the fake and the state directory | yes |
| The launcher by its path | `the_real_host_names_its_own_executable` | yes |
| Round trips | `round_trip::a_held_state_with_a_command_stage` | yes |

### seam-fakes (ADDED)

| scenario | held by | holds |
|---|---|---|
| A run kept and scripted | `the_fake_terminal_keeps_a_run_and_scripts_its_state` | yes |
| A file put by a scenario | `the_fake_store_reads_back_a_file_put_under_a_folder` | yes |

### kinds-profile (ADDED, MODIFIED)

| scenario | held by | holds |
|---|---|---|
| A program in the repository | `a_command_stages_program_is_read_beside_its_declaration` | yes |
| A program in a package, and one the revision lacks | the same test | yes |
| A command that is no list of words | the same test | yes |
| A prompt the revision lacks | `kinds_weir.rs` (unchanged scenario) | yes |
| Read back twice | `a_held_statechart_reads_back_the_same` | yes |
| The stage template's text alone | `a_held_statechart_reads_back_the_same` | yes |

### terminal-profiles (ADDED)

| scenario | held by | holds |
|---|---|---|
| A line the shell reads none of | `a_runs_line_quotes_each_word` | yes |
| A command in a pane | `a_command_runs_in_a_herdr_pane` (tools layer) | not run here: needs the pinned herdr |
| A command in a block | `a_command_runs_in_a_rex_block` (tools layer) | not run here: needs the pinned Rex |
| A run printed | `the_printed_command_prints_a_run` | yes |

### drive-store-schema (ADDED, MODIFIED)

| scenario | held by | holds |
|---|---|---|
| A failed run's end | `version_two_holds_a_failed_runs_end` | yes |
| weir reads the schema | `the_generated_rust_is_what_weir_writes` | yes |
| An event round trips by its name | `each_event_reads_back_from_its_name_and_its_json` | yes |

### drive-stores (MODIFIED)

| scenario | held by | holds |
|---|---|---|
| An end | the drive store's engine scenarios (unchanged) | yes |
| A run that stops short twice | the drive store's engine scenarios (unchanged) | yes |
| An end the store refuses | the drive store's engine scenarios (unchanged) | yes |
| A failed run | `a_failed_run_in_the_store` (102, 224); `drive::tests::a_failed_end_is_committed_as_version_two`; `joined::tests::a_failed_end_joins_as_failed`; `a_failed_runs_end_of_version_two_is_kept`; `the_drive_store_agrees_with_status` | yes |

### clause-coverage (MODIFIED)

| scenario | held by | holds |
|---|---|---|
| The clauses listed | `clauses::tests::the_clauses_listed` | yes |
| A clause left out | the coverage check's own test (unchanged) | yes |
| The suite as this change leaves it | `moon run conformance:coverage`: 223 and 224 cited by the command stages' scenarios, and S130 by `the_fix_starts_with_the_failure` | yes |
