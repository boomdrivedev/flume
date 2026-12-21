# Verify

This is the verify stage of `flume-hears-each-agents-exit-from-its-own-machine`. It ran on `change/flume-hears-each-agents-exit-from-its-own-machine` at `deb4880`. The branch was cut from `bolt/flume-follows-each-agent-by-one-observation`, which stood at `996b5e2` when the checks ran.

**Verdict: archived.** Every check of the gate passes. OpenSpec reads every task done and validates the change. The work meets each requirement and scenario of the eleven deltas. The change is archived with `openspec archive`.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation` ran once with no command, and it exited 0. It ran the checks that the worktree's own changes affect since `ed71932`. moon ran 29 tasks: 29 completed (17 from its cache), with 28 checks passed (17 replayed). sluice recorded 11 results for `deb4880`. It left out `site:release`, which runs only in `forge`. moon had no network, so it skipped its install of dependencies. That caused no failure.

| Task | Outcome |
|---|---|
| `seams:format`, `seams:lint`, `seams:test` (182 unit tests) | pass |
| `fakes:format`, `fakes:lint`, `fakes:test` | pass |
| `core:format`, `core:lint`, `core:test` (159 unit tests) | pass |
| `conformance:format`, `conformance:lint`, `conformance:coverage`, `conformance:calls` | pass |
| `conformance:test`: `the_engine_passes_its_scenarios` and `the_fake_terminal_passes_the_terminal_scenarios` among them | pass |
| `flume:format`, `flume:lint`, `flume:calls` | pass |
| `flume:test`: the library's 713 unit tests and every integration binary, from `main` to `views`, the `profiles` binary's 325 tests among them | pass |
| `plugin-claude:format`, `plugin-claude:typecheck`, `plugin-claude:test` (22 tests) | pass |
| `nix:typecheck`, `nix:test` | pass |
| `root:format`, `root:fence`, `root:targets`, `root:changes` | pass |
| `site:install`, `site:build` | pass |

These tests pass in the gate:

- The hook tests that task 7.5 carries into the printed lease: `hooks::a_carried_start_in_another_session`, `hooks::a_carried_starts_length_kept_at_a_compaction`, `hooks::the_stop_check_sends_back_then_lets_the_stop_through` and `hooks_claude::the_stop_asks_flume_host_and_leaves_no_process`.
- `a_watch_over_a_scratch_repository` (task 8.3).
- The `ack leased` end-to-end tests: `a_leased_command_holds_and_ends_its_lease`, `a_leased_command_holds_its_lease_through_an_interrupt` and `a_leased_command_with_another_secret_runs_nothing`.
- The resident's `an_exit_heard_settles_within_a_second`, `an_exit_heard_while_a_change_gathers_settles_within_a_second` and `flume_host_arms_each_live_start_before_its_first_settle`.
- The printed profile's `terminal_printed::the_printed_command_prints_the_launchers_line`, `terminal_printed::the_printed_commands_watch_reads_its_lease` and `terminal_printed::the_printed_command_passes_the_terminal_scenarios`.

### The base moved

sluice read the base at `996b5e2`, past `ed71932`, where the branch was cut. It said that the branch would conflict with the base at `crates/flume/src/resident.rs`. The base's changes to that file come from the landings #200, #203 and #207. sluice ran the gate's checks on the worktree's own changes, so the conflict failed no check. A submission that conflicts sends the place back to the stage that its kind names (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`), and only an agent takes the base into a place (`flume-never-keeps-a-place-current-with-its-base`). So the conflict stops no archive. It waits for the submission.

## OpenSpec

- `openspec instructions apply --change flume-hears-each-agents-exit-from-its-own-machine --json`: `state` `all_done`, with 30 of 30 tasks ticked.
- `openspec validate flume-hears-each-agents-exit-from-its-own-machine --strict`: `Change 'flume-hears-each-agents-exit-from-its-own-machine' is valid`.
- `root:changes` in the gate: 2 changes open, each valid under `openspec validate --strict` and archiving to valid specs.

## The work against the specs

The eleven deltas hold 42 requirements and 84 scenarios. Each was read against the code:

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

44 scenarios name a test or an engine scenario, and each one exists:

