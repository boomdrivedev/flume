# Verify: every-flume-command-reaches-the-store-through-flume-host

Verified on `change/every-flume-command-reaches-the-store-through-flume-host` at `9ab9149b`, against its base `main`.

**Verdict: not archived.** One test of the whole checks fails, in `flume:tools`. The round 2 review also finds three things that the work must still do. The change goes back to its code stage.

## The whole checks

`sluice exec main`, run once: **failed** (exit 1). Of 38 tasks, 37 passed (27 from the cache) and 1 failed: `flume:tools`. sluice recorded 10 results under their keys for `9ab9149`.

### `flume:tools`: s93's deliveries

`flume:tools` ran 152 tests. 151 passed and 1 failed: `walkthroughs::s93_a_question_for_easts_ops_is_answered_once_by_its_woken_run`.

```
thread 'walkthroughs::s93_a_question_for_easts_ops_is_answered_once_by_its_woken_run' panicked at crates/flume/tests/profiles/tools/walkthroughs.rs:799:5:
the stop-short's deliveries: {"acted":{"act":"retry", … "deliveries":[{"recipient":"east/ops","at":1796273416,"by":"inbox"},{"recipient":"east/ops","at":1796273417,"by":"notice"}], …
```

The assertion is `handed_with_one_notice` (`walkthroughs.rs:629-647`). It requires a notice to east/ops to come no later than every other delivery to east/ops. Here the inbox delivered the stop-short at `…416`, and the notice came one second later at `…417`. The answer itself was right: `retry`, the words of east/ops and the key `stage/construct/1/ended-short`, and it reached a session.

The change touches one line of `walkthroughs.rs`. s93 passed in the previous verify, at `330af3b1`, which ran 152 tools tests with 0 failures. Per this stage's rule the checks ran once, so this report cannot say whether the order is a race or comes from the change.

### The sandbox

sluice's sandbox refused name lookups by curl and ssh, and a write to `~/.zsh_history` by zsh, plus 8 more. None of the failures above comes from these.

### What passed

- Every format and lint task, `conformance:coverage`, and `conformance:test`, which includes `no_tool_is_named_outside_a_profile` (core.1). Task 3.3 fixed the previous verify's finding.
- The tests of `events`, `host-socket`, `seams`, `core` and `fakes`.
- `flume:test`: 427 unit tests of the library, `commands` (19), `command_line`, `profiles` (222, which includes `drive_livestore` and `hooks_claude`) and `telemetry` (6).
- `flume:tools`: every test but s93, which includes `a_fixs_store_agrees_with_status_as_it_lands`.
- `plugin-claude:test`, and the tasks of `plugin-herdr`, `nix`, `site` and `root`.

## OpenSpec

- `openspec instructions apply --change every-flume-command-reaches-the-store-through-flume-host --json`: `state: all_done`. All 22 tasks are ticked, 1.1 to 7.1, which includes 3.3.
- `openspec validate every-flume-command-reaches-the-store-through-flume-host --strict`: "Change 'every-flume-command-reaches-the-store-through-flume-host' is valid".

## The specs against the work

Each requirement and scenario of the delta specs has its code, and each test that a scenario names passed in this run. The exception is the client-id clause, below.

