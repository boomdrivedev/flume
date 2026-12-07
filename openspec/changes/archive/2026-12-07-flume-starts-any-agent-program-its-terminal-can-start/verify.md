# Verify: flume-starts-any-agent-program-its-terminal-can-start

Verified on `change/flume-starts-any-agent-program-its-terminal-can-start`
at `ee1bedc`, cut from `bolt/flume-runs-any-agent-program`, on
2026-12-07.

**Outcome: archived.** The whole checks pass, OpenSpec's checks pass,
and every requirement and scenario of the change's specs is met by the
work. The fast layer's one failure, in `crates/flume/tests/telemetry.rs`,
fails the same way on the base at `9450be8`, so it does not count
against the change (see "The tests beside the checks").

## The whole checks

`devenv shell -- sluice exec bolt/flume-runs-any-agent-program` ran the
gate's checks, `#check-static`, for the projects the branch's changes
since `9450be8` affect. Its outcome: **passed: 12 tasks**, exit 0, and
sluice recorded the 12 results under their keys for `ee1bedc`.

| task | outcome |
|---|---|
| `conformance:format`, `conformance:lint` | passed |
| `core:format`, `core:lint` | passed |
| `fakes:format`, `fakes:lint` | passed |
| `flume:format`, `flume:lint` | passed |
| `seams:format`, `seams:lint` | passed |
| `root:format` | passed |
| `nix:typecheck` | passed |

## OpenSpec

- `openspec instructions apply --change flume-starts-any-agent-program-its-terminal-can-start --json`:
  `state` is `all_done`. All 66 tasks of `tasks.md` are `done: true`.
- `openspec validate flume-starts-any-agent-program-its-terminal-can-start --strict`:
  `Change 'flume-starts-any-agent-program-its-terminal-can-start' is valid`.

## The tests beside the checks

The fast layer ran beside the whole checks, through sluice, to show that
each scenario holds.

`devenv shell -- sluice exec bolt/flume-runs-any-agent-program -- moon run :#check-fast`:
exit 1. **`flume:test` failed** in `tests/telemetry.rs`, and sluice
stopped the run at its 25-minute limit while that file's
`a_collector_that_never_answers_holds_no_answer` was still running.
Every other task of the layer passed, run or replayed from its cache:
`seams:test` (161 passed), `core:test` (131), `fakes:test` (83),
`events:test`, `host-socket:test`, `conformance:test`,
`conformance:coverage`, `nix:test`, `plugin-claude:test`,
`plugin-herdr:test`, `site:build` and each root task (`root:specs`: 63
passed). Before `tests/telemetry.rs`, `flume:test`'s other test binaries
passed 864 tests, with 2 ignored.

In `tests/telemetry.rs`, `nothing_is_sent_without_a_table` passed. Four
tests failed because no signal reached the table's collector:

- `a_callers_collector_is_never_flumes`, at `telemetry.rs:482`: `left: []`, `right: ["/v1/logs", "/v1/metrics", "/v1/traces"]`
- `otels_variables_turn_signals_off_and_never_on`, at `telemetry.rs:528`: `left: []`, `right: ["/v1/logs", "/v1/metrics"]`
- `status_and_the_list_send_nothing`, at `telemetry.rs:638`
- `a_refusing_collector_changes_nothing`, at `telemetry.rs:608`

Its sixth test, `a_collector_that_never_answers_holds_no_answer`, waited
for a connection that did not come and never ended.

This failure does not count against the change:

- `cargo test -p flume --test telemetry -- --skip a_collector_that_never_answers_holds_no_answer`,
  run on the base's tree at `9450be8` (from `git archive`, in a scratch
  folder with its own target), gives the same result: 1 passed and 4
  failed, with the same assertions at the same lines.
- With the shell's sandbox off, `sluice exec bolt/flume-runs-any-agent-program -- moon run flume:test-files -- --test telemetry`
  at `ee1bedc` fails the same four tests. The never-answering test again
  ran until sluice's limit.
- The branch's only change to telemetry is in a test fixture in
  `crates/flume-core/src/telemetry.rs`, which adds `waiting_read: None`.
  The branch does not touch `crates/flume/src/telemetry.rs` or the
  telemetry tests.

The tools layer was not run again. Since `61d523d`, where it last ran,
the branch has changed only tests, one doc comment
(`PerProgram::written`), the change's design and its `terminal-readings`
delta, and the state reference. The tools tests that the tasks name
passed at `61d523d`:

- `herdr_starts_omp_once_its_integration_is_installed`
- `herdr_runs_the_launcher_in_the_programs_place`
- `herdr_reads_the_process_its_program_runs_in`
- `herdrs_watched_send_sees_the_turn`
- `herdrs_watched_send_reads_no_turn`
- the walkthrough `a_fix_runs_through_on_amp`

