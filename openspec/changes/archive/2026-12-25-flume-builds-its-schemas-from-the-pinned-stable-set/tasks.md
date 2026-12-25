# Tasks

`<base>` is the branch that the place was cut from. Each check runs through `sluice exec`, one at a time.

## 1. The store's crate builds from the pinned set

- [x] 1.1 `crates/flume-events/examples/schema-generated/` reads `stores/flume/` of the folder that `FLUME_PUBLISHED_SCHEMAS` names, refuses by that name where it is unset or empty, and takes `--write`. `crates/flume-events/moon.yml` gives `schema-generated` and `test` the input `/devenv.yaml` and the tag `devenv`. `tests/generated.rs` holds `the_check_names_the_variable_where_it_is_unset`. Check: `sluice exec <base> -- moon run events:test-files -- --test generated the_check_names_the_variable_where_it_is_unset`
- [x] 1.2 `src/generated/` holds versions 1 to 9 as `--write` writes them, `crates/flume-events/schema/` is gone, and `tests/generated.rs` holds `the_crate_holds_no_schema_of_its_own`. Check: `sluice exec <base> -- moon run events:schema-generated`
- [x] 1.3 `src/lib.rs` exports versions 1 to 9, lists no version by hand (`SPOKEN` is gone), and gives `MAKERS` the field `by` of `v1.MoveMade` and `v9.MoveSigned`. `tests/schema.rs` reads the pinned folder. `src/event.rs` names the place of `v8.StageStarted` and `v9.MoveSigned`, and none for the other new events. Check: `sluice exec <base> -- moon run events:test-files -- --test schema the_store_as_the_cloud_speaks_it`
- [x] 1.4 `tests/examples.rs` and `tests/events.rs` read the pinned folder and hold each example of versions 6 to 9 to its type and its check. Check: `sluice exec <base> -- moon run events:test-files -- --test examples each_example_reads_through_its_type_and_its_schema`
- [x] 1.5 `PlaceFacts::launched_event` makes `v3.PlaceLaunched`, and none where the facts hold no stream or priority. `PlaceFacts::started_event` takes what the run runs and makes `v8.StageStarted`. Check: `sluice exec <base> -- moon run events:test-files -- --test places a_launch_and_a_runs_start_are_made_in_their_newest_versions`
- [x] 1.6 The fold and the guard in `src/places.rs` read a run's start of versions 1 and 8 through one function, and `tests/places.rs` reads its examples from the pinned folder. Check: `sluice exec <base> -- moon run events:test-files -- --test places a_stages_runs_fold_across_versions_one_and_eight`
- [x] 1.7 The fold and the guard pass `v9.MoveSigned` and change no place for it. Check: `sluice exec <base> -- moon run events:test-files -- --test places a_signed_move_changes_no_place`

## 2. The socket's crate reads the pinned folder as it stands

- [x] 2.1 `crates/flume-host-socket/examples/schema-generated/check.rs` gives weir the pinned `sockets/flume-host/` with no copy, its tests read it the same way, and the test of its marks is gone. The comments of `devenv.yaml` and `devenv.nix` name both folders that flume builds from and no mark. Check: `sluice exec <base> -- moon run host-socket:test`

## 3. The gate refuses a schema file of flume's own

- [x] 3.1 `.config/ast-grep/rules/own-schema.yml` refuses the key `x-permission` in any JSON file, with its cases in `.config/ast-grep/tests/own-schema-test.yml`. The root's `fence` takes `/**/*.json` as an input, and `check-fence.sh`'s opening comment names the rule. Check: `sluice exec <base> -- moon run root:fence`

## 4. The seam and the fakes speak the pinned set

- [x] 4.1 `crates/flume-seams/src/drive.rs` exports no `SPOKEN`, and `DriveStore::speaks` answers from `VERSIONS`. The comments of `speaks`, `LAUNCH_AND_END_EVENTS` and `delivery_of` say so. Check: `sluice exec <base> -- moon run seams:test-files -- --lib the_launch_and_end_events_are_held_to_the_definition`
- [x] 4.2 The fake drive store speaks every version where a test gives none. The tests in its crate that need a store without a version give it every version but that one. Check: `sluice exec <base> -- moon run fakes:test-files -- --test fakes the_fake_drive_store_speaks_the_versions_a_test_gives_it`

## 5. The core writes one form of each event

- [x] 5.1 `launched_of` in `crates/flume-core/src/drive.rs` takes no `speaks_waits` and always gives the place's stream and priority. `WAITS` and each test of it in `held.rs`, `room.rs` and `lib.rs` are gone, so a change of priority and a wait for room are committed to every store. The crate's tests follow. Check: `sluice exec <base> -- moon run core:test-files -- --lib a_leased_places_events_name_its_lease`
- [x] 5.2 `started_of` gives `command` for a stage whose session holds a command and `agent` otherwise, and `commit_run` in `start.rs` commits it. A new unit test in `src/tests/drive.rs` covers both. Check: `sluice exec <base> -- moon run core:test-files -- --lib a_runs_start_says_what_it_runs`
- [x] 5.3 `refused_take` in `offers.rs` gives the offer's priority and the stream that `stream_of` would choose, through one function that both call. A new unit test covers an offer with a stream, one that takes its drive's stream, and one that takes `default`. Check: `sluice exec <base> -- moon run core:test-files -- --lib a_refused_take_names_the_stream_it_would_have_asked`
- [x] 5.4 Where the store refuses a start's run and its wait for room, `claim` in `start.rs` answers the store's words and leaves the stage not reached and current, and a settle starts it, in `settle.rs` and `chart.rs`. A new scenario of the drive store covers a retry, a fix round and a statechart's session. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine the_drive_store_agrees_with_status`

