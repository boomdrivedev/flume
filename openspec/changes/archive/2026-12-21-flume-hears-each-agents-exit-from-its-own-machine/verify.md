# Verify

This is the verify stage of `flume-hears-each-agents-exit-from-its-own-machine`. It ran on `change/flume-hears-each-agents-exit-from-its-own-machine` at `3185ebc`. That head holds task 8.6 (`3185ebc`), task 8.5 (`0e3d934`) and the merge of `bolt/flume-follows-each-agent-by-one-observation` at `ae8c3dc`. The bolt stood at `ae8c3dc` when the checks ran.

**Verdict: archived.** The gate's checks pass, OpenSpec reads every task done and validates the change, and the work meets each requirement and scenario of the eleven deltas.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation` ran once with no command, and it passed (exit 0). It ran the checks that the worktree's own changes affect since `ae8c3dc`. moon ran 29 tasks, and all of them completed, 17 from the cache. sluice reported `passed: 28 tasks (17 replayed)` and recorded 11 results for `3185ebc`. It left out `site:release`, which runs only in `forge`. moon skipped the install of the dependencies because it had no network ("No internet connection"). That caused no failure.

| Task | Outcome |
|---|---|
| `seams:lint`, `seams:test` (185 unit tests) | pass |
| `fakes:format`, `fakes:lint`, `fakes:test` (101 and 5 tests) | pass |
| `core:lint`, `core:test` (161 unit tests) | pass |
| `conformance:lint`, `conformance:coverage`, `conformance:calls`, `conformance:test` | pass |
| `flume:lint`, `flume:calls` | pass |
| `flume:test`: all 17 binaries, the library's 732 unit tests, `commands` 42, `profiles` 325 | pass |
| `plugin-claude:format`, `plugin-claude:typecheck`, `plugin-claude:test` | pass |
| `nix:typecheck`, `nix:test` | pass |
| `root:format`, `root:fence`, `root:targets`, `root:changes` | pass |
| `site:install`, `site:build` | pass |

The earlier verify at `971ce28` failed on `a_watch_over_a_scratch_repository`. Task 8.6 changed that test so that it runs no `flume settle` of the place of its own. It waits for flume host's own settle at the code agent's exit, and for the holding queue's `submit fix/one`. The test passes in this gate. So `cargo test` reached the binaries after `commands`, and `drive_workspaces`, `dropped`, `host`, `profiles`, `scratch`, `socket`, `telemetry` and `views` all pass.

The change's own tests pass in this gate:

- The seams: `an_observation_round_trips`, `a_start_written_with_a_live_flag_reads_its_observation`, `a_terminal_that_keeps_the_seams_default_keeps_no_watch` and `each_part_reads_back_from_its_word`.
- The fakes: `the_fake_terminal_sends_each_watched_exit` and `a_new_fake_agent_builds_its_default_parts`.
- The core: `a_rounds_wait_that_writes_an_exit_drops_its_watch`, and the `observe`, `settle` and `telemetry` unit tests.
- The conformance suites: `the_engine_passes_its_scenarios` (with `engine/observations.rs`) and `the_fake_terminal_passes_the_terminal_scenarios`.
- flume host: `flume_host_arms_each_live_start_before_its_first_settle`, `an_exit_heard_settles_within_a_second`, `an_exit_heard_while_a_change_gathers_settles_within_a_second`, `an_exit_heard_while_a_moved_follow_gathers_settles_within_a_second` and `a_watch_over_a_scratch_repository`.
- The exit notice: `an_exit_notice_hears_its_process_end`, `an_exit_notice_on_an_ended_process_is_gone` and `an_exit_notice_on_another_start_time_is_gone`.
- The terminal profiles: `no_herdr_call_names_another_machine`, `a_rex_watch_on_another_machines_server_is_out_of_reach`, `a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped`, `the_printed_command_prints_the_launchers_line` and `the_printed_commands_watch_reads_its_lease`.
- The lease: `a_lease_is_renewed_while_its_command_runs`, `a_lease_whose_command_cannot_run_ends_at_once`, `a_leased_command_holds_and_ends_its_lease`, `a_leased_command_holds_its_lease_through_an_interrupt` and `a_leased_command_with_another_secret_runs_nothing`.
- The agent profiles and status: `claude_code_builds_every_part`, `the_common_profile_builds_no_part`, `status_gives_an_agents_observation`, and the Claude Code hook tests under `profiles` (task 7.5) and `plugin-claude:test` (task 7.4).

The tools tests of tasks 5.3 and 6.2 run against the pinned herdr and Rex, in the `check-tools` layer. No gate runs that layer, so this stage did not run it.

## OpenSpec

- `openspec instructions apply --change flume-hears-each-agents-exit-from-its-own-machine --json`: `state` `all_done`, with 33 of 33 tasks ticked.
- `openspec validate flume-hears-each-agents-exit-from-its-own-machine --strict`: `Change 'flume-hears-each-agents-exit-from-its-own-machine' is valid`.
- `root:changes` in the gate: pass.

## The work against the specs

The eleven deltas hold 42 requirements and 85 scenarios: 23 requirements added and 19 modified.

- **Each test that a scenario names exists in the tree, and each one ran in the gate and passed.** The tools tests are the exception, as the checks above say. The other snake-case words of the deltas are names of fields, not tests: `child_exited`, `last_exit`, `own_settings` and `restore_error`. `last_words`, `on_quiet`, `own_work` and `send_back` name functions that the tree already holds.
- **The agent-observation scenarios each have their test.** Each engine scenario is in `crates/flume-conformance/src/engine/observations.rs`, and each test's doc comment names the scenario that it holds. "A round's wait on an agent that exited" is held by the unit test `a_rounds_wait_that_writes_an_exit_drops_its_watch`, and "Records written with the flag" by `a_start_written_with_a_live_flag_reads_its_observation`.
- **The archive keeps what the base's specs added.** Each requirement that a delta modifies is in the specs at `ae8c3dc`. "flume host settles each pending place in its own task", which the bolt added to `settling`, is a requirement of its own that no delta changes. The delta's "flume host keeps watch over the host" keeps the base's four scenarios. It changes only two things: a settle at each exit that a start's watch hears, and a stop that ends every watch with the subscription. The bolt's requirements in `place-status`, `seam-contracts` and `seam-fakes`, about a base place's wait on the entries its conflict names, are not among the ones that the deltas modify.
- **Task 8.6 meets settling's "flume host settles each pending place in its own task".** The test now leaves the place's settle to flume host alone, so flume host never passes the place over. `until_flume_host_settled` reads only what flume host says and what the queue records. flume host says nothing new.

## The archive

`openspec archive flume-hears-each-agents-exit-from-its-own-machine --yes` applied the eleven deltas to `openspec/specs/`: 23 requirements added and 19 modified, none removed and none renamed. It created `agent-observation` and updated the other ten specs. It archived the change as `openspec/changes/archive/2026-12-21-flume-hears-each-agents-exit-from-its-own-machine/`.
