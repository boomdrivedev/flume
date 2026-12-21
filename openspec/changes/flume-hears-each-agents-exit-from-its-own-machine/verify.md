# Verify

This is the verify stage of `flume-hears-each-agents-exit-from-its-own-machine`. It ran on `change/flume-hears-each-agents-exit-from-its-own-machine` at `765e098`. That head includes the merge of `bolt/flume-follows-each-agent-by-one-observation` at `d30f80e` and task 8.4. The branch was cut from that bolt, which stood at `d30f80e` when the checks ran.

**Verdict: not archived.** One test of the gate fails: `a_watch_over_a_scratch_repository`, the test of task 8.3. It waits for words that flume host no longer says after the merge. OpenSpec reads every task done and validates the change. The change goes back to its apply stage.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation` ran once with no command, and it failed. It ran the checks that the worktree's own changes affect since `d30f80e`. moon ran 29 tasks: 28 completed (2 from its cache), and 1 failed, `flume:test`. sluice recorded 26 results for `765e098`. It left out `site:release`, which runs only in `forge`. sluice's sandbox refused moon's lookups on the network and bun's writes to its own cache. That caused no failure.

| Task | Outcome |
|---|---|
| `seams:format`, `seams:lint`, `seams:test` (182 unit tests) | pass |
| `fakes:format`, `fakes:lint`, `fakes:test` (100 and 5 tests) | pass |
| `core:format`, `core:lint`, `core:test` (159 unit tests) | pass |
| `conformance:format`, `conformance:lint`, `conformance:coverage`, `conformance:calls` | pass |
| `conformance:test`: `the_engine_passes_its_scenarios` and `the_fake_terminal_passes_the_terminal_scenarios` among them | pass |
| `flume:format`, `flume:lint`, `flume:calls` | pass |
| `flume:test` | **fail**, in the `commands` binary: 41 passed, 1 failed |
| `plugin-claude:format`, `plugin-claude:typecheck`, `plugin-claude:test` | pass |
| `nix:typecheck`, `nix:test` | pass |
| `root:format`, `root:fence`, `root:targets`, `root:changes` | pass |
| `site:install`, `site:build` | pass |

### The failure

```
---- a_watch_over_a_scratch_repository stdout ----
thread 'a_watch_over_a_scratch_repository' panicked at crates/flume/tests/commands.rs:715:13:
flume host settled no place within 30s: flume host: flume of revision 765e098b1886889dd5114df14311ac7bfa309426 keeps watch over the host, settling at each change its merge queue's subscription hears and at least every 3600 seconds, and serves status on /private/tmp/sluice-501/65bbd268bb/f6f787c63d/fr-65435-20/host-2bbdf3311f.sock
flume host: began the settles of 1 place(s) where something was pending, each in its own task, and passed over 0 whose settle still runs

failures:
    a_watch_over_a_scratch_repository

test result: FAILED. 41 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 38.80s
error: test failed, to rerun pass `-p flume --test commands`
```

Task 8.3 gives `until_flume_host_settled` (`crates/flume/tests/commands.rs:705`). It waits until flume host's log holds `flume host: settled 1 place(s) where something was pending`. The merge took in the base's watch, which settles each pending place in its own task. Now `Watch::settle` (`crates/flume/src/resident.rs:456`) says `began the settles of 1 place(s) where something was pending, each in its own task, and passed over 0 whose settle still runs`. No line of `crates/flume/src` says the words that the test waits for. So the test waits out its 30 s and fails. Also, a line that says the settle began does not say that the place's own settle ended. The test needs to know that this settle ended before it counts the merge queue's steps.

cargo stopped `flume:test` at the failed binary. The binaries after `commands` did not run in the gate: `drive_workspaces`, `dropped`, `host`, `profiles`, `scratch`, `socket`, `telemetry` and `views`. The Claude Code hook tests of task 7.5 and the printed profile's tests of task 7.2 are among them.

These tests of the change ran in the gate and passed:

- The resident's tests: `an_exit_heard_settles_within_a_second`, `an_exit_heard_while_a_change_gathers_settles_within_a_second`, `an_exit_heard_while_a_moved_follow_gathers_settles_within_a_second` (task 8.4) and `flume_host_arms_each_live_start_before_its_first_settle`.
- The `ack leased` end-to-end tests: `a_leased_command_holds_and_ends_its_lease`, `a_leased_command_holds_its_lease_through_an_interrupt` and `a_leased_command_with_another_secret_runs_nothing`.
- `status_gives_an_agents_observation`, the `host::exit` unit tests, `no_herdr_call_names_another_machine`, `a_rex_watch_on_another_machines_server_is_out_of_reach` and `a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped`.

## OpenSpec

- `openspec instructions apply --change flume-hears-each-agents-exit-from-its-own-machine --json`: `state` `all_done`, with 31 of 31 tasks ticked.
- `openspec validate flume-hears-each-agents-exit-from-its-own-machine --strict`: `Change 'flume-hears-each-agents-exit-from-its-own-machine' is valid`.
- `root:changes` in the gate: pass.

## The work against the specs

The eleven deltas hold 42 requirements and 85 scenarios. The settling delta's scenario "An exit heard while a moved follow gathers" is the new one, from task 8.4. Every test that a scenario names exists in the tree. The four other snake-case words of the deltas are names of fields and words, not tests: `child_exited`, `last_exit`, `own_settings` and `restore_error`.

- **Task 8.4 holds its scenario.** The merge keeps both sides of `Settles` in `crates/flume/src/resident.rs`: `on_exit`, `arm_live` and `end_watches` beside the base's `moved`. In `run()`, the gather after `settles.moved()` ends at `exits.notified()`, as the gather after `heard` does. `an_exit_heard_while_a_moved_follow_gathers_settles_within_a_second` passes.
- **Each settle of a place in its own task shares the watches.** `Watch` builds the core again for each call. Each build takes the host's one `Watches` (`with_watches`, `resident.rs:971`). So `settle_beside`, which runs in each place's own task, reads the same watches as `on_exit`, `arm_live` and `end_watches`.
- **The base's other changes since the prior verify.** `b3af20a` changes only comments in `crates/flume-core/src/settle.rs`. Its spec changes, `command-stages` and `statechart-kinds`, are outside the eleven deltas.
- **Task 8.3 does not hold after the merge.** Its scenario in `crates/flume/tests/commands.rs` fails in the gate, as the failure above says. The work for the apply stage: make `until_flume_host_settled` wait for what the merged resident says once the place's own settle, run in its own task, has ended at the exit that the code agent's watch heard. Where the resident says nothing at that end, give it a line to say. Then `a_watch_over_a_scratch_repository` passes, and the binaries after `commands` run in the gate.

## The archive

No archive. The gate fails, so the change stays under `openspec/changes/`.