## 6. The scenarios

- [x] 6.1 `engine/selected.rs` selects `v8.StageStarted` and `v3.PlaceLaunched`, and its test passes over the five names that the clause-coverage spec gives, with the reason. Check: `sluice exec <base> -- moon run conformance:test-files -- --lib the_suites_selections_are_held_to_the_definition`
- [x] 6.2 The seam's scenario of the versions a store speaks asks the store as it opens, for each version of the set. The harness's `speak_every_version` is gone. Check: `sluice exec <base> -- moon run conformance:test-files -- --test seams the_fake_drive_store_passes_the_drive_store_scenarios`
- [x] 6.3 The drive store scenarios run on the fake as it opens: the one of a store of versions 1 and 2 is gone, and `a run's start says it runs an agent` is new. The delivery scenarios that need a store without version 4 give it every version but 4. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine the_drive_store_agrees_with_status`
- [x] 6.4 The launch offers scenarios hold the refused take's stream and priority, for an offer that names a stream and one that names none, and the store without version 5 speaks every version but 5. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine flume_host_takes_the_launches_the_cloud_offers`
- [x] 6.5 The command stages scenario `a command's start says it runs a command` is new, and every other engine scenario runs on the fake as it opens. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine the_engine_passes_its_scenarios`

## 7. flume host's store

- [x] 7.1 `crates/flume/src/profiles/drive/livestore.rs` opens a store with `VERSIONS`, the generated check and `MAKERS`. `EVERY_VERSION` and `profiles::drive_store_speaking` are gone. The schema registers each event that `NAMES` gives, `v8.StageStarted` filling `stage_starts` as `v1.StageStarted` does and the seven of design.md's decision 7 filling none. Check: `sluice exec <base> -- moon run flume:test-files -- --lib the_store_registers_each_event_of_the_definition`
- [x] 7.2 The profile's selections pass over `v7.LaunchOffered` and version 9's four delivery events, with the reason beside each. Check: `sluice exec <base> -- moon run flume:test-files -- --lib the_profiles_selections_are_held_to_the_definition`
- [x] 7.3 `tests/profiles/drive_livestore.rs` reads its examples from the pinned folder, opens each store through `drive_store`, and commits the examples of versions 6 to 9. `crates/flume/moon.yml` gives `test` the input `/devenv.yaml` and the tag `devenv`. Check: `sluice exec <base> -- moon run flume:test-files -- --test profiles the_tables_give_what_the_events_mean`
- [x] 7.4 The profile passes the seam's scenarios as it opens. Check: `sluice exec <base> -- moon run flume:test-files -- --test profiles the_drive_store_profile_passes_the_drive_store_scenarios`
- [x] 7.5 The profile's tests search the log for `v3.PlaceLaunched`. Check: `sluice exec <base> -- moon run flume:test-files -- --test profiles the_logs_searches_are_held_to_the_definition`
- [x] 7.6 The unit tests in `resident.rs` and `served.rs` make their launches and starts in the one form. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_commit_ask_takes_a_failed_end_of_version_two`
- [x] 7.7 A place launched by the real binary holds its stream in its drive's store, and keeps it as its launch's stream after a move. Check: `sluice exec <base> -- moon run flume:test-files -- --test commands a_live_control_moves_a_place_through_flume_host`

## 8. The pages

- [x] 8.1 `site/src/content/docs/reference/state.md` says that the store holds each place's stream, priority and waits for room, that a run's start says whether it runs an agent or a command, and which published schemas flume writes, with no version of the store that flume holds back. Check: `sluice exec <base> -- moon run site:build`
- [x] 8.2 `CLAUDE.md`'s row on `check-static` says that both crates' Rust comes from the pinned published schemas and that `root:fence` refuses a schema file of flume's own. `README.md`'s row on the crates says that neither crate holds a schema. Check: `sluice exec <base> -- moon run root:format`

## 9. What the verify stage found

- [x] 9.1 A stage whose start and whose wait the store refuses keeps its `room`: `wait_or_due` in `start.rs` writes a retry's wait, and that of a start after a spent, an unsettled or an uncarried one, not reached where the store refuses the wait, and a settle starts the stage with what `room` holds. Three new scenarios of the drive store hold a lost conversation's retry, a retry beside an agent left in its pane, and each start after an ended agent. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine the_drive_store_agrees_with_status`
- [x] 9.2 The drive store scenario of each reader of a stage that stands not reached is one table, a reader a row: status, what is pending, a retry, a hold, a drop, a stop, a hibernate, a resume, the stall and the room's count. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine the_drive_store_agrees_with_status`
- [x] 9.3 A drive store scenario takes a place of `v1.PlaceLaunched` and `v1.StageStarted` through its next start, wait for room, change of priority and end, over a fake whose `write_as_earlier` gives its events in their older form. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine the_drive_store_agrees_with_status`
- [x] 9.4 `a_place_of_the_older_forms_takes_its_next_acts` holds the profile's tables to the fold through the same events. Check: `sluice exec <base> -- moon run flume:test-files -- --test profiles a_place_of_the_older_forms_takes_its_next_acts`
- [x] 9.5 The seam-fakes delta gives the scenario "An event its schema refuses" with `v8.StageStarted`. Check: `sluice exec <base> -- moon run fakes:test-files -- --test fakes the_fake_drive_store_refuses_an_event_its_schema_refuses`
