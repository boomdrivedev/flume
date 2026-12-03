# Verify: a-places-stages-start-and-end-from-their-own-events

Verified on `change/a-places-stages-start-and-end-from-their-own-events` at `0674c5c2`, against its base `main` at `6fe7e0d1`, which the branch holds.

**Verdict: not archived.** The whole checks fail in three tasks, and two scenarios of the delta specs are not held by the tests that they name. OpenSpec reads every task done and the change valid. The change goes back to its code stage.

## The whole checks

`sluice exec main`, run once: **failed** (exit 1). sluice ran the checks that the worktree's changes affect since `6fe7e0d` on main: 28 tasks passed, 3 failed (`conformance:test`, `flume:lint`, `flume:tools`). sluice recorded 30 results under their keys for `0674c5c`.

### `flume:lint`: the live walkthroughs do not compile

```
error[E0609]: no field `state` on type `flume_seams::HeldRead`
   --> crates/flume/tests/profiles/live/main.rs:426:14
    |
426 |             .state;
    |              ^^^^^ unknown field
    |
    = note: available fields are: `version`, `document`
error: could not compile `flume` (test "live") due to 1 previous error
```

Task 4.2 made the store seam's `read` give `HeldRead`, a `HeldDocument` and its version. `live_start` in the check-live walkthroughs still reads `.state` from it. No branch runs `check-live`, but the workspace's clippy builds its target.

### `conformance:test`: a start the store refuses is not started by the next settle

```
1 of 28 drive store scenarios failed:
  drive store: a start the store refuses answers the store's words, opens nothing and leaves the stage as the claim found it, and the next settle starts it: the agents opened by the next settle: 0 where 1 was due
```

This is `a_start_the_store_refuses` in `crates/flume-conformance/src/engine/drive_store.rs`, added in `0674c5c2` (task 5.5). The refused start opens nothing, as the scenario says. But once the store takes commits again, `world.settle` opens no agent. The scenario launches the place with `code` held (`held_launch.hold`) and starts it by a retry. Once that retry is refused, the stage stands as it stood, so it may still be held when the next settle runs. Whether the code or the scenario is wrong is for the code stage to find. The design says "the next settle or retry that starts it tries again".

### `flume:tools`: `terminal_herdr::a_startups_setup_is_given_by_status_while_its_server_runs`

```
panicked at crates/flume/tests/profiles/tools/terminal_herdr.rs:3098:5:
assertion `left == right` failed
  left: Array [String("herdr's configuration, /private/tmp/sluice-501/65bbd268bb/41c52796e7/flume-test-setup-32069-77/herdr.toml, binds no key to flume's places: add a [[keys.command]] entry with key = \"prefix+f\", type = \"plugin_action\", command = \"agentplot.flume.places\", description = \"flume: places in flight\", as the README of flume's herdr plugin gives it"), String("herdr's configuration, /private/tmp/sluice-501/65bbd268bb/41c52796e7/flume-test-setup-32069-77/herdr.toml, shows no row of flume's in the sidebar: add \"$flume\" to the rows of [ui.sidebar.agents] and of [ui.sidebar.spaces], as the README of flume's herdr plugin gives them")]
 right: Array []
```

151 of the 152 tests passed, among them `a_fixs_store_agrees_with_status_as_it_lands` (task 6.3). The branch changes neither this test, the herdr plugin nor the terminal profiles, so the cause may be outside the change. The code stage must still find out why it fails here, since the gate on main requires `check-tools`.

### What passed

- `seams:test` (142), `core:test` (100), `fakes:test` (70), the `events` and `host-socket` tests.
- `flume:test`: 441 unit tests of the library, `commands` (19), `profiles` (227, among them `drive_livestore` and `store_state_dir`) and the rest.
- The format tasks, `plugin-claude`, `plugin-herdr`, `nix`, `site` and `root`.

## OpenSpec

- `openspec instructions apply --change a-places-stages-start-and-end-from-their-own-events --json`: `state: all_done`. All 28 tasks, 1.1 to 6.4, are ticked.
- `openspec validate a-places-stages-start-and-end-from-their-own-events --strict`: "Change 'a-places-stages-start-and-end-from-their-own-events' is valid".

## The specs against the work

Two scenarios are not held as they are written.

