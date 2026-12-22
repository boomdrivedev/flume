# Tasks

Each task names the narrowest check that shows it done, run as written. Where a check runs a test of the `flume` crate's `tools` target, `CARGO_TARGET_DIR` is `target/tools`, as `flume:tools` gives it. The verify stage runs the repository's whole checks once.

## 1. The seams and the fakes

- [x] 1.1 `Exit` in `crates/flume-seams/src/held.rs` gains `Rebooted`, serialized `rebooted`, which `Exit::words` gives as "exited, the host rebooted". The unit test `an_observation_round_trips` writes and reads an observation exited with it, and holds the seam-contracts scenario "An exit by a reboot round trips" (design 3). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-seams an_observation_round_trips`.
- [x] 1.2 `Host` in `crates/flume-seams/src/host.rs` gains `booted_at`, the time of the host's last boot by its clock, `None` by default, its doc comment citing `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`. `FakeHost` in `crates/flume-fakes/src/host.rs` gives none until a test calls `reboot`, which moves its clock on a second and gives that time as the boot, leaving the fake terminal's agents as they stand. The test `the_fake_host_reboots` in `crates/flume-fakes/tests/fakes.rs` holds the seam-fakes scenario (design 3). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-fakes --test fakes the_fake_host_reboots`.
- [x] 1.3 `RealHost` in `crates/flume/src/host/mod.rs` builds `booted_at`, read once and kept, as decision 3 gives:
  - on macOS, `sysctl` `kern.boottime` through `libc`;
  - on Linux, `btime` of `/proc/stat`, as `host::process` reads it;
  - `None` where neither reads.

  The unit test `the_real_host_booted_before_this_process_started`, beside `the_real_host_names_its_own_executable`, holds the seam-contracts scenario "The real host's boot". Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib the_real_host_booted_before_this_process_started`.

## 2. The reboot in the observation

- [x] 2.1 `Engine::life` in `crates/flume-core/src/observe.rs` observes a start exited, `Exit::Rebooted`, where its `started_at` is before the host's `booted_at`. The check comes after the opening, `named` and a recorded exit, and before the watch, and no watch is armed and no terminal asked for such a start. The module's doc comment says so. The unit tests `observe_a_start_begun_before_the_hosts_boot_as_exited_by_the_reboot` and `observe_a_start_begun_after_the_hosts_boot_by_its_watch` hold it, the second the agent-observation scenario "A start begun after the boot" (design 3). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-core --lib observe`.
- [x] 2.2 `crates/flume-conformance/src/engine/observations.rs` holds the engine scenario `observations: a start begun before the host's reboot is exited whatever its terminal answers`, citing the statement's clauses it holds as the suite's other scenarios cite them, 77 among them, and the fake core passes it (design 8). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 3. The host's start in the core

- [x] 3.1 `Engine::on_host_start` in `crates/flume-core/src/observe.rs` takes the place of `arm_live` and answers `HostStarted`, its counts observed, closed and unknown, as decision 1 gives:
  - it observes every start whose record holds no exit, in every place not tidied, at `Look::Life`, arming each living one's watch;
  - it closes each start observed exited through `close_exited`, which holds the place's settle lock, writes its observations, takes each such start's close through `close_step` until it changes nothing, writes them again and ends the holds of the starts whose exit is written, and takes no other step of the place;
  - it writes each place's unknown observation through `record`;
  - it runs `start_waiting` once.

  `close_step(id, index)` in `crates/flume-core/src/settle.rs` is the one step by a stage's state: `deliver` for starting and started, `begun_after` for never begun, `read_end` for begun, stuck and lost, and `close_session` for ended short. `step` in `settle.rs` and `step_session` in `crates/flume-core/src/chart.rs` call it for those states, `found_work` still before it for ended short. The same task carries the change through every caller of `arm_live` in the workspace. `Settles::arm_live` in `crates/flume/src/resident.rs` becomes `Settles::on_host_start`, which calls it and answers the counts. The unit tests `the_host_start_closes_each_exited_start_and_starts_what_waits` and `the_host_start_waits_on_no_merge_queue` hold the settling scenarios "The host start frees room for what waits" and "The host start waits on no merge queue". Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-core --lib the_host_start_`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo check --workspace --all-targets --all-features`.
