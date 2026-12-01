# Verify

The change `flume-keeps-a-store-for-each-drive-its-host-serves`, on
`change/flume-keeps-a-store-for-each-drive-its-host-serves` at `9f22237c`,
cut from `main` at `81b262ac`, which `main` still is.

**Outcome: archived.** The whole checks pass, OpenSpec reads every task
done and the change valid, and the work meets each requirement and
scenario of the change's seven delta specs.

## The whole checks

`sluice exec main`, run once at `9f22237c`, exited 0:

```
passed: 48 tasks (28 replayed)
recorded 20 results under their keys for 9f22237
```

The first moon run completed 49 tasks, 31 of them from moon's cache. sluice
had no result recorded for three of the cached tasks, `conformance:test`,
`flume:tools` and `seams:test`, so it ran them again, and each passed:

- `seams:test`: 139 passed, `round_trip::where_a_kind_came_from` among
  them.
- `conformance:test`: every test passed, `no_tool_is_named_outside_a_profile`
  among them.
- `flume:tools`: 152 passed, 0 failed. Among them:
  - the readiness tests
    `place_git_worktree::a_fresh_clones_pins_are_installed_by_the_pinned_sluice`
    and
    `place_git_worktree::without_the_install_moon_is_not_there_to_answer_its_version`;
  - the walkthrough `walkthroughs::a_fixs_store_agrees_with_status_as_it_lands`.

`root:changes` passed: the one open change is valid under
`openspec validate --strict` and archives to specs that pass it. The
`seam-contracts` delta's "One interface per seam" now fits within 500
characters.

The run printed no failed task and no failed test.

## OpenSpec

- `openspec instructions apply --change flume-keeps-a-store-for-each-drive-its-host-serves --json`:
  `state: all_done`, 36 of 36 tasks done.
- `openspec validate flume-keeps-a-store-for-each-drive-its-host-serves --strict`:
  `Change 'flume-keeps-a-store-for-each-drive-its-host-serves' is valid`.

## Requirements and scenarios

Each scenario of the change's seven delta specs has a test that does what
the scenario says. Each test that the table names exists in the tree and
passed in the run above.

| spec | scenarios | tests |
|---|---|---|
| `drive-store-schema` | weir reads the schema; alike; a file changed by hand | `the_generated_rust_is_what_weir_writes` (`crates/flume-events/tests/generated.rs`) |
| | a place's events and the other events, with their permissions | `version_one_holds_each_event_with_its_permission` (`tests/schema.rs`) |
| | an act that is none of the five; a repository by its name | `the_schema_refuses_what_no_event_may_carry` (`tests/examples.rs`) |
| | each example | `each_example_reads_through_its_type_and_its_schema` (`tests/examples.rs`) |
| | an event round trips by its name | `each_event_reads_back_from_its_name_and_its_json` (`tests/events.rs`) |
| `drive-stores` | every place in one store; a launch reaches the store; a removed place; a document from before traces; one stage's change; nothing differs; a restart; a refused commit; a stop-short asked and answered; a statechart decision; a delivered stage and a landing; tidied with ends pending; a location launched again; through a place's life over the fakes | `the_drive_store_agrees_with_status` (`crates/flume-conformance/tests/engine.rs`), whose 14 scenarios are in `crates/flume-conformance/src/engine/drive_store.rs` |
| | no flume host | `store_with_no_flume_host_is_refused` (`crates/flume/tests/commands.rs`) |
| | a launch heard by flume host | `store_asks_flume_host` (`crates/flume/tests/commands.rs`); `it_brings_the_store_into_line_at_start_and_after_each_settle` (`crates/flume/src/resident.rs`) |
| | through a fix's life on a real host | `a_fixs_store_agrees_with_status_as_it_lands` (`crates/flume/tests/profiles/tools/walkthroughs.rs`) |
| `drive-store-profile` | the store's folder | `a_drives_store_is_a_folder_with_no_backend` (`crates/flume/tests/profiles/drive_livestore.rs`) |
| | the seam's scenarios | `the_drive_store_profile_passes_the_drive_store_scenarios` |
| | opened again | `a_store_opened_again_keeps_its_places_and_its_client_id` |
| | a second leader | `a_second_leader_is_refused` |
| | each event of a place | `the_tables_give_what_the_events_mean` |
| `seam-contracts` | each seam's operations; a commit read back; a commit refused whole; a place launched twice; a place removed | `the_fake_drive_store_passes_the_drive_store_scenarios` (`crates/flume-conformance/tests/seams.rs`) |
| | no tool named outside a profile | `no_tool_is_named_outside_a_profile` (`crates/flume-conformance/tests/no_tool.rs`). The answer's words in the engine scenarios are now `local, as the merge queue names it`. |
| `seam-fakes` | a scripted refused commit; an event its schema refuses | `the_fake_drive_store_refuses_an_event_its_schema_refuses` (`crates/flume-fakes/tests/fakes.rs`), with the core's answer in the engine scenario "a refused commit" |
| `place-status` | a launched place's id; a document from before traces | `the_drive_store_agrees_with_status`; `a_document_from_before_traces_is_named_by_its_digest` (`crates/flume-core/src/tests/drive.rs`) |
| `command-line` | asked through the resident; no flume host; a store that is not open | `store_asks_flume_host`; `store_with_no_flume_host_is_refused`; `a_store_ask_names_a_store_another_holds` (`crates/flume/tests/commands.rs`) |

One observation that does not block the archive: the LiveStore profile's
`DriveStoreHarness::refuse_commits` answers `false`
(`crates/flume/tests/profiles/drive_livestore.rs`). Over the profile, the
seam scenario "a commit refused whole" therefore returns before it asks
for a refusal. The scenario runs over the fake, which is what the
`seam-contracts` scenario names. The profile commits each list of events
in one LiveStore batch (`crates/flume/src/profiles/drive/livestore.rs`,
`commit`).

The work meets each requirement of the change.