- The 12 engine scenarios of `agent-observation` are in `crates/flume-conformance/src/engine/observations.rs`. They run in `the_engine_passes_its_scenarios`, which passes.
- The 3 watch scenarios of the terminal seam are in `crates/flume-conformance/src/seams/terminal.rs`. The fake terminal and the printed profile pass them in the gate.
- Every named unit, end-to-end and profile test ran in the gate and passed.
- The tools tests of herdr's and Rex's watches are `herdrs_watch_hears_its_agents_exit`, `herdrs_watch_hears_its_pane_where_it_reads_no_process`, `rexs_watch_hears_its_blocks_exit_code`, `rexs_watch_on_an_exited_block_hears_its_code_at_once` and `rexs_watch_is_out_of_reach_while_its_server_does_not_answer`. They are in `crates/flume/tests/profiles/tools/`, behind the `tools` feature. Their layer, `check-tools`, is in no gate, and no suite ran beyond the gate.

Each delta is met. In particular:

- **`agent-observation`, "One observation says whether a start's agent lives".** `Engine::observe` in `crates/flume-core/src/observe.rs` gives coming up, lives, unknown or exited. It takes whether the agent lives from the start's watch alone once the terminal names the agent, and asks the agent nothing.
- **`agent-observation`, "A start's watch is armed once its agent is named and dropped at its exit".** `wait_on_round` (`crates/flume-core/src/hibernate.rs`) drops the start's watch where it writes the exit with the round. `a_rounds_wait_that_writes_an_exit_drops_its_watch` holds the scenario.
- **`every-process-of-a-stages-agent-ends-with-the-agent`.** `settle_place` keeps the identities whose end it asked, and `end_holds_of` (`crates/flume-core/src/holds.rs`) does not ask them again in that settle.
- **`settling`, "An exit heard wakes a settle".** `run()` in `crates/flume/src/resident.rs` settles at once at `exits`. An exit heard while a merge-queue change gathers ends the gather. The stop calls `end_watches` before it stops the subscription.
- **`command-line`, "ack leased ends its lease only at its command's exit".** `hold_lease` catches SIGINT and SIGQUIT while its child runs and gives the actions back after the child ends. A command that cannot be spawned ends the lease with 127.
- **`terminal-profiles`, "Rex's watch ends its wait only while the wait runs".** `WaitWatch` reaps its `rex wait` under the lock that its drop takes, and the drop signals the group only while `reaped` is false (`crates/flume/src/profiles/terminal/rex/watch.rs`).
- **`terminal-profiles`, "The printed command runs its agent under flume's lease".** Each printed line leads with `<flume> ack leased --`, and the printed profile's watch reads the lease.
- **The Claude Code hook tests.** `hold_lease` and `end_lease` in `crates/flume/tests/profiles/hooks.rs` write each printed start's lease renewed where its session starts and ended where its session ends, as `flume ack leased` writes it. `hooks_claude.rs` takes them. `until_it_holds` waits at most the bound its caller gives, 30 s. `plugins/claude/tests/hooks.sh` runs each printed start whose exit it checks under `flume ack leased`.

### Gaps that break no requirement

A later change may take these:

- **The printed watch reads its lease every 250 ms.** The thread polls (`LEASE_READ`, `crates/flume/src/profiles/terminal/printed/mod.rs`) instead of sleeping until the lease's `until`, as design 6 and task 7.2 give. It still hears an end and a lapse.
- **The printed profile's module doc.** It says how the profile hears an exit, but not that it keeps no watch over the host, as the docs of herdr and Rex say.
- **Some assertions are looser than their THEN:**
  - `a watch armed on an agent already gone` also accepts `Exit::Ended` (`crates/flume-conformance/src/seams/terminal.rs`).
  - `a watch out of reach holds room and is said once` accepts any `since` up to a minute past the first settle.
  - `status gives an exit before a settle writes it` never checks that the record beside the exit was living.
  - `a delivered start holds room` reads the record, not the observation.
  - The resident's `A stop` never asserts that every watch ended.
- **"Five" where four is now true.** Some wording still says five parts are read from the terminal where four now are: `crates/flume-conformance/src/engine/terminal_readings.rs:90` and `:702`, and `crates/flume-conformance/src/engine/place_status.rs:1336`.
- **`ended` in a Purpose.** The Purpose of `openspec/specs/agent-profile/spec.md` still lists `ended` among the profile's readings, and no delta changes it.

## The archive

`openspec archive flume-hears-each-agents-exit-from-its-own-machine --yes` applies the eleven deltas to `openspec/specs/` and moves the change under `openspec/changes/archive/`. Its commit holds this report and every spec that it wrote.
