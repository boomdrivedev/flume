# Verify: every-flume-command-reaches-the-store-through-flume-host

Verified on `change/every-flume-command-reaches-the-store-through-flume-host` at `330af3b1`, against its base `main`.

**Verdict: not archived.** One task of the whole checks fails, `conformance:test`. The change goes back to its code stage.

## The whole checks

`sluice exec main`, run once: **failed** (exit 1). Of 38 tasks, 37 passed and 1 failed: `conformance:test`. sluice ran `flume:format`, `flume:lint` and `flume:test` again, since it had no result recorded for their replays, and they passed. It recorded 35 results under their keys for `330af3b`.

### `conformance:test`: a tool is named outside a profile

`no_tool_is_named_outside_a_profile` in `crates/flume-conformance/tests/no_tool.rs` fails:

```
thread 'no_tool_is_named_outside_a_profile' panicked at crates/flume-conformance/tests/no_tool.rs:10:5:
a tool is named outside a profile (core.1):
…/crates/flume-conformance/../flume/src/resident.rs:59: sluice
```

Line 59 of `crates/flume/src/resident.rs` is in the doc comment of `resident::core`, which commit `6fb821f6` added:

```rust
/// every client's subscription, as sluice host says its worker's panic.
```

`resident.rs` is not a profile, so it names no tool, its comments included. The comment must say this without naming sluice.

### The sandbox

sluice's sandbox refused 22 writes by bun under `~/Library/Caches/bun/`. No task failed on them: `site:install`, `site:build` and `plugin-claude:test` passed.

### What passed

- Every format and lint task, and `conformance:coverage`.
- The tests of `events`, `host-socket`, `seams`, `core` and `fakes`, and `conformance:test`'s other tests.
- `flume:test`: 427 unit tests of the library, and every test binary through `telemetry`. Among them are `commands` (19), `command_line`, `profiles` (222, with `drive_livestore` and `hooks_claude`) and `telemetry` (6).
- `flume:tools`: 152 passed, 0 failed. Among them are the walkthroughs under Rex and herdr, and `a_fixs_store_agrees_with_status_as_it_lands`.
- `plugin-claude:test`: "the plugin's hooks pass", and 22 bun tests.
- The tasks of `plugin-herdr`, `nix`, `site` and `root`.

## OpenSpec

- `openspec instructions apply --change every-flume-command-reaches-the-store-through-flume-host --json`: `state: all_done`. All 21 tasks are ticked, 1.1 to 7.1.
- `openspec validate every-flume-command-reaches-the-store-through-flume-host --strict`: "Change 'every-flume-command-reaches-the-store-through-flume-host' is valid".

## The specs against the work

Each requirement and scenario of the delta specs has its code, and the test that the scenario names passed in the whole checks.

| Spec | Requirement / scenario | Where it is met | Test |
|---|---|---|---|
| command-line | store asks flume host: Asked through the resident | `served::store_at` asks `Ask::Read` | `commands::store_asks_flume_host`: passed |
| command-line | store asks flume host: No flume host | `flume store` builds no core | `commands::store_with_no_flume_host_is_refused`: passed |
| command-line | flume host answers a read ask: A read | `Ask::Read` answered by the lead after its run | `served::tests::a_read_gives_the_stores_document`: passed |
| command-line | flume host answers a read ask: A store that is not open | the store's refusal names `stores/flume_local`, and status answers | `commands::a_store_ask_names_a_store_another_holds`: passed |
| command-line | A command reaches flume host before it acts: A launch with no flume host | `commands::run_built` runs `served::reach` before each build, `flume host` excepted | `commands::a_launch_with_no_flume_host_is_refused_before_it_acts`: passed |
| command-line | A hook that finds no flume host acts on nothing: A stop with no flume host | the hook arm says the first refused reach once on stderr and exits 0 | `hooks_claude::with_no_flume_host_the_stop_leaves_no_process`: passed |
| command-line | A client that closes after its hello asked nothing: A reach | `served` returns quietly where no line follows the hello | `served::tests::a_reach_is_said_nothing_of`: passed |
| command-line | flume host says a panic in its core and goes on: A settle that panics | `resident::core` over `Tasks::core` | `resident::tests::a_panic_in_the_core_is_said_and_the_watch_goes_on`: passed |
| command-line | REMOVED: flume host answers a store ask | `Ask::Store` is gone, `PROTOCOL` is 2 | — |
| drive-store-profile | A drive's store is a folder of the host's state directory: The store's folder | `profiles::drive_store` over `Opening::new(state, "flume", "local", schema())` | `drive_livestore::a_drives_store_is_a_folder_with_no_backend`: passed |
| drive-store-profile | The store keeps its events across an opening: Opened again | weir-resident keeps `client-id` in the folder | `drive_livestore::a_store_opened_again_keeps_its_places_and_its_client_id`: passed |
| drive-store-profile | One leader at a time: A second leader | weir-resident refuses the second opening | `drive_livestore::a_second_leader_is_refused`: passed |
| drive-store-profile | The store's task is flume host's: The token ends the task | the store opens on the tracker of the `Tasks` given, under a child token | `drive_livestore::the_store_ends_with_its_token_and_lets_its_lock_go`: passed |
| drive-stores | flume host alone leads the store: No flume host | no process but flume host opens the store | `commands::store_with_no_flume_host_is_refused`: passed |
| drive-stores | at each change it learns of: A launch heard by flume host | the lead runs at start, after each settle, at each state event and at each `read` | `commands::store_asks_flume_host`: passed |
| drive-stores | at each change it learns of: A refused commit | the lead's unit tests over the fake drive store | `resident::tests::it_brings_the_store_into_line_at_start_and_after_each_settle`: passed |

The site's `reference/commands.md` and `reference/state.md` say what task 7.1 names.

The design names its one departure from an accepted claim: on a bare install, a command refuses, where `the-service-manager-starts-each-resident@d0e66e466414` has the first command start the resident. The proposed `each-command-of-flume-asks-flume-host@367267c1b6f8` holds the planner's answer of 2026-12-02 that it refuses. It waits on the person's accept in Boom.

The code meets each requirement as written. The work falls short on one thing: the doc comment at `crates/flume/src/resident.rs:59` names sluice outside a profile, which fails `conformance:test` (core.1).
