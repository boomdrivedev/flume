# Verify: every-flume-command-reaches-the-store-through-flume-host

Verified on `change/every-flume-command-reaches-the-store-through-flume-host` at `ee916c07`, against its base `main`.

**Verdict: not archived.** The whole checks fail. The change goes back to its code stage.

## The whole checks

`sluice exec main`, run once: **failed** (exit 1). Of 36 tasks, 33 passed and 3 failed: `flume:test`, `flume:tools` and `plugin-claude:test`. The run took 12m 58s.

sluice recorded 32 results under their keys for `ee916c0`. For the 3 failed tasks, it said "could not run: … the host's system was switched during the run, from `/nix/store/nf4aakgha…-darwin-system-26.05.c3e90c8` to `/nix/store/dkdfzgch…-darwin-system-26.05.c3e90c8`", and recorded nothing. The failure of `plugin-claude:test` does not come from that switch: its script runs its commands in an order that this change refuses. The failures of `flume:tools` are all in tests that serve flume host through the change's new helper, and they read as the helper's own failures. The checks were run once, as this stage runs them, so this report does not say whether `kinds_lock_two_writers_at_once_and_a_removal` fails again.

### `plugin-claude:test`: the launch is refused before flume host runs

`plugins/claude/tests/hooks.sh` runs `flume launch` at line 83, and it starts `flume host` only afterwards, at line 100 (`resident`). Under this change, a command that builds the core reaches flume host first. So the launch is refused, and every step after it fails on the place it did not make. There were 34 failures, the first ones:

```
FAIL: the launch
FAIL: the place is at null
FAIL: the printed command names no environment file: null
FAIL: no plugin at
FAIL: status --line: refused: no place …/places/b158b7f38af1/null stands on this host
FAIL: started before the ack
FAIL: the stop did not settle the place: null
FAIL: the launch for the pane
```

No task of the change names `plugins/claude/tests/hooks.sh`. The script has to start flume host before its first command that builds the core, as the tests of task 5 do.

### `flume:tools`: 12 of 152 tests failed

In 11 of them, the kit's stop of flume host, which is `crates/flume/tests/common/flume_host.rs` (`kill -TERM "$(cat "$1")"` on `<state>/host.lock`), finds no lock to read:

```
thread 'flume host's kit' panicked at …/weir-resident/src/kit/mod.rs:305:9:
the stop command `flume host's stop` ended with Some(ExitStatus(unix_wait_status(256))):
cat: /private/tmp/sluice-501/…/w93569-N/state/flume/host.lock: No such file or directory
stop: line 0: kill: `': not a pid or valid job spec
```

These are the 11:

- `open::s107_a_design_session_through_the_binary`
- `open::s90_a_streams_view_through_the_binary`
- `open::s90_the_printed_window_through_the_binary`
- `open::s91_a_stream_under_the_printed_command_beside_one_under_herdr`
- `open_sessions::s104_the_time_passing_lets_the_agent_go_and_a_late_answer_starts_a_fresh_one`
- `open_sessions::s105_the_agents_account_spent_within_the_hour_and_a_retry_answers`
- `open_sessions::s105_the_agents_session_ended_within_the_hour_and_a_retry_answers`
- `open_sessions::s4_an_answer_within_the_hour_by_a_retry_and_a_message_reaches_the_same_session`
- `walkthroughs::a_person_reaches_a_fixs_agent_through_a_relay`
- `walkthroughs::a_standing_agent_under_herdr_takes_a_fixs_end_through_the_binary`
- `walkthroughs::s93_a_question_for_easts_ops_is_answered_once_by_its_woken_run`

The 12th, `walkthroughs::a_fix_on_a_stream_under_rex_lands_through_the_binary`, ran to the kit's limit and found no flume host:

```
thread 'flume host's kit' panicked at …/weir-resident/src/kit/mod.rs:158:9:
the test was still running at its limit of 600s
thread 'walkthroughs::a_fix_on_a_stream_under_rex_lands_through_the_binary' panicked at crates/flume/tests/profiles/tools/walk.rs:558:9:
flume status refused: {"refused":{"refusal":{"reason":"flume host answers on no socket at /private/tmp/sluice-501/…/fr-f62c081fba7a/host-f62c081fba.sock (No such file or directory (os error 2)); the host's service manager runs flume host"}}}
```

### `flume:test`: 1 test failed in `--test commands`

