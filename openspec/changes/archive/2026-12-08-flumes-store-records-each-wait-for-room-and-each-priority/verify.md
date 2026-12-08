# Verify

The verify of `flumes-store-records-each-wait-for-room-and-each-priority`
on `change/flumes-store-records-each-wait-for-room-and-each-priority` at
`6364f16b1`, cut from `bolt/flume-reports-what-waits-for-room` at
`af548e376`, on 2026-12-08.

The verdict: the whole checks pass, every task is done, the change
validates, and the work meets each requirement and scenario of its
specs. The change is archived.

## The whole checks

`sluice exec bolt/flume-reports-what-waits-for-room` ran the gate's
checks, `check-static`, once on the branch as it stands. The run checked
the projects that the branch's changes since `af548e3` affect. It passed
all 15 tasks and recorded them under their keys for `6364f16`:

- `conformance:format`, `conformance:lint`
- `core:format`, `core:lint`
- `events:format`, `events:lint`, `events:schema-generated`
- `fakes:format`, `fakes:lint`
- `flume:format`, `flume:lint`
- `nix:typecheck`
- `root:format`
- `seams:format`, `seams:lint`

## OpenSpec

- `openspec instructions apply --change flumes-store-records-each-wait-for-room-and-each-priority --json`
  gives `state: all_done`, with all 28 tasks done (1.1 to 1.10, 2.1 to
  2.4, 3.1 to 3.3, 4.1, 4.2, 5.1 to 5.8 and 6.1).
- `openspec validate flumes-store-records-each-wait-for-room-and-each-priority --strict`
  gives "Change 'flumes-store-records-each-wait-for-room-and-each-priority' is valid".
- `openspec status --change flumes-store-records-each-wait-for-room-and-each-priority`
  gives 4 of 4 artifacts complete: the proposal, the specs, the design
  and the tasks.

## The requirements and their scenarios

Each scenario's test was read against the scenario's words, and the
tests of the crates the scenarios name were run once:

- `sluice exec bolt/flume-reports-what-waits-for-room -- moon run events:test seams:test fakes:test conformance:test`:
  every test passed, none failed. Among them `events` `examples` 17,
  `places` 19, `schema` 5, `events` 3 and `generated` 1; `seams` 164;
  `fakes` 84; `conformance` `seams` 2 and `engine` 1.
- `sluice exec bolt/flume-reports-what-waits-for-room -- moon run flume:test-files -- --test profiles drive_livestore`:
  15 passed, none failed.
- `sluice exec bolt/flume-reports-what-waits-for-room -- moon run site:build`,
  task 6.1's check: passed, every internal link valid.

### drive-store-schema

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| Version 3 holds a place's stream, its priority and its waits for room | Version 3's events and their permission | `flume-events` `schema::version_three_holds_each_event_with_its_permission` | passes. Version 3 holds the four events alone, each naming `boomdrive.host.report` and requiring `place` and `lease`; version 1 keeps its 16 events and version 2 its `StageEnded`. `schema/v1/` and `schema/v2/` have no change on the branch |
| Version 3's PlaceLaunched holds the launch's facts, its stream and its priority | A launch with its stream and priority | `examples::version_three_place_launched_holds_its_stream_and_priority` | passes. Ten required fields, priority -3 taken; no `stream`, an empty one, one of 65 characters and priority -9007199254740992 refused, the last naming `/priority` `minimum`; `v1.PlaceLaunched` refuses `stream` |
| PlacePriorityChanged holds a change of a place's priority | A change of priority | `examples::place_priority_changed_holds_the_new_priority` | passes. Four required fields; a priority `"high"`, a `stream`, and `at` for `changed_at` refused |
| RoomWaitBegan holds a wait's stage and when flume first read it | A wait's begin | `examples::room_wait_began_holds_its_stage_and_its_time` | passes. Four required fields; an empty stage refused naming `/stage` `minLength`; `stream`, `priority` and `line` refused |
| RoomWaitEnded holds a wait's stage and when it ended | A wait's end | `examples::room_wait_ended_holds_its_stage_and_its_time` | passes. Four required fields; a `began_at` and an empty stage refused |
| flume's store's schema is one folder in weir's form | weir reads the schema | `generated::the_generated_rust_is_what_weir_writes`, and the gate's `events:schema-generated` | pass. `src/generated/` holds `mod.rs` and `v1.rs` to `v3.rs` |
| The events are one enum with their names | An event round trips by its name | `events::each_event_reads_back_from_its_name_and_its_json` | passes, version 3's examples among those that read back, `v3.StageEnded` among the names refused |
| The events are one enum with their names | Arguments past a limit are refused at the read | `events::an_event_past_its_schema_is_refused_at_its_read` | passes |
| Each integer is at most 2^53 − 1 | The greatest integer and the next | `examples::each_integer_is_at_most_the_greatest_javascript_holds` | passes, reading version 3's files, its priority of 9007199254740992 refused |
| The schema's versions, names and check are weir's generated Rust | The versions and the names | `schema::the_schemas_versions_and_names_are_weirs` | passes. Versions 1, 2 and 3, the four names of version 3 among the names; `the_store_as_the_cloud_speaks_it` still finds `SPOKEN` `[1, 2]` |
| The schema's versions, names and check are weir's generated Rust | Each example passes the check, and a value past its file is refused | `examples::the_check_holds_each_limit_and_format`, and `examples::each_example_reads_through_its_type_and_its_schema` for version 3's examples | pass |

### drive-stores

