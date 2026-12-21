# Verify

This is the verify stage of `flume-hears-each-agents-exit-from-its-own-machine`. It ran on `change/flume-hears-each-agents-exit-from-its-own-machine` at `29fca7934`. The branch was cut from `bolt/flume-follows-each-agent-by-one-observation`, which stood at `3792214` when the checks ran.

**Verdict: not archived.** One test of the gate fails. It is a test that this change carried. Every other check passes, OpenSpec validates the change, and a read of the code meets the eleven deltas. The change goes back to its apply stage.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation` ran once with no command. It ran the checks that the branch's changes affect since `ed71932`, and it exited 1 with `failed: flume:test`. sluice recorded 25 results for `29fca79`. Its sandbox refused moon's outbound network use and a name lookup by git. Neither caused a failure. sluice replayed `plugin-claude:test` because no result for it was recorded, and the replay passed.

| Task | Outcome |
|---|---|
| `seams:format`, `seams:lint`, `seams:test` (182 unit tests) | pass |
| `fakes:format`, `fakes:lint`, `fakes:test` | pass |
| `core:format`, `core:lint`, `core:test` (159 unit tests) | pass |
| `conformance:format`, `conformance:lint`, `conformance:coverage`, `conformance:calls` | pass |
| `conformance:test`: `engine.rs` (12, the engine's scenarios among them), `seams.rs` (20, `the_fake_terminal_passes_the_terminal_scenarios` among them), `no_tool.rs`, `suite.rs`, `calls.rs` | pass |
| `flume:format`, `flume:lint`, `flume:calls` | pass |
| `flume:test` | **fail**: 1 of 42 tests in `tests/commands.rs` fails. The library's 713 unit tests and the binaries before `commands` pass. The binaries after `commands` did not run: `drive_workspaces`, `dropped`, `host`, `profiles`, `reads`, `scratch`, `socket`, `telemetry` and `views`. |
| `plugin-claude:format`, `plugin-claude:typecheck`, `plugin-claude:test` (its hook checks and 22 tests) | pass |
| `nix:typecheck`, `nix:test` | pass |
| `root:format`, `root:fence`, `root:targets`, `root:changes` | pass |
| `site:install`, `site:build` | pass |

### `flume:test`: flume host's own settle at an exit steps the base again

`a_watch_over_a_scratch_repository` (`crates/flume/tests/commands.rs:861`) fails:

```
assertion `left == right` failed: the watch's steps: submit fix/one
step main
step main
step main

  left: 3
 right: 2
```

The test does these steps in order:

1. It launches a fix on a host whose flume host runs (`Host::new` serves `host --every 1h`).
2. It ends the code agent with `end_agent`. This change makes `end_agent` write the printed start's lease ended (`crates/flume/tests/commands.rs:683-698`).
3. It settles the place, which submits it.
4. It counts the merge queue's steps.
5. It runs `settle --every 2m`. It asserts that this added exactly one step.

Under this change, the test's own flume host also hears that exit. The printed lease's watch thread reads the lease every 250 ms and wakes flume host once the lease ends (`crates/flume/src/profiles/terminal/printed/mod.rs:212-231`). flume host then settles the submitted place by itself, as the `settling` delta requires, and that settle steps `main`. Before this change, the test's flume host settled only at once, at a merge-queue change and once an hour. Now its settle at the exit heard can land between the count and the watch's settle, so the count gains one step that the test does not expect. The test must allow for flume host's settle at the exit it hears. One way is to let that settle finish before it counts, or to count only the steps of the watch's own settle. The behaviour of flume host matches the deltas, so the test is what falls short.

## OpenSpec

- `openspec instructions apply --change flume-hears-each-agents-exit-from-its-own-machine --json`: `state` `all_done`, with 28 of 28 tasks ticked.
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

- **`settling`, "An exit heard wakes a settle".** `run()` in `crates/flume/src/resident.rs` settles at once at `exits`. An exit heard while a merge-queue change gathers ends the gather (`resident.rs:254-262`). `an_exit_heard_while_a_change_gathers_settles_within_a_second` holds the scenario "An exit heard while a change gathers". The stop calls `end_watches` before it stops the subscription.
- **`agent-observation`, "A start's watch is armed once its agent is named and dropped at its exit".** `wait_on_round` (`crates/flume-core/src/hibernate.rs:510-518`) drops the start's watch where it writes the exit with the round, as every other write of an exit does. `a_rounds_wait_that_writes_an_exit_drops_its_watch` holds the scenario "A round's wait on an agent that exited".
- **`every-process-of-a-stages-agent-ends-with-the-agent`.** A settle asks each hold's end once. `settle_place` keeps the identities that it has asked in a set, and `end_holds_of` (`crates/flume-core/src/holds.rs`) skips them for the rest of that settle. The engine scenario `a_process_left_then_ended` passes in the gate.
- **`command-line`, "ack leased ends its lease only at its command's exit".** `hold_lease` catches SIGINT and SIGQUIT and drops each while its child runs. It gives the actions back after the child ends. The handlers are caught, not ignored, so the child's exec resets each one to its default. A command that cannot be spawned ends the lease with 127. `a_leased_command_holds_its_lease_through_an_interrupt` and `a_lease_whose_command_cannot_run_ends_at_once` hold the two scenarios.
- **`terminal-profiles`, "Rex's watch ends its wait only while the wait runs".** `WaitWatch` reaps its `rex wait` under the lock that its drop takes. The drop sends `kill(-group, SIGKILL)` only while `reaped` is false (`crates/flume/src/profiles/terminal/rex/watch.rs`). `a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped` holds the scenario.
- **`place-status`.** `agent_lines` gives `observation_line` second. The person's form's tests read an agent's settings from its fourth line, and the 713 unit tests of the library pass.
- **The Claude Code plugin.** `plugins/claude/tests/hooks.sh` runs each printed start whose exit it checks under `flume ack leased`. It ends the lease's command where the agent's session ends. The stop settles the place on to review, and the spent start under carry-1 is read spent and carried.

### Gaps that break no requirement

The apply stage may take these or leave them:

- **The printed watch reads its lease every 250 ms.** The thread polls (`printed/mod.rs:212-231`) instead of sleeping until the lease's `until`, as design 6 and task 7.2 give. It still hears an end and a lapse. This polling is also what wakes the test's flume host in the failure above.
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

1. Carry `a_watch_over_a_scratch_repository` (`crates/flume/tests/commands.rs`) through flume host's settle at the exit that it hears. The test's flume host now settles the submitted place by itself once `end_agent` writes the printed lease ended, and that settle steps `main`. The test then counts 3 steps where it expects 2.
2. Run the gate again. `flume:test` stopped at `commands`, so the crate's integration binaries after it have not run in the gate: `drive_workspaces`, `dropped`, `host`, `profiles`, `reads`, `scratch`, `socket`, `telemetry` and `views`. This change's own profile tests are among them, `the_printed_command_prints_the_launchers_line` and `the_printed_commands_watch_reads_its_lease`.
