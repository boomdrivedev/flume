# Verify

This is the verify stage of `flume-hears-each-agents-exit-from-its-own-machine`. It ran on `change/flume-hears-each-agents-exit-from-its-own-machine` at `971ce28`. That head holds task 8.5 (`0e3d934`) and the merge of `bolt/flume-follows-each-agent-by-one-observation` at `ae8c3dc`. The bolt stood at `ae8c3dc` when the checks ran.

**Verdict: not archived.** One test of the gate fails: `a_watch_over_a_scratch_repository`, the test of tasks 8.3 and 8.5. It waits for the line `settled <place> in its own task`, and flume host does not say that line within the test's 30 s. OpenSpec reads every task done and validates the change. The change goes back to its apply stage.

## The checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation` ran once with no command, and it failed. It ran the checks that the worktree's own changes affect since `ae8c3dc`. moon ran 29 tasks: 28 completed (3 from its cache), and 1 failed, `flume:test`. sluice recorded 25 results for `971ce28`. It left out `site:release`, which runs only in `forge`. sluice's sandbox refused moon's lookups on the network and bun's writes to its own cache. That caused no failure.

| Task | Outcome |
|---|---|
| `seams:format`, `seams:lint`, `seams:test` (185 unit tests) | pass |
| `fakes:format`, `fakes:lint`, `fakes:test` (101 and 5 tests) | pass |
| `core:format`, `core:lint`, `core:test` (161 unit tests) | pass |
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
thread 'a_watch_over_a_scratch_repository' (67769881) panicked at crates/flume/tests/commands.rs:728:13:
flume host settled /private/tmp/sluice-501/65bbd268bb/f6f787c63d/flume-test-settle-every-56357-44/home/.local/share/flume/places/5cb149120aeb/fix--one no more within 30s: flume host: flume of revision 971ce286b6405fb70fa05b4ade438c1b632e7f2e keeps watch over the host, settling at each change its merge queue's subscription hears and at least every 3600 seconds, and serves status on /private/tmp/sluice-501/65bbd268bb/f6f787c63d/fr-56357-20/host-1d62b5925a.sock
flume host: began the settles of 1 place(s) where something was pending, each in its own task, and passed over 0 whose settle still runs

failures:
    a_watch_over_a_scratch_repository

test result: FAILED. 41 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 43.84s
error: test failed, to rerun pass `-p flume --test commands`
```

flume host began the settle of one place in its own task. It never said `settled <place> in its own task`, so `until_flume_host_settled` (`crates/flume/tests/commands.rs:725`) waited out its 30 s.

This report reads the cause from the code. It did not run the test again. `Watch::begin` (`crates/flume/src/resident.rs:338`) says the line only where `settle_beside` returns `Some`. `settle_beside` (`crates/flume-core/src/settle.rs:166`) takes the place's settle lock with `settling(id, false)`. That call does not wait, so it returns `None` while another command holds the lock. The test runs `flume settle <place>` at once after `end_agent` (`commands.rs:878`). That command can hold the place's lock while flume host's task, woken by the same exit, comes to its turn. Then the task passes the place over and says nothing. The count in `began the settles … passed over 0` does not show this pass-over, because `Watch::settle` counts only the settles that still run when it begins them. Where flume host's settle is passed over, the test can never see the line. So the test does not hold as task 8.5 wrote it.

cargo stopped `flume:test` at the failed binary. The binaries after `commands` did not run in the gate: `drive_workspaces`, `dropped`, `host`, `profiles`, `scratch`, `socket`, `telemetry` and `views`. The Claude Code hook tests of task 7.5 and the printed profile's tests of task 7.2 are among them.

These tests of the change ran in the gate and passed:

- The resident's tests: `an_exit_heard_settles_within_a_second`, `an_exit_heard_while_a_change_gathers_settles_within_a_second`, `an_exit_heard_while_a_moved_follow_gathers_settles_within_a_second` and `flume_host_arms_each_live_start_before_its_first_settle`.
- The `ack leased` end-to-end tests: `a_leased_command_holds_and_ends_its_lease`, `a_leased_command_holds_its_lease_through_an_interrupt` and `a_leased_command_with_another_secret_runs_nothing`.
- `status_gives_an_agents_observation`, `no_herdr_call_names_another_machine`, `a_rex_watch_on_another_machines_server_is_out_of_reach` and `a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped`.

## OpenSpec

- `openspec instructions apply --change flume-hears-each-agents-exit-from-its-own-machine --json`: `state` `all_done`, with 32 of 32 tasks ticked.
- `openspec validate flume-hears-each-agents-exit-from-its-own-machine --strict`: `Change 'flume-hears-each-agents-exit-from-its-own-machine' is valid`.
- `root:changes` in the gate: pass.

## The work against the specs

The eleven deltas hold 42 requirements and 85 scenarios. Every test that a scenario names exists in the tree. The four other snake-case words of the deltas are names of fields and words, not tests: `child_exited`, `last_exit`, `own_settings` and `restore_error`.

- **The base's specs at `ae8c3dc` and the deltas do not overlap.** At `ae8c3dc` the bolt's `place-status`, `seam-contracts` and `seam-fakes` specs have requirements that the bolt only added, about a base place's wait on the entries its conflict names. None of them is a requirement that this change's deltas modify. So the archive would keep them.
- **Task 8.5 steps the place's base before it says the line.** A place's own settle takes the step of its base once for each watch's settle, through the `stepped` set it shares (`crates/flume-core/src/submit.rs:324`). So the line, where flume host says it, comes after flume host's step of `main`, as task 8.5 intends.
- **Task 8.5 does not hold its check.** `a_watch_over_a_scratch_repository` fails in the gate, as the failure above says. The work for the apply stage: make the test wait for an end of flume host's own settle at the code agent's exit that it always sees. Where a command's settle of the place passes flume host's settle over, either flume host says that it passed the place over, or the test does not run its own `settle` while flume host's runs. Then `a_watch_over_a_scratch_repository` passes, and the binaries after `commands` run in the gate.

## The archive

No archive. The gate fails, so the change stays under `openspec/changes/`.
