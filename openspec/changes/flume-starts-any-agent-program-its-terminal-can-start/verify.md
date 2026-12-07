# Verify: flume-starts-any-agent-program-its-terminal-can-start

Verified on `change/flume-starts-any-agent-program-its-terminal-can-start`
at `61d523d`, cut from `bolt/flume-runs-any-agent-program`, on
2026-12-07.

**Outcome: not archived.** The whole checks pass and OpenSpec's checks
pass, but the work falls short in four places, listed under "What
fails". The change goes back to its code stage.

## The whole checks

`devenv shell -- sluice exec bolt/flume-runs-any-agent-program` ran the
gate's checks, `#check-static`, for the projects the branch's changes
since `9450be8` affect. Its outcome: **passed: 12 tasks**, exit 0, and
sluice recorded the 12 results under their keys for `61d523d`.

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
  `state` is `all_done`, the 61 tasks of `tasks.md` each `done: true`.
- `openspec validate flume-starts-any-agent-program-its-terminal-can-start --strict`:
  `Change 'flume-starts-any-agent-program-its-terminal-can-start' is valid`.

## The tests beside the checks

To show each scenario holds, the fast layer and flume's tools layer ran
beside the whole checks, through sluice.

`devenv shell -- sluice exec bolt/flume-runs-any-agent-program -- moon run :#check-fast`:
exit 1, **`conformance:test` failed**. moon then stopped `flume:test`
before it finished. Every other task of the layer that ran passed:
`seams:test` (161 passed), `core:test` (131), `fakes:test` (83),
`events:test` (31), `host-socket:test` (10), `nix:test`,
`plugin-claude:test`, `plugin-herdr:test`, `site:build`,
`conformance:coverage` and each root task. In `conformance:test`, the
lib's 10 tests and `the_engine_passes_its_scenarios` passed, and
`no_tool_is_named_outside_a_profile` failed. cargo then stopped, so
`tests/seams.rs` did not run.

`conformance:coverage`: every clause of Parts A and B, I1 to I8 and S1
to S131 at `3a3b287` is cited by the suite's 1401 scenarios. 170 to
174, S71 and S73 to S75 are cited, and S72 is left to the plan stage's
change.

`devenv shell -- sluice exec bolt/flume-runs-any-agent-program -- moon run flume:test flume:tools`:
exit 1, **`flume:test` failed**: 832 passed, 1 failed, 2 ignored. moon
stopped `flume:tools` while it was building.

`devenv shell -- sluice exec bolt/flume-runs-any-agent-program -- moon run flume:tools`:
exit 101, 164 passed and 1 failed. The failure is
`merge_queue_sluice::a_base_taken_into_a_base_places_branch_over_a_scratch_repository`,
which panicked at `crates/flume/tests/profiles/tools/merge_queue_sluice.rs:1130`
with "main's revision unread". This branch touches neither that test nor
the sluice profile, so this report does not count it against the change.
Every tools test that a task of this change names passed:
`herdr_starts_omp_once_its_integration_is_installed`,
`herdr_runs_the_launcher_in_the_programs_place`,
`herdr_reads_the_process_its_program_runs_in`,
`herdrs_watched_send_sees_the_turn`, `herdrs_watched_send_reads_no_turn`
and the walkthrough `a_fix_runs_through_on_amp`.

The end-to-end tests that the tasks name passed:
`a_launch_naming_amp_is_taken_and_refused_a_model`,
`a_launch_naming_a_program_with_no_entry_is_refused`,
`amp_runs_in_the_launchers_process`,
`a_launcher_that_finds_its_start_otherwise_runs_nothing`,
`launched_outside_a_start_runs_nothing`,
`the_launcher_becomes_the_command_once_its_start_matches`, and the
three `agent_common` tests.

## What fails

1. **A tool is named outside a profile** (`code-outside-a-profile-names-no-tool`).
   `crates/flume-conformance/tests/no_tool.rs`'s
   `no_tool_is_named_outside_a_profile` fails with "a tool is named
   outside a profile (core.1)". It names `claude` at:
   - `crates/flume/src/commands/launch.rs` lines 332, 334, 340, 347, 356, 360, 363, 364 and 372, in the unit test `agent_settings_build_a_models_table_and_an_efforts` (commit `30337ebbf`);
   - `crates/flume/src/host/config.rs` lines 2052, 2056, 2097, 2101 and 2120, in the unit tests of the host's model and effort tables (commit `8fad7cf0c`);
   - `crates/flume-seams/src/kinds.rs` line 622, the doc comment of `PerProgram::written` (commit `17a4690d0`).

   The base names `claude` in none of these files. The search reads every
   Rust source outside a profile, tests and comments among them.