The engine's scenarios run over the fakes in
`crates/flume-conformance/src/engine/drive_store.rs`, through
`the_drive_store_agrees_with_status`; the seam's run over the fake in
`crates/flume-conformance/src/seams/drive.rs`, through
`the_fake_drive_store_passes_the_drive_store_scenarios`, and over the
profile (below).

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| A store that does not speak version 3 is given no event of it | A store that speaks versions 1 and 2 | engine `a_store_of_versions_one_and_two` | passes. The fake left at `SPOKEN` refused no commit, no event of version 3 was asked of it, it took two `v1.PlaceLaunched`, the priority 7 stands in status, and two's code runs |
| A launch holds its place's stream and priority where its store speaks version 3 | A caller's launch and a role's run | engine `a_callers_launch_and_a_roles_run` | passes. Each `v3.PlaceLaunched` was taken before its place's first write, no `v1.PlaceLaunched` was taken; the fix holds `work` and 5, the role's run the stream and priority status gives it |
| A change of priority is committed before it is written | A priority raised | engine `a_priority_raised` | passes. One commit of `PlacePriorityChanged` 7 asked and taken, before the write of the priority; the store and status give 7 |
| A change of priority is committed before it is written | A priority the store refuses | engine `a_priority_the_store_refuses` | passes. Refused with the store's words naming the place; status and the store keep 0 |
| A wait for room begins in the store with the write that makes it | A stage that comes to wait | engine `a_stage_that_comes_to_wait` | passes. `RoomWaitBegan` taken before the write of the wait, at the `since` status's queue gives, the wait open |
| A wait for room ends in the store with the write that ends it | A wait that ends in a start | engine `a_wait_that_ends_in_a_start` | passes. `StageStarted` and `RoomWaitEnded` taken before the write of the start; one wait, ended |
| A wait for room ends in the store with the write that ends it | A wait that ends in a hold, and a wait again | engine `a_wait_that_ends_in_a_hold_and_a_wait_again` | passes. Two waits of `code`: the first ended at the hold's time, the second open, begun at the retry's |
| A wait for room ends in the store with the write that ends it | A wait that ends with its place | engine `a_wait_that_ends_with_its_place` | passes. The place ended `dropped`, its one wait ended |
| A wait the store does not take is not written | A begin the store refuses | engine `a_begin_the_store_refuses` | passes. No wait written or held while the store refuses; the settle after records it open and status gives the stage waiting for room. The settle's new `first_start` (`settle.rs`) starts again a live place's first stage that its launch did not start |
| A repeated wait or change of priority commits nothing | Each committed twice | seam `a_wait_and_a_priority_committed_twice`; `flume-events` `places::a_repeated_wait_or_priority_is_dropped` | pass. One wait, begun at the first begin and ended at the first end; priority 7; only the first change to 7 taken |
| A wait or a change of priority out of turn is refused | A wait of no place and of an ended place | seam `a_wait_of_no_place_and_of_an_ended_place`; `places::a_wait_or_priority_out_of_turn_is_refused` | pass. Each refused naming its place; the store gives the launched place with no end and no wait |
| A place's end ends its open waits | Two waits and an end | seam `two_waits_and_an_end`; `places::a_places_stream_priority_and_waits_fold` | pass. `code` ended at its own end, `verify` at the place's end |
| Status and the store agree on a place's stream, priority and waits | Through a waiting place's life over the fakes | engine `through_a_waiting_places_life` | passes. `kept_and_agreeing` holds after the wait, the raise and the start; status gives `default`, 0 then 7, and `code` open, then none open, the store one wait ended |

### drive-store-profile

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The tables give what version 3's events mean | Each event of version 3 | `flume` `profiles::drive_livestore::the_tables_give_what_the_events_mean` | passes. Through the profile opened at `EVERY_VERSION` and through the fold, the places are equal; the streamed place gives `default`, priority 9 and two waits, `code` ended at its own end, `verify` at the place's end |
| The profile opens a store speaking the versions it is given | A store as the cloud speaks it and a store of every version | `profiles::drive_livestore::the_drive_store_profile_passes_the_drive_store_scenarios`, through the seam's `a_store_speaks_the_versions_it_was_opened_with` | passes. The store opened through `profiles::drive_store` speaks 1 and 2 and refuses `v3.PlaceLaunched` naming it; the harness's store opened at `EVERY_VERSION` speaks 1, 2 and 3 and takes it; the seam's version 3 scenarios pass over the profile. `LiveStoreDrive::speaks` answers the versions it opened with |

### seam-contracts

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The drive store says which versions it speaks | A store as the cloud speaks it | seam `a_store_speaks_the_versions_it_was_opened_with`, over the fake and the profile | passes over both. As it opens, the store speaks 1 and 2, not 3 nor 4, and refuses `v3.PlaceLaunched` naming it; opened speaking every version, it speaks 1, 2 and 3 and takes it. `DriveStore::speaks` in `flume-seams` names no tool, its default `flume_events::SPOKEN` |

### seam-fakes

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The fake drive store speaks the versions a test gives it | An event of a version the fake does not speak | `flume-fakes` `fakes::the_fake_drive_store_speaks_the_versions_a_test_gives_it` | passes. The first commit refused naming `v3.PlaceLaunched` and version 3, no place; after `speak(&[1, 2, 3])` the commit is taken |

## Notes

- The base moved on since the branch was cut: `bolt/flume-reports-what-waits-for-room`
  is at `11ec976ad`, which landed `a-hosts-capacity-lists-its-waiting-stages-in-start-order`.
  Its specs (`host-socket`, `host-socket-schema`) are not this change's,
  so the archive's specs do not overlap them. Both branches change
  `crates/flume-core/src/room.rs` and `lib.rs`; the landing reconciles
  them.
- The code cites three decisions it proposed to Boom, each still
  proposed and waiting on a person:
  `flume-commits-version-three-of-its-store-only-where-the-store-speaks-it`,
  `a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it`
  (design decisions 2 and 5), and
  `a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start`
  (the code stage's, for "A begin the store refuses").
