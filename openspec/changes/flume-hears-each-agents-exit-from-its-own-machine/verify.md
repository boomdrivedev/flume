# Verify

This is the verify stage of `flume-hears-each-agents-exit-from-its-own-machine`. It ran on `change/flume-hears-each-agents-exit-from-its-own-machine` at `3f70454`. The branch was cut from `bolt/flume-follows-each-agent-by-one-observation`, which stood at `3792214` when the checks ran.

**Verdict: not archived.** Four tests of the gate fail, all in `flume:test`'s `profiles` binary, and all for one cause that this change made. Every other check passes, OpenSpec validates the change, and a read of the code meets the eleven deltas. The change goes back to its apply stage.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation` ran once with no command. It ran the checks that the branch's changes affect since `ed71932`, and it exited 1 with `failed: flume:test`. moon ran 29 tasks: 28 completed (17 from its cache) and 1 failed. sluice recorded 11 results for `3f70454`. Its sandbox refused moon's outbound network use and a name lookup by git. Neither caused a failure.

| Task | Outcome |
|---|---|
| `seams:format`, `seams:lint`, `seams:test` (182 unit tests) | pass |
| `fakes:format`, `fakes:lint`, `fakes:test` | pass |
| `core:format`, `core:lint`, `core:test` (159 unit tests) | pass |
| `conformance:format`, `conformance:lint`, `conformance:coverage`, `conformance:calls` | pass |
| `conformance:test`: `engine.rs` (12, the engine's scenarios among them), `seams.rs` (20), `no_tool.rs`, `suite.rs`, `calls.rs` | pass |
| `flume:format`, `flume:lint`, `flume:calls` | pass |
| `flume:test` | **fail**: 4 of 325 tests in `tests/profiles/main.rs` fail. The library's 713 unit tests pass, as do the binaries before `profiles`: `main`, `calls`, `cloud`, `code_workspaces`, `command_line`, `commands` (42, `a_watch_over_a_scratch_repository` among them), `drive_workspaces`, `dropped` and `host`. The binaries after `profiles` did not run: `reads`, `scratch`, `socket`, `telemetry` and `views`. |
| `plugin-claude:format`, `plugin-claude:typecheck`, `plugin-claude:test` | pass |
| `nix:typecheck`, `nix:test` | pass |
| `root:format`, `root:fence`, `root:targets`, `root:changes` | pass |
| `site:install`, `site:build` | pass |

The change's own profile tests pass in the `profiles` binary: `terminal_printed::the_printed_command_prints_the_launchers_line`, `terminal_printed::the_printed_commands_watch_reads_its_lease`, `agent_claude::claude_code_builds_every_part` and `agent_common::the_common_profile_builds_no_part`.

### `flume:test`: the hook tests end a printed start with no lease

These four tests fail:

| Test | Where it fails | What it says |
|---|---|---|
| `hooks::a_carried_start_in_another_session` | `crates/flume/tests/profiles/hooks.rs:1495` | `status["conversation"]` is `Null`, not `{"from": 1, "carried": true}` |
| `hooks::a_carried_starts_length_kept_at_a_compaction` | `crates/flume/tests/profiles/hooks.rs:1495` | the same |
| `hooks::the_stop_check_sends_back_then_lets_the_stop_through` | `crates/flume/tests/profiles/hooks.rs:1569` | `current` is `"code"`, not `"review"` |
| `hooks_claude::the_stop_asks_flume_host_and_leaves_no_process` | `crates/flume/tests/profiles/hooks_claude.rs:302` | `status` is refused, since flume host answers on no socket |

Each test launches a start on the printed terminal (`Printed::default()`, `hooks.rs:84`). It then runs Claude Code's hooks against the start directly, up to `session-end`, and settles. No test holds the start's lease the way `flume ack leased` holds it, and none writes the lease ended at `session-end`. Under this change, the printed profile's watch hears a printed start's exit only by its lease (`crates/flume/src/profiles/terminal/printed/mod.rs`). Without a lease, the start's observation stays `{"is": "coming_up"}`, as every failure's status shows, with `"cannot_read": ["the agent's state"]`. A settle reads the observation, and the observation overrides flume's record (`agent-observation`, "flume's record of an agent is a cache that the observation overrides"). So the settle neither ends the delivered code stage nor carries the spent start under carry-1.

1. `a_carried_start_in_another_session` and `a_carried_starts_length_kept_at_a_compaction` fail in the helper that both of them call. It runs `stop-failure` with a rate limit, then `session-end`, then a settle. It then expects the start carried (`hooks.rs:1495`).
2. `the_stop_check_sends_back_then_lets_the_stop_through` commits the deliverable, ends the session and settles. It then expects the place at `review` (`hooks.rs:1569`).
3. `the_stop_asks_flume_host_and_leaves_no_process` waits in `until_it_holds` (`hooks_claude.rs:482`), which has no bound, for flume host to settle the place on to `review`. That never happens, so the test ran until the test kit's limit of 600 s ended its flume host (`the test was still running at its limit of 600s`). Its next `status` was then refused at `hooks_claude.rs:302`. This test alone held the `profiles` binary for most of its 612 s.

`plugins/claude/tests/hooks.sh` was carried into the lease by task 7.4, and `crates/flume/tests/commands.rs` by its `end_agent`, which writes the printed lease ended. The Rust hook tests under `crates/flume/tests/profiles/` were not. The behaviour matches the deltas, so the tests fall short: they must hold each printed start's lease while its session runs and write it ended where the session ends, as the printed line and `end_agent` do. Then `session-end` and the stop settle the place on to `review`, and the spent start is read spent and carried. `until_it_holds` should also have a bound, so that a test that never holds fails in seconds and does not run out the kit's limit.

No scenario of the deltas names these four tests, and no task names them. Task 7.4 carries the shell checks of the same hooks into the lease. No task does the same for the Rust hook tests.

## OpenSpec

- `openspec instructions apply --change flume-hears-each-agents-exit-from-its-own-machine --json`: `state` `all_done`, with 29 of 29 tasks ticked.
- `openspec validate flume-hears-each-agents-exit-from-its-own-machine --strict`: `Change 'flume-hears-each-agents-exit-from-its-own-machine' is valid`.
- `openspec archive`: not run, since a check fails.

## The work against the specs

Each requirement and scenario of the eleven deltas was read against the code:

- `agent-observation`
- `seam-contracts`
- `terminal-profiles`
- `terminal-readings`
- `settling`
- `held-state`
- `command-line`
- `seam-fakes`
- `place-status`
- `agent-profile`
- `agent-programs`

Each of the 46 tests and engine scenarios that a scenario names by its name exists:

- 12 engine scenarios are in `crates/flume-conformance/src/engine/observations.rs`.
- The 3 watch scenarios of the terminal seam are in `crates/flume-conformance/src/seams/terminal.rs`.
- The rest are unit, end-to-end, profile and tools tests at the paths their tasks give.

The tools tests run only behind the `tools` feature, as their layer needs. No suite ran beyond the gate.

Each delta is met. In particular:

- **`settling`, "An exit heard wakes a settle".** `run()` in `crates/flume/src/resident.rs` settles at once at `exits`. An exit heard while a merge-queue change gathers ends the gather. `an_exit_heard_while_a_change_gathers_settles_within_a_second` holds the scenario "An exit heard while a change gathers". The stop calls `end_watches` before it stops the subscription. `a_watch_over_a_scratch_repository` now waits until its flume host says it settled the place at the exit that it heard (`until_flume_host_settled`, task 8.3), and it passes in the gate.
- **`agent-observation`, "A start's watch is armed once its agent is named and dropped at its exit".** `wait_on_round` (`crates/flume-core/src/hibernate.rs`) drops the start's watch where it writes the exit with the round, as every other write of an exit does. `a_rounds_wait_that_writes_an_exit_drops_its_watch` holds the scenario "A round's wait on an agent that exited".
- **`every-process-of-a-stages-agent-ends-with-the-agent`.** A settle asks each hold's end once. `settle_place` keeps the identities that it has asked in a set, and `end_holds_of` (`crates/flume-core/src/holds.rs`) skips them for the rest of that settle. The engine scenario `a_process_left_then_ended` passes in the gate.
- **`command-line`, "ack leased ends its lease only at its command's exit".** `hold_lease` catches SIGINT and SIGQUIT and drops each while its child runs. It gives the actions back after the child ends. A command that cannot be spawned ends the lease with 127. `a_leased_command_holds_its_lease_through_an_interrupt` and `a_lease_whose_command_cannot_run_ends_at_once` hold the two scenarios.
- **`terminal-profiles`, "Rex's watch ends its wait only while the wait runs".** `WaitWatch` reaps its `rex wait` under the lock that its drop takes. The drop sends `kill(-group, SIGKILL)` only while `reaped` is false (`crates/flume/src/profiles/terminal/rex/watch.rs`). `a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped` holds the scenario.
- **`terminal-profiles`, "The printed command runs its agent under flume's lease".** `the_printed_command_prints_the_launchers_line` and `the_printed_commands_watch_reads_its_lease` pass in the gate.
- **`place-status`.** `agent_lines` gives `observation_line` second. The person's form's tests read an agent's settings from its fourth line, and the 713 unit tests of the library pass.
- **The Claude Code plugin.** `plugins/claude/tests/hooks.sh` runs each printed start whose exit it checks under `flume ack leased`. It ends the lease's command where the agent's session ends. `plugin-claude:test` passes in the gate.

### Gaps that break no requirement

The apply stage may take these or leave them:

- **The printed watch reads its lease every 250 ms.** The thread polls (`printed/mod.rs`) instead of sleeping until the lease's `until`, as design 6 and task 7.2 give. It still hears an end and a lapse.
- **The printed profile's module doc.** It says how the profile hears an exit, but not that it keeps no watch over the host, as the docs of herdr and Rex say.
- **Some assertions are looser than their THEN:**
  - `a watch armed on an agent already gone` also accepts `Exit::Ended` (`crates/flume-conformance/src/seams/terminal.rs`).
  - `a watch out of reach holds room and is said once` accepts any `since` up to a minute past the first settle.
  - `status gives an exit before a settle writes it` never checks that the record beside the exit was living.
  - `a delivered start holds room` reads the record, not the observation.
  - The resident's `A stop` never asserts that every watch ended.
- **"Five" where four is now true.** Some wording still says five parts are read from the terminal where four now are: `terminal_readings.rs:90` and `:702`, and `place_status.rs:1336`.
- **`ended` in a Purpose.** The Purpose of `openspec/specs/agent-profile/spec.md` still lists `ended` among the profile's readings, and no delta changes it.

## What goes back to apply

1. Carry the Claude Code hook tests under `crates/flume/tests/profiles/` into the printed lease. Each printed start that `hooks.rs` and `hooks_claude.rs` run must hold its lease while its session runs, and its lease must be written ended where its session ends, as `end_agent` in `crates/flume/tests/commands.rs` and `plugins/claude/tests/hooks.sh` do. This fixes these four tests:
   - `hooks::a_carried_start_in_another_session`
   - `hooks::a_carried_starts_length_kept_at_a_compaction`
   - `hooks::the_stop_check_sends_back_then_lets_the_stop_through`
   - `hooks_claude::the_stop_asks_flume_host_and_leaves_no_process`
2. Give `until_it_holds` (`hooks_claude.rs:482`) a bound, so that a status that never holds fails the test in seconds.
3. Run the gate again. `flume:test` stopped at `profiles`, so the crate's integration binaries after it have not run in the gate: `reads`, `scratch`, `socket`, `telemetry` and `views`.
