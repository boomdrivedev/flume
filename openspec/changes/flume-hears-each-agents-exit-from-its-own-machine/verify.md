# Verify

The verify stage of `flume-hears-each-agents-exit-from-its-own-machine`, on `change/flume-hears-each-agents-exit-from-its-own-machine` at `d359cea4b`, cut from `bolt/flume-follows-each-agent-by-one-observation`.

**Verdict: not archived.** The gate's checks fail in three projects, and each failure comes from this change. The change goes back to its apply stage.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once with no command, exited 1: `failed: conformance:test, flume:test, plugin-claude:test`. sluice recorded 25 results for `d359cea`. Its sandbox refused moon's outbound network use and a name lookup by git. Neither one caused a failure below.

| Task | Outcome |
|---|---|
| `seams:format`, `seams:lint`, `seams:test` | pass |
| `fakes:format`, `fakes:lint`, `fakes:test` | pass |
| `core:format`, `core:lint`, `core:test` | pass |
| `conformance:format`, `conformance:lint`, `conformance:coverage`, `conformance:calls` | pass |
| `conformance:test` | **fail**: 1 of 12 tests in `tests/engine.rs`. The test binaries after `engine.rs` (`no_tool.rs`, `seams.rs`, `suite.rs`) did not run. |
| `flume:format`, `flume:lint`, `flume:calls` | pass |
| `flume:test` | **fail**: 6 of 710 unit tests. The integration test binaries after the library's tests (`commands`, `profiles`, `host` and the others) did not run. |
| `plugin-claude:test` | **fail**: 5 of the plugin's hook checks |
| `nix:typecheck`, `nix:test` | pass |
| `root:format`, `root:fence`, `root:changes` | pass |
| `site:install`, `site:build` | pass |

### `flume:test`: the person's form of an agent

Six unit tests of `crates/flume/src/commands/print.rs` fail: `a_long_own_setting_is_elided`, `an_agent_with_no_own_settings`, `an_agent_with_own_settings_from_a_file_and_inline`, `an_effort_from_the_launch`, `an_effort_the_accounts_variable_outranks` and `no_effort`. Each one asserts `agent_lines(..)[2..]`, the settings' lines after the agent's line and its terminal line. This change makes `agent_lines` give `observation_line` second (`print.rs:1479`), so `[2..]` now starts at `    its terminal the host's`. For example:

```
left:  ["    its terminal the host's", "    model = large (from launch)"]
right: ["    model = large (from launch)"]
```

The tests were not carried through the new line.

### `conformance:test`: a hold's end asked twice in one settle

The engine scenario `agent processes: where the host leaves 41 sleep at its next end and a fix's code agent stops by itself, three settles name 41 sleep once among the failures, ask the end at the first and the second alone, and record it ended at the second` (`crates/flume-conformance/src/engine/agent_processes.rs:432`, `a_process_left_then_ended`) fails:

```
the ends asked at the first settle: 2 where 1 was due
```

`settle` in `crates/flume-core/src/settle.rs` already called `end_live_holds` before the steps and after each step. This change adds `self.record(id); self.end_live_holds(id);` after the step loop (`settle.rs:313-314`). A start whose hold's end left a process keeps its hold unrecorded, so that extra pass asks the host to end it a second time in the same settle. The scenario's claim is `every-process-of-a-stages-agent-ends-with-the-agent`: each settle asks a hold's end once.

### `plugin-claude:test`: printed starts never leave coming up

Five checks of `plugins/claude/tests/hooks.sh` fail:

- `the stop did not settle the place` (line 259): the stage stays `begun`, with the agent's `observation` `{"is": "coming_up"}`.
- `the start after the spent one does not carry its conversation` (line 378): the agent's `observation` is `{"is": "coming_up"}`.
- `the carried start's command resumes no session`.
- `the ack was taken in another session` (line 391).
- `the record does not say another session`.

The checks run their places under the printed terminal (`"terminal": {"profile": "printed"}`), and the printed line now leads with `flume ack leased --`. The script runs the agent's hooks without running that line, so no lease is ever written. Each start's watch has no sender, and its start stays coming up until its stage's limit. Before this change, the same start was live by its flag. This branch changes nothing under `plugins/`, and no task carries the hook checks through the printed command's lease.

## OpenSpec

- `openspec instructions apply --change flume-hears-each-agents-exit-from-its-own-machine --json`: `state` `all_done`, with 21 of 21 tasks ticked.
- `openspec validate flume-hears-each-agents-exit-from-its-own-machine --strict`: `Change 'flume-hears-each-agents-exit-from-its-own-machine' is valid`.
- `openspec archive`: not run, since the checks fail.

## The work against the specs

Each requirement and scenario of the eleven deltas was read against the code. Every test a scenario names exists, is registered and is not ignored. The tools tests are behind the `tools` feature, as their layer needs. Code was read only: no suite ran beyond the gate.

The `seam-contracts`, `seam-fakes`, `terminal-readings`, `place-status`, `agent-profile`, `agent-programs`, `held-state` and `command-line` deltas are met. The `agent-observation` and `terminal-profiles` deltas are met apart from the defects below. The `settling` delta is not met.