2. **A test of the base still says the resolver binds no other
   program.** `crates/flume/tests/profiles/agent_claude.rs:1493`,
   `the_resolver_binds_the_program_by_name_or_path`, asserts
   `resolver.agent("codex").is_none()`. That test fails. `codex` is now
   an entry bound to the common profile, which `agent-programs`' "The
   resolver binds every entry and nothing else" requires. The test must
   change with the change.
3. **Two scenarios of `account-pools` are held by no test.**
   `crates/flume-conformance/src/engine/account_pools.rs` holds none of
   these two, and nothing in the tree asserts the words of
   `another_program` (`crates/flume-core/src/start.rs:227`):
   - "A spent agent's stage moves to another program": a stage that names no program has its agent on other-1 of `other` spent. Its stage starts afresh on agent-1, its program `agent` from `account`. Status says it moved from other-1 to agent-1 because other-1 was spent, and that its conversation stayed because agent-1 runs another program.
   - "A lost conversation's retry": its retry while other-1 is usable takes other-1 for its conversation, its program `other` from `account`, and no affinity moves.

   The code is in place (`start.rs:680-694`, `accounts.rs:487-492`), but
   no scenario runs this path across two programs.
4. **The fake's default harness does not build every part.**
   `seam-fakes`' "The fake scripted as each harness scripts it" says the
   fake's parts "build every part by default, and each script degrades
   its own parts alone". `FakeAgentHarness::default()` and `scripted()`
   in `crates/flume-conformance/src/fake_harness.rs` never call
   `offer_deliver()`. The fake under its default harness therefore
   builds 15 of the 16 parts, with deliver degraded. No test checks
   which parts each harness builds:
   `answers_agree_with_the_parts` (`crates/flume-conformance/src/seams/agent.rs:426`)
   holds the answers to whatever `parts()` gives. A script that
   degraded an extra part would pass.

### A point to settle

- `terminal-readings`' "Each settle records when it read the agent
  waiting" says "Status, the list and a wait SHALL write nothing of it".
  A wait with no host watching runs `settle_pending`
  (`crates/flume-core/src/wait.rs:91`). That is a full settle, which
  writes `waiting_read` through `settle_place`'s `read_waiting`
  (`crates/flume-core/src/settle.rs:287`). Either this settle counts as
  a settle, in which case the requirement's words should say so, or the
  wait must not record. No scenario covers it.

## The specs against the work

Each delta was read against the code and the test that holds each
scenario. Every requirement not named under "What fails" holds.

| spec | outcome |
|---|---|
| `agent-programs` | every scenario holds: `programs.rs`' `every_kind_herdr_starts_has_its_entry`, `built_in.rs`' `the_built_in_resolver_binds_every_entry`, the three `agent_common` tests, `engine/agent_programs.rs`, and the launches in `tests/commands.rs`. A stale test contradicts "Every entry bound" (failure 2) |
| `agent-profile` | holds: `claude_code_builds_every_part`, `the_profile_passes_the_agent_scenarios`, `the_command_passes_a_models_entry` |
| `agent-model` | holds: `engine/agent_model.rs`' six scenarios, citing 172 |
| `agent-effort` | holds: `engine/agent_effort.rs`' four scenarios |
| `launching` | holds: "flume's default and a pool" in `engine/account_pools.rs` |
| `command-line` | holds: `agent_settings_build_a_models_table_and_an_efforts`, and the launcher's end-to-end tests |
| `kinds-profile` | holds: `a_declaration_gives_a_model_or_a_table_of_programs` and the weir profile's effort tests |
| `store-profile` | holds: `host::config`'s model and effort tests |
| `agent-launcher` | holds: `engine/agent_launcher.rs`, `the_launcher_finds_the_program_past_itself`, `a_launchers_word_is_written_once`, and the end-to-end tests |
| `terminal-profiles` | holds: herdr's integration, launcher, process and watched-send tests under the pinned herdr, `the_printed_command_prints_the_launchers_line`, and the walkthrough's "Blocked for a profile that does not build asking" |
| `terminal-readings` | holds: `engine/terminal_readings.rs`, S73 over the fakes, and `a_fix_runs_through_on_amp`. One point to settle (above) |
| `place-line` | holds: "An agent whose terminal reads it asking" in `engine/place_line.rs` |
| `place-status` | holds: `engine/place_status.rs`' model, effort, degraded and account's-program scenarios, and `a_degraded_part_is_printed_on_its_own_line` |
| `account-pools` | falls short: two scenarios untested (failure 3). The other twelve hold in `engine/account_pools.rs` |
| `seam-contracts` | holds: `round_trip.rs`' and `terminal.rs`' unit tests, and the agent and store scenarios |
| `seam-fakes` | falls short: the default harness does not build deliver (failure 4). The other six scenarios hold in `crates/flume-fakes/tests/fakes.rs` and `engine/agent_model.rs` |
| `clause-coverage` | holds: `the_clauses_listed` and `conformance:coverage` |