| Spec | Requirement / scenario | Where it is met | Test |
|---|---|---|---|
| command-line | store asks flume host: Asked through the resident | `served::store_at` asks `Ask::Read` | `commands::store_asks_flume_host`: passed |
| command-line | store asks flume host: No flume host | `flume store` builds no core | `commands::store_with_no_flume_host_is_refused`: passed |
| command-line | flume host answers a read ask: A read | the lead answers `Ask::Read` after its run | `served::tests::a_read_gives_the_stores_document`: passed |
| command-line | flume host answers a read ask: A store that is not open | the store's refusal names `stores/flume_local`, and status answers | `commands::a_store_ask_names_a_store_another_holds`: passed |
| command-line | A command reaches flume host before it acts: A launch with no flume host | `commands::run_built` runs `served::reach` before each build, except for `flume host` | `commands::a_launch_with_no_flume_host_is_refused_before_it_acts`: passed; `command_line::a_command_that_does_not_reach_flume_host_acts_on_nothing`: passed |
| command-line | A hook that finds no flume host acts on nothing: A stop with no flume host | the hook arm writes the first refused reach once on stderr and exits 0 | `hooks_claude::with_no_flume_host_the_stop_leaves_no_process`: passed |
| command-line | A client that closes after its hello asked nothing: A reach | `served` returns quietly where no line follows the hello | `served::tests::a_reach_is_said_nothing_of`: passed |
| command-line | flume host says a panic in its core and goes on: A settle that panics | `resident::core` over `Tasks::core` | `resident::tests::a_panic_in_the_core_is_said_and_the_watch_goes_on`: passed |
| command-line | REMOVED: flume host answers a store ask | `Ask::Store` is gone, `PROTOCOL` is 2 | — |
| drive-store-profile | A drive's store is a folder of the host's state directory: The store's folder | `profiles::drive_store` over `Opening::new(state, "flume", "local", schema())` | `drive_livestore::a_drives_store_is_a_folder_with_no_backend`: passed |
| drive-store-profile | The store keeps its events across an opening: Opened again | weir-resident keeps the folder's events | `drive_livestore::a_store_opened_again_keeps_its_places_and_its_client_id`: passed, but see finding 2 |
| drive-store-profile | One leader at a time: A second leader | weir-resident refuses the second opening | `drive_livestore::a_second_leader_is_refused`: passed |
| drive-store-profile | The store's task is flume host's: The token ends the task | the store opens on the tracker of the `Tasks` it is given, under a child token | `drive_livestore::the_store_ends_with_its_token_and_lets_its_lock_go`: passed |
| drive-stores | flume host alone leads the store: No flume host | no process but flume host opens the store | `commands::store_with_no_flume_host_is_refused`: passed |
| drive-stores | at each change it learns of: A launch heard by flume host | the lead runs at start, after each settle, at each state event and at each `read` | `commands::store_asks_flume_host`: passed |
| drive-stores | at each change it learns of: A refused commit | the lead's unit tests over the fake drive store | `resident::tests::it_brings_the_store_into_line_at_start_and_after_each_settle`: passed |

The design names its one departure from an accepted claim. On a bare install, a command refuses, where `the-service-manager-starts-each-resident@d0e66e466414` has the first command start the resident. The proposed claim `each-command-of-flume-asks-flume-host@367267c1b6f8` holds the planner's answer of 2026-12-02 that the command refuses. That claim waits for the person to accept it in Boom.

## The round 2 review's findings

The orchestrator handed over the round 2 review (`~/.local/state/boomdrive-unstick/reviews/flume-step-1-review.md`, section Round 2). It passes the six points but three. Each one holds at `9ab9149b`, and the orchestrator's words say what the work must do. "Change nothing else."

1. **Two tests leave a folder in the system's temporary folder.** `Host::serving` (`crates/flume/tests/commands.rs:491-501`) takes `common::resident::user_scratch()`, which makes `fr-<pid>-<n>` under `std::env::temp_dir()` (`crates/flume/tests/common/resident.rs:21-30`). No `Drop` of `Host` removes it. So `store_with_no_flume_host_is_refused` and `a_launch_with_no_flume_host_is_refused_before_it_acts` each leave one. The orchestrator: "Take the kit's state folder."
2. **The client-id test was weakened and its scenario rewritten to fit.** `a_store_opened_again_keeps_its_places_and_its_client_id` (`crates/flume/tests/profiles/drive_livestore.rs:175-208`) only reads `client-id` from the folder before and after, so it proves only that a file did not change. The requirement still says "its client id SHALL be the one that the folder keeps from its first opening" (`specs/drive-store-profile/spec.md:14`). The scenario's THEN says "the client id that the folder keeps is the same" (line 19). The orchestrator: "weir-resident tests the client id itself, so drop that clause from flume's requirement and its test, and do not keep a weak test."
3. **The lead's path and the socket's path have no panic test of their own.** `resident::core` is held only on the watch's path, by `a_panic_in_the_core_is_said_and_the_watch_goes_on` (`crates/flume/src/resident.rs:735`). No test holds a panic in the lead's `keep` and `document`, or a status read on the socket that answers a refusal. The orchestrator: "Add one unit each."

## What the code stage must do

- Make s93 pass under `flume:tools`, or find that its order of deliveries is not this change's. The assertion is quoted above.
- Fix the three findings of the round 2 review, as the orchestrator words them, and change nothing else.
