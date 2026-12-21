# Tasks

Each task names the narrowest check that shows it done, run as written. Where a check runs a test of the `flume` crate's `tools` target, `CARGO_TARGET_DIR` is `target/tools`, as `flume:tools` gives it. The verify stage runs the repository's whole checks once.

## 1. The seams

- [x] 1.1 `crates/flume-seams` gives `Exit` (`code`, `ended`, `gone`, `lapsed`, `never_opened`, `never_renewed`, `recorded_before`), `Heard` (`nothing`, `not_yet`, `exited`, `lost`), `Observation` (`coming_up`, `lives` with its doing and what it said, `unknown` with why, `exited` with its exit) and `Observed` (an observation and its time), each serialized in snake case; the unit test `an_observation_round_trips` writes and reads each (design 2). Check: `devenv shell -- cargo test -p flume-seams an_observation_round_trips`.
- [x] 1.2 `crates/flume-seams/src/terminal.rs` gives the `Watch` trait, `Wake`, `NO_WATCH` and `Terminal::watch`, whose default answers `Lost` with `NO_WATCH` and never calls its wake; the seam's doc comment says a watch hears one agent's exit, wakes flume host and settles nothing (`no-terminal-settles-a-place`); the unit test `a_terminal_that_keeps_the_seams_default_keeps_no_watch` holds the seam-contracts scenario (design 3). Check: `devenv shell -- cargo test -p flume-seams a_terminal_that_keeps_the_seams_default_keeps_no_watch`.
- [x] 1.3 The agent seam loses `Part::Ended` and `Agent::ended`, so its parts are fifteen and `ended` is refused as a part's word. The same task takes `ended` out of every implementor and reader: the fake agent (`crates/flume-fakes/src/agent.rs`, whose script "the five" from the terminal becomes the four), Claude Code's profile (`crates/flume/src/profiles/agent/claude/mod.rs` and `record.rs`'s `ended`), the common profile (`common.rs`), `state_of` in `crates/flume-core/src/reading.rs`, and each test and scenario of the workspace that names `ended` as a part or the fake's five. The unit tests `each_part_reads_back_from_its_word` and `a_profile_that_keeps_the_seams_defaults_builds_no_part`, the fakes test `a_new_fake_agent_builds_its_default_parts`, and the profile tests `the_common_profile_builds_no_part` and `claude_code_builds_every_part` hold the deltas' scenarios (design 8). Check: `devenv shell -- cargo test -p flume-seams each_part_reads_back_from_its_word`, then `devenv shell -- cargo test -p flume-fakes --test fakes a_new_fake_agent_builds_its_default_parts`, then `devenv shell -- cargo test -p flume --test profiles agent_common::the_common_profile_builds_no_part`, then `devenv shell -- cargo test -p flume --test profiles agent_claude::claude_code_builds_every_part`.

## 2. The fake terminal

- [x] 2.1 `crates/flume-fakes/src/terminal.rs` builds `watch`, as decision 10 gives:
  - a run number for each agent, with a bare bring-back starting a new run;
  - exits heard, unless held back, at a kill, a close, a state set or scheduled stopped and `forget_all`, each calling the wake once;
  - `hold_exit`, `send_exit`, `no_sender`, `lose` and `reach`;
  - a log line for each arm.

  The test `the_fake_terminal_sends_each_watched_exit` in `crates/flume-fakes/tests/fakes.rs` holds the seam-fakes scenario. Check: `devenv shell -- cargo test -p flume-fakes --test fakes the_fake_terminal_sends_each_watched_exit`.

## 3. The observation in the core

- [x] 3.1 `StartHeld` gains `named`, written where `open` in `start.rs` clears `opening` on an opened answer, and `observed`, each left out of the JSON while unset. `crates/flume-core/src/observe.rs` gives `Engine::observe(place, start, look)` with `Look::Life` and `Look::Whole`, as decision 1 gives:
  - the opening, `named`, a recorded exit, then the watch;
  - a watch with no sender coming up until the stage's limit;
  - a living agent's doing from the terminal, with stopped read as unknown, and what it said from the agent seam.

  The engine holds the watches by identity, arms one at a start's first observation once it is named and again at the first observation of the settle after one that read it `Lost`, and drops it once the start's exit is recorded or the place is tidied. `Engine::on_exit` sets the wake, and `Engine::arm_live` arms every start whose record holds no exit. Its unit tests over the fakes cover each answer and each arm. Check: `devenv shell -- cargo test -p flume-core --lib observe`.
- [x] 3.2 `StartHeld` loses `live`. A serde shim reads a legacy `live` once, as decision 2 gives, and the unit test `a_start_written_with_a_live_flag_reads_its_observation` holds the agent-observation scenario. Every reader of `start.live` in `crates/flume-core` takes the observation instead: `live_start` and `live_starts` in `start.rs`, `pending.rs`, the queue's count in `room.rs`, `status.rs`, stop and message in `acts.rs`, `advance` and `run_over` in `settle.rs`, `session_holds` in `live.rs`, and each other file the proposal's Impact names. Every write of `start.live` goes, with the close each site writes kept, and the answer in `open_sessions.rs` no longer reopens the start. Each step that read `AgentState::Stopped` as the agent's end reads `Observation::Exited`. The same task carries the change through each test and scenario of the workspace that names `live` (`crates/flume-fakes/tests/fakes.rs`, `crates/flume-conformance/src`, `crates/flume/tests/profiles`) (design 2). Check: `devenv shell -- cargo test -p flume-seams a_start_written_with_a_live_flag_reads_its_observation`, then `devenv shell -- cargo test -p flume-core --lib`, then `devenv shell -- cargo check --workspace --all-targets --all-features`.
- [x] 3.3 Each settle writes `observed` where the observation differs from the record by its kind or why, and takes the close it implies in every state of the start. A settle that first writes a start unknown sends one telemetry record, `agent unknown`, naming why, and one that writes its exit sends `agent exited` (design 9). Check: `devenv shell -- cargo test -p flume-core --lib telemetry`, then `devenv shell -- cargo test -p flume-core --lib settle`.
- [x] 3.4 `AgentStatus` in `crates/flume-core/src/answer.rs` gives `observation`, and `recorded` with its time where the record differs. The person's form in `crates/flume/src/commands/print.rs` gives them as the place-status scenario words them, and the unit test `status_gives_an_agents_observation` holds that scenario. Check: `devenv shell -- cargo test -p flume --lib status_gives_an_agents_observation`.
- [x] 3.5 The person's form's unit tests in `crates/flume/src/commands/print.rs` (`a_long_own_setting_is_elided`, `an_agent_with_no_own_settings`, `an_agent_with_own_settings_from_a_file_and_inline`, `an_effort_from_the_launch`, `an_effort_the_accounts_variable_outranks`, `no_effort`) read an agent's settings after its third line, since `observation_line` is now its second. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib commands::print`.
- [x] 3.6 `wait_on_round` in `crates/flume-core/src/hibernate.rs` drops the start's watch where it writes the start's exit with the round, as every write of an exit does, and the unit test `a_rounds_wait_that_writes_an_exit_drops_its_watch` holds the agent-observation scenario "A round's wait on an agent that exited". The doc comments of `open_sessions.rs` and `ClosedBy` say the agent's exit is heard by its watch, not read from its own record. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-core --lib observe`.
- [x] 3.7 A settle asks each hold's end once: `settle_place` in `crates/flume-core/src/settle.rs` keeps the identities whose end it asked, and `end_live_holds` in `holds.rs` asks none of them again in that settle, so the pass after the step loop asks nothing a step's pass asked (`every-process-of-a-stages-agent-ends-with-the-agent`), and the engine scenario `agent processes: where the host leaves 41 sleep at its next end ...` passes. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 4. The conformance suites

- [x] 4.1 `crates/flume-conformance/src/seams/terminal.rs` holds the scenarios `a watch hears its agent's exit`, `a watch armed on an agent already gone hears its exit at once` and `a watch on an identity never opened hears it gone`, each ending its agent's program through its harness, and the fake terminal passes them (design 10). Check: `devenv shell -- cargo test -p flume-conformance --test seams the_fake_terminal_passes_the_terminal_scenarios`.
- [x] 4.2 The engine's existing scenarios read the deltas' changed scenarios:
  - `terminal_readings.rs`: the agent's exit sent in "Lost with its screen", and the four read from the terminal;
  - `held_state.rs` and `restart.rs`: a restart's watch hearing gone, and a bare agent's start exited from the first settle with its room free;
  - `place_status.rs`: the four degraded parts;
  - each other suite whose scenario reads a start not live by a flag, or a closed start's room freed before its agent's exit: each reads the observation, the fake terminal's stop sending the exit.

  Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 4.3 The new `crates/flume-conformance/src/engine/observations.rs`, listed in `engine/mod.rs`, holds each engine scenario of the agent-observation delta by the name the delta gives it, each citing the statement's clauses it holds as the suite's other scenarios cite them, 70 for room, 77 for a restart and 98 for a terminal's answers among them. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 5. herdr's watch

- [x] 5.1 `crates/flume/src/host/exit.rs`, listed in `host/mod.rs`, gives `notice(pid, started)`, as decision 4 gives:
  - kqueue's `EVFILT_PROC` and `NOTE_EXIT` on macOS, and a pidfd and `poll` on Linux, through `libc`;
  - the process's start time checked before and after registering;
  - a stop at drop;
  - gone for a process that is absent or that started at another time.

  The unit tests `an_exit_notice_on_another_start_time_is_gone`, `an_exit_notice_on_an_ended_process_is_gone`, and `an_exit_notice_hears_its_process_end`, which ends a child it started, hold it. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib host::exit`.
- [x] 5.2 The herdr profile (`crates/flume/src/profiles/terminal/herdr/mod.rs`) builds `watch`, as decision 4 gives:
  - `Kept` gains `pid` and `started`, left out while none and none in a record written before;
  - the watch reads `program_process` once where they are none, and arms the exit notice;
  - one `events.subscribe` connection for each server socket, for `pane.exited` and `pane.closed`, where no process is read, bounded, and lost when it ends;
  - gone for a pane or server that is gone;
  - the module's doc comment says it keeps no watch over the host.

  The unit test `no_herdr_call_names_another_machine` holds its scenario. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib profiles::terminal::herdr`.
- [x] 5.3 The tools tests `herdrs_watch_hears_its_agents_exit` and `herdrs_watch_hears_its_pane_where_it_reads_no_process` in `crates/flume/tests/profiles/tools/terminal_herdr.rs` hold the terminal-profiles scenarios against the pinned herdr. `a_pane_herdr_could_not_bring_back_reads_stopped` checks that its watch answers gone. The herdr harness of the terminal seam's scenarios ends an agent's program in its pane, so `the_herdr_profile_passes_the_terminal_scenarios` runs the watch's scenarios. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --features tools --test tools terminal_herdr::herdrs_watch`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --features tools --test tools terminal_herdr::a_pane_herdr_could_not_bring_back_reads_stopped`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --features tools --test tools terminal_herdr::the_herdr_profile_passes_the_terminal_scenarios`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --features tools --test tools walkthroughs::a_fix_runs_through_on_amp`.

## 6. Rex's watch

- [x] 6.1 The Rex profile (`crates/flume/src/profiles/terminal/rex/mod.rs`) builds `watch`, as decision 5 gives:
  - one bounded `process` read first: gone, an exit with its code, or `Lost` naming the bound;
  - `Lost`, naming it, for a record whose socket is no local path, with no Rex command run;
  - else one `rex --autostart=false -S unix://<socket> --timeout 10s wait <block> -s <session> --json` child, in its own process group with the caller's `REX_*` stripped, read by one thread and killed at drop;
  - the module's doc comment says it keeps no watch over the host.

  The unit test `a_rex_watch_on_another_machines_server_is_out_of_reach` holds its scenario. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib profiles::terminal::rex`.
- [x] 6.2 The tools tests `rexs_watch_hears_its_blocks_exit_code`, `rexs_watch_on_an_exited_block_hears_its_code_at_once` and `rexs_watch_is_out_of_reach_while_its_server_does_not_answer` in `crates/flume/tests/profiles/tools/terminal_rex.rs` hold the terminal-profiles scenarios against Rex 1.0.1. They check `rex wait`'s payload, its status 3 and its ending with no payload. The Rex harness of the terminal seam's scenarios ends an agent's program in its block. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --features tools --test tools terminal_rex::rexs_watch`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --features tools --test tools terminal_rex::the_rex_profile_passes_the_terminal_scenarios`.
- [x] 6.3 `WaitWatch` in `crates/flume/src/profiles/terminal/rex/watch.rs` reaps its `rex wait` under a lock its drop takes too, and its drop kills the wait's group only while the wait is unreaped, so it never signals a group id the system gave another process. The unit test `a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped` holds the terminal-profiles scenario "A watch dropped after its wait ended". Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib profiles::terminal::rex`.

## 7. The printed command's lease

- [x] 7.1 `flume ack leased -- <command> [<argument>...]` in `crates/flume/src/commands`, as decision 6 gives:
  - refused before anything runs where the secret is not its start's;
  - the lease written as `printed/<identity>.lease` in the place's own folder, by a rename;
  - one child;
  - a renewal each 20 seconds for 60, the period a parameter of the function;
  - `{"ended": code}` at the child's exit, then a settle asked of flume host, then exit with the code.

  The end-to-end tests `a_leased_command_holds_and_ends_its_lease` and `a_leased_command_with_another_secret_runs_nothing` in `crates/flume/tests/commands.rs`, and the unit test `a_lease_is_renewed_while_its_command_runs`, hold the command-line delta. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test commands a_leased_command`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib a_lease_is_renewed_while_its_command_runs`.
- [x] 7.2 The printed profile (`crates/flume/src/profiles/terminal/printed/mod.rs`) builds `watch`, as decision 6 gives:
  - it is built in `crates/flume/src/profiles.rs` with flume's binary, the host's launcher;
  - each line it prints, a run's among them, leads with `<flume> ack leased --` before the hold's and the launcher's words;
  - the watch reads the lease at each `heard`, gone where the identity was never printed, and its timer thread wakes at `until`;
  - the module's doc comment says how it hears an exit.

  The profile tests `the_printed_command_prints_the_launchers_line` and `the_printed_commands_watch_reads_its_lease` in `crates/flume/tests/profiles/terminal_printed.rs` hold the terminal-profiles scenarios, and the printed harness of the terminal seam's scenarios ends an agent by writing its lease ended. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test profiles terminal_printed`.
- [x] 7.3 `hold_lease` in `crates/flume/src/profiles/terminal/printed/mod.rs` catches SIGINT and SIGQUIT while its child runs and drops each, the child's exec giving each back its default, and gives back the actions it had after; a command that cannot be run ends the lease with 127. The end-to-end test `a_leased_command_holds_its_lease_through_an_interrupt` in `crates/flume/tests/commands.rs` and the unit test `a_lease_whose_command_cannot_run_ends_at_once` hold the command-line scenarios "An interrupt to the agent's turn" and "A command that cannot be run" (design 6). The module doc of `crates/flume/tests/profiles/terminal_printed.rs` names the watch reading the lease. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test commands a_leased_command`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib profiles::terminal::printed`.
- [x] 7.4 `plugins/claude/tests/hooks.sh` runs each printed start whose agent's exit it checks under `flume ack leased`, as the printed line runs it, and ends the lease's command where the agent's session ends, so the stop settles the place on to review and the spent start under carry-1 is read spent and carried. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- moon run plugin-claude:test`.
- [x] 7.5 The Claude Code hook tests under `crates/flume/tests/profiles/` run each printed start whose agent's exit they check under its lease, as the printed line runs it: `hold_lease` and `end_lease` in `hooks.rs` write the start's lease renewed where its session starts and ended where its session ends, as `flume ack leased` writes it, and `hooks_claude.rs` takes them, so the stop settles the place on to review and the spent start under carry-1 is read spent and carried (`an-agent-lives-until-its-machine-sends-its-exit`). `until_it_holds` in `hooks_claude.rs` waits at most the bound its caller gives, so a status that never holds fails its test in seconds. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test profiles hooks`.

## 8. flume host

- [x] 8.1 `crates/flume/src/resident.rs` hears exits, as decision 7 gives:
  - `core.on_exit` is called before the first settle, with a wake that notifies an `exits` `Notify`, which settles with no gather;
  - `core.arm_live` runs before the first settle;
  - a stop ends every watch with the engine;
  - the `Driven` fake gains `exit()`.

  The unit tests `flume_host_arms_each_live_start_before_its_first_settle` and `an_exit_heard_settles_within_a_second` hold the settling delta's scenarios, and `it_settles_at_once_and_then_each_minute_with_nothing_heard` and `a_change_heard_settles_and_moves_the_backstop` pass as they are. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib resident`.
- [x] 8.2 `run()` in `crates/flume/src/resident.rs` ends a merge-queue change's gather at an exit heard, so the exit settles within a second whatever flume host last heard of its merge queue, and the unit test `an_exit_heard_while_a_change_gathers_settles_within_a_second` holds the settling scenario "An exit heard while a change gathers" (design 7). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib resident`.
- [x] 8.3 `a_watch_over_a_scratch_repository` in `crates/flume/tests/commands.rs` counts the merge queue's steps, and begins the caller's watch, only once the test's flume host says it settled the submitted place by itself, at the code agent's exit that its watch heard (`until_flume_host_settled`, over `FlumeHost::said` in `crates/flume/tests/common/flume_host.rs`). So flume host's own step of `main` at that exit is never counted as the watch's, and its watch never stands in status for the caller's (`an-agent-lives-until-its-machine-sends-its-exit`). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test commands a_watch_over_a_scratch_repository`.
- [x] 8.4 `crates/flume/src/resident.rs`, merged with `bolt/flume-follows-each-agent-by-one-observation` at `d30f80e28`, whose watch settles each pending place in its own task, keeps both sides of `Settles`: `on_exit`, `arm_live` and `end_watches` beside the base's `moved`. `run()` ends the gather after a moved follow at an exit heard, as it ends a merge-queue change's, so the exit settles within a second whatever the resident last heard, and the unit test `an_exit_heard_while_a_moved_follow_gathers_settles_within_a_second` holds the settling scenario "An exit heard while a moved follow gathers" (design 7). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib resident`.
- [x] 8.5 The settle of a place that flume host's watch begins in the place's own task (`Watch::begin` in `crates/flume/src/resident.rs`) says `settled <place> in its own task` once it ran and ended, since the merged watch says only that it began each. `until_flume_host_settled` in `crates/flume/tests/commands.rs` waits for one more such line of the submitted place than flume host said before the code agent's exit, so `a_watch_over_a_scratch_repository` counts the merge queue's steps only once flume host's own settle at that exit, and its steps of `main`, ended (`an-agent-lives-until-its-machine-sends-its-exit`). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test commands a_watch_over_a_scratch_repository`.
- [x] 8.6 `a_watch_over_a_scratch_repository` in `crates/flume/tests/commands.rs` runs no `flume settle` of the place of its own while flume host's settle at the code agent's exit runs, since flume host passes over a place whose settle another command runs (settling's "flume host settles each pending place in its own task"). `until_flume_host_settled` waits, reading only what flume host says and what its settle leaves, until flume host says one more `settled <place> in its own task` than before the exit and the holding queue records `submit fix/one`, the place's state moved on by that settle; only then does the test count the merge queue's steps and begin the caller's watch (`an-agent-lives-until-its-machine-sends-its-exit`). flume host says nothing more. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test commands a_watch_over_a_scratch_repository`.

## 9. The site and the specs

- [x] 9.1 The site's pages say how flume hears an agent's exit and give `ack leased`:
  - `site/src/content/docs/guides/places-and-herdr.mdx`: "It ended", and the watch of herdr and Rex;
  - `site/src/content/docs/guides/claude-code.mdx`: the SessionEnd row, which flume reads nothing of, and `stopped`;
  - `site/src/content/docs/reference/state.md`: a start's `named` and `observed`, and no `live`;
  - `site/src/content/docs/reference/commands.md`: `flume ack leased`.

  Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- moon run site:build`.
- [x] 9.2 The deltas of `agent-observation`, `seam-contracts`, `terminal-profiles`, `terminal-readings`, `settling`, `held-state`, `command-line`, `seam-fakes`, `place-status`, `agent-profile` and `agent-programs` validate and would archive, each requirement within OpenSpec's bound. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- moon run root:changes`.