- [x] 3.2 `crates/flume-conformance/src/engine/restart.rs` holds the engine scenario `restart: a start starting when flume host stopped, its agent gone when it comes back, closes never begun and frees its room at the host's start`, the held-state scenario "A start starting when its host stopped". In it, the rebuilt core runs `on_host_start` alone, with no settle and no stop, and the scenario cites 77 and 70 (design 8). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 4. flume host's start

- [x] 4.1 `crates/flume/src/resident.rs` starts as decision 2 gives:
  - `begin(settles, say)` makes the `exits` `Notify`, gives every watch its wake, awaits `on_host_start`, says its counts in one line, and answers `exits`;
  - `run` takes `exits` and arms nothing;
  - `serves` runs `begin` after the socket's server starts, and before `claim_at_start`, the socket to the cloud with its follows' keeper, the checkouts' keeper and `run`;
  - `Driven` and `Counted` log `on_host_start` beside each hold and each settle;
  - the module's and `serves`' doc comments say the order.

  The unit test `flume_host_observes_every_live_start_before_it_watches` takes the place of `flume_host_arms_each_live_start_before_its_first_settle` and holds the settling scenario "A restart after a reboot". The resident's other unit tests pass, each calling `begin` before `run`. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib resident`.

## 5. herdr's open keeps the agent's process

- [x] 5.1 The herdr profile (`crates/flume/src/profiles/terminal/herdr/mod.rs`) keeps the agent's process at its open, as decision 4 gives:
  - `runs_now` and `runs` answer the id of the process that runs the program;
  - `open` keeps it as `pid`, and its start time from `host::process::started` as `started`, in `Kept` before it answers `Opened`, and keeps neither where the start time does not read;
  - `watch_of` is unchanged where `Kept` holds both, and where it holds neither it is the pane's watch, reading and keeping no process;
  - the module's doc comment says the open keeps the process, and the watch takes no other.

  The profile's unit tests pass. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --lib profiles::terminal::herdr`.
- [x] 5.2 The tools tests `herdrs_open_keeps_its_agents_process` and `herdrs_watch_never_takes_a_process_its_open_did_not_keep` in `crates/flume/tests/profiles/tools/terminal_herdr.rs` hold the terminal-profiles scenarios against the pinned herdr, and `herdrs_watch_hears_its_agents_exit` passes as it is. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --features tools --test tools terminal_herdr::herdrs_open_keeps_its_agents_process`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --features tools --test tools terminal_herdr::herdrs_watch`.

## 6. A bare agent in a never-begun start's pane

- [x] 6.1 `close_step`'s never-begun step in `crates/flume-core/src/settle.rs`, which the settle's step, the session step in `crates/flume-core/src/chart.rs` and `close_exited` take, runs `begun_after` and then `brought_back`, as decision 5 gives. Where the start's observation is exited and its terminal reads something standing under its identity, `brought_back` acts on it:
  - for a stage that is not a conversation, it ends that agent once quiet through `end_foreign`;
  - for a conversation's stage, it writes `left_in_pane` on the stage's end once, and sends and ends nothing.

  `crates/flume-conformance/src/engine/restart.rs` holds the engine scenarios `restart: after a reboot a starting code start whose pane came back bare closes never begun at the host's start, and its bare agent is ended once quiet` and `restart: a bare agent in a never-begun code stage's pane is ended once quiet and never sent its prompt`, each citing 31 and 77. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 6.2 `RoomWait` in `crates/flume-seams/src/held.rs` gains `left`, the start whose pane holds an agent left there, left out of the JSON while none. The unit test `a_wait_beside_a_left_agent_round_trips` in `crates/flume-seams/src/round_trip.rs` holds it. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-seams a_wait_beside_a_left_agent_round_trips`.
- [x] 6.3 The changes of decision 5 for a conversation's never-begun stage whose end says `left_in_pane`:
  - `left_agent` in `crates/flume-core/src/observe.rs` takes that stage as it takes a lost one, so status gives its agent and a stop ends it;
  - a retry of it in `crates/flume-core/src/acts.rs` is taken, carries no conversation, answers that the stage waits for the agent left in its pane, and names that start in its room wait's `left`;
  - `session_again` in `crates/flume-core/src/live.rs` holds the wait with `LEFT_STANDS` while the terminal reads that agent standing.

  `crates/flume-conformance/src/engine/restart.rs` holds the engine scenario `restart: a bare agent in a never-begun talk's pane is left for a person, a retry waits while it stands, and a stop ends it`, citing 31, 49, 51 and 77. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 6.4 `crates/flume-conformance/src/engine/observations.rs` holds the engine scenarios `observations: a never-begun start whose exit is heard never goes on as begun` and `observations: a lost stage observes its own agent, never the bare one in its pane`, each citing the clauses it holds (design 7). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