1. **drive-store-profile, "An end of a run committed twice".** The scenario commits a launch and a run's `StageStarted` through the profile, then the run's `StageEnded` alone twice, **then its end 3**. It requires that the last commit is refused, naming the run. `a_repeated_end_of_a_run_commits_nothing` (`crates/flume/tests/profiles/drive_livestore.rs`) commits the end twice and finds one `StageEnded` in the log. It commits no end 3, and checks no refusal. No test over the LiveStore profile commits an end out of turn of a run that the store holds.
2. **drive-stores, "A run skipped and an end of no run".** The scenario commits **run 3 of a stage whose last run is 1**, and requires that the store **still gives the stage with its one run**. The drive store seam's scenario `a_run_or_an_end_out_of_turn` (`crates/flume-conformance/src/seams/drive.rs`) commits run 2 of a stage that holds no run, and checks that the store gives the place with no stage. The guard's unit test `a_run_or_end_out_of_turn_is_refused` refuses run 3 after run 1 over values. The scenario over the fake and over the profile does not.

Every other requirement and scenario of the six delta specs is met:

| Spec | Scenario | Test |
|---|---|---|
| drive-store-schema | A place's events and their permission | `schema::version_one_holds_each_event_with_its_permission` |
| drive-store-schema | A launch's facts; An end's facts | `examples::place_launched_holds_the_launchs_facts_alone`, `place_ended_holds_the_works_end` |
| drive-store-schema | A run's start; A run's end | `examples::stage_started_holds_the_runs_start`, `stage_ended_holds_the_runs_end` |
| drive-store-profile | Each event of a place | `drive_livestore::the_tables_give_what_the_events_mean` |
| drive-store-profile | A launch committed twice | `drive_livestore::a_repeated_launch_commits_nothing` |
| drive-stores | One stage's change; Nothing differs; A restart; A question asked | engine scenarios `one_stages_change`, `nothing_differs`, `a_restart_commits_nothing`, `a_stop_short_asked_and_answered`; units `a_stages_change_makes_no_event`, `a_stop_short_makes_its_question_alone` |
| drive-stores | A place the store does not hold | `drive::tests::the_lead_makes_nothing_for_a_place_the_store_lacks` |
| drive-stores | A delivered stage and a landing | engine scenario `a_delivery_and_a_landing` |
| drive-stores | Through a place's life over the fakes; on a real host | engine scenario `a_fix_through_its_life`; `walkthroughs::a_fixs_store_agrees_with_status_as_it_lands` |
| drive-stores | A start; A resume | engine scenarios `a_start_commits_its_run_first`, `a_resume_holds_one_run` |
| drive-stores | A start the store refuses | engine scenario `a_start_the_store_refuses`: **fails**, as above |
| drive-stores | An end; A run that stops short twice; An end the store refuses | engine scenarios `an_end_commits_first`, `a_run_stops_short_twice`, `an_end_the_store_refuses` |
| drive-stores | A run and an end committed twice; Two settles of one end | seam scenario `a_run_and_an_end_committed_twice`; engine scenario `two_settles_of_one_end` |
| drive-stores | A drop repeated | engine scenario `a_drop_commits_before_it_closes` |
| held-state | A launch names the trace; A document written before | engine scenarios `a_launch_names_the_trace` and the document written before traces (`telemetry.rs`) |
| held-state | A written document with runs | `store_state_dir::a_written_document_holds_no_run_or_its_end` |
| held-state | A document read alone | `round_trip::the_documents_form_holds_no_run_or_its_end` |
| held-state | A read joins a stage's runs; An end the store lacks | `joined::a_read_joins_a_stages_runs_from_the_store`, `a_document_with_an_end_the_store_lacks_reads_as_no_place` |
| seam-contracts | A commit read back; A commit refused whole; A place launched twice; A place removed | seam scenarios `a_commit_read_back`, `a_commit_refused_whole`, `a_launch_and_an_end_committed_twice` |
| seam-fakes | An event its schema refuses | `fakes::the_fake_drive_store_refuses_an_event_its_schema_refuses` |

## The claims that wait

The design proposes three claims to Boom. Boom shows each one proposed, with no version accepted: the decision `a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone@dd6e379a9303`, the invariant `a-read-document-gives-no-fact-of-flumes-store-before-its-join@8956c817c43f`, and the new version `flume-host-brings-flumes-store-into-line-with-the-held-state@648ce6c703a5`. Each waits for the person to accept it in Boom.
