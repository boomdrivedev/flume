# Verify: every-flume-command-reaches-the-store-through-flume-host

Verified on `change/every-flume-command-reaches-the-store-through-flume-host` at `e29ccddc`, against its base `main` at `93efe5b4`, which the branch holds.

**Verdict: archived.** The whole checks pass, OpenSpec reads every task done and the change valid, and the work meets each requirement and scenario of the delta specs.

## The whole checks

`sluice exec main`, run once: **passed** (exit 0). sluice ran the checks that the worktree's changes affect since `93efe5b` on main. 37 tasks passed (21 replayed from the cache), and none failed. sluice recorded 16 results under their keys for `e29ccdd`.

- Every format and lint task, `conformance:coverage`, and `conformance:test`, which includes `the_engine_passes_its_scenarios` and `no_tool_is_named_outside_a_profile` (core.1).
- The tests of `events`, `host-socket`, `seams` (139), `core` (91) and `fakes` (70).
- `flume:test`: 429 unit tests of the library, `commands` (19), `command_line`, `profiles` (222, which includes `drive_livestore` and `hooks_claude`) and `telemetry` (6).
- `flume:tools`: 152 tests, 0 failed, which includes `s93_a_question_for_easts_ops_is_answered_once_by_its_woken_run` and `a_fixs_store_agrees_with_status_as_it_lands`.
- `plugin-claude:test`, and the tasks of `plugin-herdr`, `nix`, `site` and `root`.

## OpenSpec

- `openspec instructions apply --change every-flume-command-reaches-the-store-through-flume-host --json`: `state: all_done`. All 27 tasks are ticked, 1.1 to 7.1.
- `openspec validate every-flume-command-reaches-the-store-through-flume-host --strict`: "Change 'every-flume-command-reaches-the-store-through-flume-host' is valid".

## The previous verify's findings

The previous verify, at `9ab9149b`, found s93 failing and three findings of the round 2 review. The code stage took them as tasks 2.3, 3.4, 4.2, 5.9 and 6.4. Each one holds at `e29ccddc`.

- **s93** (task 6.4). `settle_start_claims` in `crates/flume-core/src/batch.rs` lets go a start's claim that no longer stands, recording nothing, where the run's inbox handed its delivery meanwhile (`end-delivery`; 43, 75, C.7). The engine's new role-waking scenario over the fakes holds the order, and s93 passed under the pinned tools in this run.
- **The temporary folder** (task 5.9). `Host::with_no_flume_host` takes the kit's state folder for flume host's socket, and `store_with_no_flume_host_is_refused` and `a_launch_with_no_flume_host_is_refused_before_it_acts` run their commands on the kit's blocking pool. Neither test calls `user_scratch()`.
- **The client id** (task 2.3). The requirement "The store keeps its events across an opening" holds the places alone, and its test `a_store_opened_again_keeps_its_places` reads no client id. weir-resident tests the client id itself.
- **The panic tests** (tasks 3.4 and 4.2). `a_panic_in_the_lead_is_said_and_the_lead_goes_on` (`crates/flume/src/resident.rs`) and `a_panic_in_a_status_read_is_answered_with_a_refusal` (`crates/flume/src/served.rs`) passed.

## The specs against the work

| Spec | Requirement / scenario | Where it is met | Test |
|---|---|---|---|
| command-line | store asks flume host: Asked through the resident | `served::store_at` asks `Ask::Read` | `commands::store_asks_flume_host`: passed |
| command-line | store asks flume host: No flume host | `flume store` builds no core | `commands::store_with_no_flume_host_is_refused`: passed |
| command-line | flume host answers a read ask: A read | the lead answers `Ask::Read` after its run | `served::tests::a_read_gives_the_stores_document`: passed |
| command-line | flume host answers a read ask: A store that is not open | the store's refusal names `stores/flume_local`, and status answers | `commands::a_store_ask_names_a_store_another_holds`: passed |
| command-line | A command reaches flume host before it acts: A launch with no flume host | `commands::run_built` runs `served::reach` before each build, except for `flume host` | `commands::a_launch_with_no_flume_host_is_refused_before_it_acts`: passed; `command_line::a_command_that_does_not_reach_flume_host_acts_on_nothing`: passed |
| command-line | A hook that finds no flume host acts on nothing: A stop with no flume host | the hook arm writes the first refused reach once on stderr and exits 0 | `hooks_claude::with_no_flume_host_the_stop_leaves_no_process`: passed |
| command-line | A client that closes after its hello asked nothing: A reach | `served` returns quietly where no line follows the hello | `served::tests::a_reach_is_said_nothing_of`: passed |
| command-line | flume host says a panic in its core and goes on: A settle that panics | `resident::core` over `Tasks::core`, on the watch's, the lead's and the socket's paths | `resident::tests::a_panic_in_the_core_is_said_and_the_watch_goes_on`, `a_panic_in_the_lead_is_said_and_the_lead_goes_on`, `served::tests::a_panic_in_a_status_read_is_answered_with_a_refusal`: passed |
| command-line | REMOVED: flume host answers a store ask | `Ask::Store` is gone, `PROTOCOL` is 2 | — |
| drive-store-profile | A drive's store is a folder of the host's state directory: The store's folder | `profiles::drive_store` over `Opening::new(state, "flume", "local", schema())` | `drive_livestore::a_drives_store_is_a_folder_with_no_backend`: passed |
| drive-store-profile | The store keeps its events across an opening: Opened again | weir-resident keeps the folder's events | `drive_livestore::a_store_opened_again_keeps_its_places`: passed |
| drive-store-profile | One leader at a time: A second leader | weir-resident refuses the second opening | `drive_livestore::a_second_leader_is_refused`: passed |
| drive-store-profile | The store's task is flume host's: The token ends the task | the store opens on the tracker of the `Tasks` it is given, under a child token | `drive_livestore::the_store_ends_with_its_token_and_lets_its_lock_go`: passed |
| drive-stores | flume host alone leads the store: No flume host | no process but flume host opens the store | `commands::store_with_no_flume_host_is_refused`: passed |
| drive-stores | at each change it learns of: A launch heard by flume host | the lead runs at start, after each settle, at each state event and at each `read` | `commands::store_asks_flume_host`: passed |
| drive-stores | at each change it learns of: A refused commit | the lead's unit tests over the fake drive store | `resident::tests::it_brings_the_store_into_line_at_start_and_after_each_settle`: passed |

## The claim that waits

The design names its one departure from an accepted claim. On a bare install, a command refuses, where `the-service-manager-starts-each-resident@d0e66e466414` has the first command start the resident. The claim `each-command-of-flume-asks-flume-host@367267c1b6f8` holds the planner's answer of 2026-12-02 that the command refuses. Boom shows it proposed, with no version accepted. It waits for the person to accept it in Boom.