`kinds_lock_two_writers_at_once_and_a_removal` failed. In its round 0, one of the two `flume kinds lock --host` writers that run at once exited with a status other than 0:

```
thread 'kinds_lock_two_writers_at_once_and_a_removal' panicked at crates/flume/tests/commands.rs:1435:13:
round 0
```

The other 18 tests of `commands` passed, among them `store_asks_flume_host`, `store_with_no_flume_host_is_refused` and `a_launch_with_no_flume_host_is_refused_before_it_acts`. The library's 427 unit tests passed. `cargo test -p flume` stopped at `tests/commands.rs`, the first test binary that failed. So `tests/profiles.rs`, `tests/telemetry.rs` and the binaries after them did not run in the whole checks. Among them are `drive_livestore` and `hooks_claude`.

### What passed

Every format and lint task, the tests of `events`, `host-socket`, `seams`, `core`, `fakes` and `conformance`, the tasks of `nix`, `site` and `root`, and the tasks of `plugin-herdr`.

## OpenSpec

- `openspec instructions apply --change every-flume-command-reaches-the-store-through-flume-host --json`: `state: all_done`. All 18 tasks are ticked, 1.1 to 7.1.
- `openspec validate every-flume-command-reaches-the-store-through-flume-host --strict`: "Change 'every-flume-command-reaches-the-store-through-flume-host' is valid".

## The specs against the work

Each requirement and scenario of the delta specs has its code and the test that the scenario names. Its outcome is the one the whole checks gave above.

| Spec | Requirement / scenario | Where it is met | Outcome in the whole checks |
|---|---|---|---|
| command-line | host runs the host's resident: The lock names flume host | `resident::lock` writes `std::process::id()`; `resident::tests::the_lock_names_its_holder` | passed |
| command-line | store asks flume host: Asked through the resident | `served::store_at` asks `Ask::Read`; `commands::store_asks_flume_host` | passed |
| command-line | store asks flume host: No flume host | `commands::store_with_no_flume_host_is_refused` | passed |
| command-line | flume host answers a read ask: A read | `Ask::Read` answered by the lead after its run; `served::tests::a_read_gives_the_stores_document` | passed |
| command-line | flume host answers a read ask: A store that is not open | `commands::a_store_ask_names_a_store_another_holds` | passed |
| command-line | A command reaches flume host before it acts | `commands::run_built` runs `served::reach` before each build, `flume host` excepted; `commands::a_launch_with_no_flume_host_is_refused_before_it_acts` | passed |
| command-line | A hook that finds no flume host acts on nothing | the hook arm says the first refused reach once on stderr and exits 0; `hooks_claude::with_no_flume_host_the_stop_leaves_no_process` | not run: `flume:test` stopped before `tests/profiles.rs` |
| command-line | A client that closes after its hello asked nothing | `served` returns quietly where no line follows the hello; `served::tests::a_reach_is_said_nothing_of` | passed |
| command-line | REMOVED: flume host answers a store ask | `Ask::Store` is gone, `PROTOCOL` is 2 | passed |
| drive-store-profile | The store's folder, Opened again, A second leader, The token ends the task | `profiles::drive_store` over `weir_resident::store::Opening::new(state, "flume", "local", …)` on the tasks' tracker under a child token; the six tests of `drive_livestore` and task 2.3's test, through `weir_resident::kit::run` | not run: `flume:test` stopped before `tests/profiles.rs` |
| drive-stores | flume host alone leads the store: No flume host | `commands::store_with_no_flume_host_is_refused` | passed |
| drive-stores | at each change it learns of: A launch heard by flume host | the lead runs at start, after each settle, at each state event and at each `read`; `commands::store_asks_flume_host` | passed |
| drive-stores | at each change it learns of: A refused commit | `resident::tests::it_brings_the_store_into_line_at_start_and_after_each_settle` and the lead's other unit tests | passed |

The site's `reference/commands.md` and `reference/state.md` say what task 7.1 names.

The code meets each requirement as written. The work still falls short, for three reasons:

- The change's break of a launch with no flume host was not carried into `plugins/claude/tests/hooks.sh`.
- The end-to-end tests that serve flume host through the kit fail in `flume:tools`, and `kinds_lock_two_writers_at_once_and_a_removal` fails in `flume:test`.
- `flume:test` stopped at that failure, so the profile's and the hook's scenarios were not checked.