- [x] 6.5 A retry in `crates/flume-core/src/acts.rs` ends what stands in the pane of its stage's last start before it opens the next one, as decision 6 gives: through `end_left_behind`, run after `working` and beside `end_each_agent`, for a stage that is not a conversation whose last start is exited, lost or never begun, while its terminal reads something standing under that start's identity; unforced, once quiet, and refused naming it otherwise; forced, at once. `retry`'s doc comment says so. `crates/flume-conformance/src/engine/restart.rs` holds the engine scenario `restart: an agent the terminal restores in a code stage's pane after its own restart is not the stage's, and a retry ends it before the next start`, the held-state scenario "A process the terminal restored after its own restart", citing 31 and 77. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

- [x] 6.6 The terminal seam says whether it holds its agents, as decision 6 gives: `Terminal::holds_agents` in `crates/flume-seams/src/terminal.rs`, true by default, false in the printed profile, and scripted false by `FakeTerminal::holds_nothing`. The unit test `a_terminal_that_keeps_the_seams_default_holds_its_agents`, the fake's test `the_fake_terminal_scripts_that_it_holds_no_agent` and the profile test `the_printed_command_holds_no_agent` hold the seam-contracts and seam-fakes scenarios. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-seams a_terminal_that_keeps_the_seams_default_holds_its_agents`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-fakes --test fakes the_fake_terminal_scripts_that_it_holds_no_agent`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test profiles the_printed_command`.
- [x] 6.7 Every read in `crates/flume-core/src` of what stands under a start's identity goes through `Engine::stands`, so a retry or an answer under the printed command is neither refused nor held for an exited start. The engine scenario `restart: under a terminal that holds no agent, an exited start leaves nothing in its pane, and an unforced retry opens the next start` in `crates/flume-conformance/src/engine/restart.rs`, citing 31, 49 and 77, and the test `a_members_answer_moves_a_stop_short_through_flume_host` hold it. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume --test commands a_members_answer_moves_a_stop_short_through_flume_host`.
- [x] 6.8 Each retry of a conversation before its next start is made waits while the agent left in its pane stands, as decision 6 gives, through `left_beside` and `carries_lost` in `crates/flume-core/src/acts.rs`, each with its own doc comment, and `retry`'s doc comment keeps the let-go conversation beside the lost one it refers to. The engine scenario `restart: every retry of a talk beside the agent left in its pane waits while it stands, a second and one after a hold among them, never begun or lost`, citing 31, 49 and 77, holds it. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`, then `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo check --workspace --all-targets --all-features`.

## 7. What is pending

- [x] 7.1 The doc comment of `Pending::Runs` in `crates/flume-core/src/pending.rs` cites `a-settle-reads-only-the-places-where-something-is-pending`: a start that holds room, in any state, makes its place pending whatever the place waits on. The unit test `a_start_that_holds_room_is_pending_whatever_its_place_waits_on` holds the settling scenario "A never-begun start whose agent still runs" (design 7). Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- cargo test -p flume-core --lib a_start_that_holds_room_is_pending_whatever_its_place_waits_on`.

## 8. The site and the specs

- [x] 8.1 The site's pages say how flume host starts and what a reboot ends:
  - `site/src/content/docs/reference/state.md`: an observation's exit `rebooted`;
  - `site/src/content/docs/guides/places-and-herdr.mdx`: flume host observing every live start at its start, waiting on no merge queue; a reboot ending every start begun before it; herdr's open keeping the agent's process; a bare agent in a never-begun start's pane ended once quiet or left in a conversation's; and a retry ending what its stage's last start left in its pane, herdr's restore among it.

  Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- moon run site:build`.
- [x] 8.2 The deltas of `agent-observation`, `settling`, `held-state`, `terminal-profiles`, `seam-contracts` and `seam-fakes` validate and would archive, each requirement within OpenSpec's bound. Check: `sluice exec bolt/flume-follows-each-agent-by-one-observation -- moon run root:changes`.