That run's one failure,
`merge_queue_sluice::a_base_taken_into_a_base_places_branch_over_a_scratch_repository`,
is in a test and a profile that this branch does not touch.

`conformance:coverage`: every clause of Parts A and B, I1 to I8 and S1
to S131 at `3a3b287` is cited by the suite's 1404 scenarios. 170 to
174, S71 and S73 to S75 are cited. S72 is left to the plan stage's
change, beside 163, 164 and S68.

## The tasks of section 13

| task | held by |
|---|---|
| 13.1 no source outside a profile names a tool | `no_tool_is_named_outside_a_profile` passed. `agent_settings_build_a_models_table_and_an_efforts`, `an_effort_for_a_kind_and_one_for_a_repositorys_stage` and `the_hosts_tables_give_a_model_or_a_table_of_programs` passed, with their tables of programs for `agent` and `other` |
| 13.2 the resolver binds every entry | `agent_claude::the_resolver_binds_the_program_by_name_or_path` passed: it binds Claude Code by its name and by a path, building every part; `codex` to the common profile of its own kind; and `nonesuch`, by its name or a path, to nothing |
| 13.3 a pool's program across a spent agent and a lost conversation | `the_engine_passes_its_scenarios` passed, with `a_spent_agents_stage_moves_to_another_program` and `a_lost_conversations_retry` in `engine/account_pools.rs`, which hold `account-pools`' two scenarios word for word |
| 13.4 the fake's default harness builds every part | `the_fake_agent_passes_the_agent_scenarios` passed. It holds each of the 11 harnesses to the parts it degrades, none under the default, and runs the agent seam's scenarios under each |
| 13.5 a wait records only by its settles | `the_engine_passes_its_scenarios` passed, with `a_wait_records_only_by_its_settles` in `engine/terminal_readings.rs`. `Engine::wait` (`crates/flume-core/src/wait.rs`) runs `settle_pending` between its readings only while no caller keeps watch, as the requirement's words say. `site:build` passed |

## The specs against the work

Each delta was read against the code and against the test that holds
each scenario. Every requirement holds.

| spec | outcome |
|---|---|
| `agent-programs` | holds: `programs.rs`' `every_kind_herdr_starts_has_its_entry`, `built_in.rs`' `the_built_in_resolver_binds_every_entry`, `agent_claude.rs`' `the_resolver_binds_the_program_by_name_or_path`, the `agent_common` tests, `engine/agent_programs.rs`, and the launches in `tests/commands.rs` |
| `agent-profile` | holds: `claude_code_builds_every_part`, `the_profile_passes_the_agent_scenarios`, `the_command_passes_a_models_entry` |
| `agent-model` | holds: the six scenarios of `engine/agent_model.rs`, citing 172 |
| `agent-effort` | holds: the four scenarios of `engine/agent_effort.rs` |
| `launching` | holds: "flume's default and a pool" in `engine/account_pools.rs` |
| `command-line` | holds: `agent_settings_build_a_models_table_and_an_efforts`, and the launcher's end-to-end tests |
| `kinds-profile` | holds: `a_declaration_gives_a_model_or_a_table_of_programs` and the weir profile's effort tests |
| `store-profile` | holds: `host::config`'s model and effort tests |
| `agent-launcher` | holds: `engine/agent_launcher.rs`, `the_launcher_finds_the_program_past_itself`, `a_launchers_word_is_written_once`, `the_launcher_becomes_the_command_once_its_start_matches`, `a_launcher_that_finds_its_start_otherwise_runs_nothing` and `amp_runs_in_the_launchers_process` |
| `terminal-profiles` | holds: herdr's integration, launcher, process and watched-send tests under the pinned herdr, `the_printed_command_prints_the_launchers_line`, and the walkthrough's "Blocked for a profile that does not build asking" |
| `terminal-readings` | holds: `engine/terminal_readings.rs` with "A wait records only by its settles", S73 over the fakes, and `a_fix_runs_through_on_amp` |
| `place-line` | holds: "An agent whose terminal reads it asking" in `engine/place_line.rs` |
| `place-status` | holds: the model, effort, degraded and account's-program scenarios of `engine/place_status.rs`, and `a_degraded_part_is_printed_on_its_own_line` |
| `account-pools` | holds: its fourteen scenarios in `engine/account_pools.rs` |
| `seam-contracts` | holds: the unit tests of `round_trip.rs` and `terminal.rs`, and the agent and store scenarios |
| `seam-fakes` | holds: `the_fake_agent_passes_the_agent_scenarios`, `crates/flume-fakes/tests/fakes.rs` and `engine/agent_model.rs` |
| `clause-coverage` | holds: `the_clauses_listed` and `conformance:coverage` |