### Defects that break a requirement

1. **An exit heard during a merge-queue gather waits for the gather.** `settling`, "An exit heard wakes a settle": flume host SHALL settle within a second of a watch's wake, *whatever it last heard of its merge queue*. In `run()` (`crates/flume/src/resident.rs:254-259`), the `heard.notified()` arm waits on `stop` and `sleep(GATHER)` alone, and `GATHER` is two seconds. An exit heard in that window settles only when the gather ends. `an_exit_heard_settles_within_a_second` does not cover an exit that comes after a merge-queue change.
2. **A round's wait keeps its start's watch after writing the exit.** `agent-observation`, "A start's watch is armed once its agent is named and dropped at its exit": the core SHALL drop the watch once the record holds the exit. `wait_on_round` (`crates/flume-core/src/hibernate.rs:484-511`) writes `observed` exited and returns without `forget_watch`. `record()` then skips the start, since its record holds the exit, so the watch and any thread or child it holds stay until the place is tidied, which can be the person's whole round. Every other site that writes an exit drops the watch (`observe.rs:397`, `hibernate.rs:586`, `tidy.rs:243`).
3. **A Ctrl-C in a printed start's terminal ends its lease while the agent lives.** `terminal-profiles`, "The printed command runs its agent under flume's lease", by `an-agent-lives-until-its-machine-sends-its-exit`. `ack leased` (`crates/flume/src/commands/mod.rs:1525`, `hold_lease` in `crates/flume/src/profiles/terminal/printed/mod.rs:302`) keeps the default SIGINT and SIGQUIT actions, and its child shares its process group. A Ctrl-C, which a person types to interrupt an agent's turn, ends `ack leased` and not the agent, which catches it. The lease lapses within sixty seconds, so the start is observed exited, lapsed, while its agent runs, and its room is freed. Design 6 lets the lease lapse when its holder is *killed*, not when the person interrupts a turn.
4. **Rex's watch can SIGKILL a process group that is no longer its own.** `WaitWatch::drop` (`crates/flume/src/profiles/terminal/rex/watch.rs:164-172`) sends `kill(-group, SIGKILL)` even after the reader thread has reaped `rex wait` (line 140). A watch is dropped once its exit is recorded, which is always after that reap, so the signal goes to a group id the system may have given to another process. Design 5 kills the child "when the watch is dropped", meaning while it runs.

### Gaps that break no requirement

The apply stage may take these or leave them:

- `hold_lease` returns before writing an end where the command cannot be spawned (`printed/mod.rs:317-319`). The lease, already renewed, then lapses after sixty seconds rather than ending.
- The printed watch's thread reads the lease every 250 ms (`printed/mod.rs:212-231`) rather than sleeping until `until`, as design 6 gives.
- The module doc of the printed profile says how it hears an exit but not that it keeps no watch over the host, which herdr's and Rex's docs say.
- Some assertions are looser than their THEN:
  - `a watch armed on an agent already gone` also takes `Exit::Ended` (`crates/flume-conformance/src/seams/terminal.rs:1340-1351`).
  - `a watch out of reach holds room and is said once` takes any `since` up to a minute past the first settle.
  - `status gives an exit before a settle writes it` never checks that the record beside the exit was living.
  - `a delivered start holds room` reads the record, not the observation.
  - `A stop` of the resident never asserts that every watch ended.
- Some wording still says "five" where four parts are now read from the terminal: `terminal_readings.rs:90` and `:702`, and `place_status.rs:1336`.
- Some docs still say the agent's own record ends its session: `crates/flume-core/src/open_sessions.rs:6`, `ClosedBy` at `crates/flume-seams/src/held.rs:1052`, and the module doc of `crates/flume/tests/profiles/terminal_printed.rs`.
- The Purpose of `openspec/specs/agent-profile/spec.md` still lists `ended` among the profile's readings. No delta changes it.

## What goes back to apply

1. Carry the six `print.rs` tests through `observation_line`, which is now the agent's second line.
2. Ask each hold's end once per settle. The `end_live_holds` pass added after the step loop of `settle` asks again for a hold whose end left a process, so `a_process_left_then_ended` fails.
3. Carry `plugins/claude/tests/hooks.sh` through the printed command's lease, so that its printed starts are observed living and its five checks pass.
4. Settle within a second of an exit heard during a merge-queue gather (defect 1).
5. Drop the start's watch where `wait_on_round` writes its exit (defect 2).
6. Keep a printed start's lease through a Ctrl-C to its agent (defect 3).
7. Signal Rex's `rex wait` group only while its child is unreaped (defect 4).
8. Run the gate again. `conformance:test` and `flume:test` stopped at their first failing binary, so the conformance seam suite (`tests/seams.rs`) and the `flume` crate's integration tests (`commands`, `profiles` and the others) have not run in the gate. This change's own scenarios are among them: the terminal seam's three watch scenarios, `a_leased_command_*` and `the_printed_commands_watch_reads_its_lease`.
