# Verify

The verify stage of `flume-reads-each-event-by-its-generated-name`, on `change/flume-reads-each-event-by-its-generated-name` at `1e9e70649`, cut from `bolt/flume-names-events-from-its-generated-events`.

## The checks

`sluice exec bolt/flume-names-events-from-its-generated-events`, run once with no command after it, passed: 17 tasks passed, exit code 0, and sluice recorded the 17 results under their keys for `1e9e706`. The run's last task was `flume:calls`, the count of the calls to a remote under load over real git, which passed its 5 tests.

## OpenSpec

- `openspec instructions apply --change flume-reads-each-event-by-its-generated-name --json` reads 13 tasks, each done, and its state is `all_done`.
- `openspec validate flume-reads-each-event-by-its-generated-name --strict` answers `Change 'flume-reads-each-event-by-its-generated-name' is valid`.

## The specs against the work

### drive-store-schema

- **flume-events gives each event's name by its generated type.** `name_of::<T>()` in `crates/flume-events/src/lib.rs` is a `const fn` that answers `T::NAME` for `T: livestore_schema::Event`, and spells no name. `each_type_gives_its_generated_name` in `crates/flume-events/tests/events.rs` asserts the names of `v1::LaunchOffered`, `v3::PlaceLaunched` and `v5::LaunchDeclined` and that each is among `NAMES`. Met.
- **flume-events holds a selection of names to its definition.** `unclassed(read, passed_over)` names each name of either list that `NAMES` lacks, then each name of `NAMES` whose `<Name>` is that of a name read and that neither list holds. `a_selection_is_held_to_the_definition` asserts the scenario's four cases: `v2.StageEnded`, nothing, `v1.PlaceMoved` and `v3.PlaceLaunched`. Met.
- **flume-events names each maker's event by its generated type.** `MAKERS` is `[(name_of::<v1::MoveMade>(), "by")]`, and `the_makers_are_held_to_the_definition` in `crates/flume-events/tests/schema.rs` asserts the one maker and that `unclassed` of the makers' names answers nothing. Met.

### seam-contracts

- **The drive store names a place's launch and end events by their generated names.** `LAUNCH_AND_END_EVENTS` in `crates/flume-seams/src/drive.rs` takes its three names from `name_of` of `v1::PlaceLaunched`, `v3::PlaceLaunched` and `v1::PlaceEnded`. The seam re-exports `v1` to `v5`, `name_of` and `unclassed`. `the_launch_and_end_events_are_held_to_the_definition` asserts the three names and that `unclassed` of them answers nothing. Met.

### drive-store-profile

- **The profile reads each event it selects by its generated name.** `ASKED`, `ANSWERED`, `DELIVERY_EVENTS` and `OFFER_EVENTS` in `crates/flume/src/profiles/drive/livestore.rs` take each name from `name_of` of its type. `the_profiles_selections_are_held_to_the_definition` asserts `v1.LiveControlAsked`; `v1.LiveControlAnswered`; `v4.Delivery`, `v4.Handover`, `v4.Confirmation` and `v4.Known`; and `v1.LaunchOffered`, `v1.LeaseTaken` and `v5.LaunchDeclined`. It also asserts that `unclassed` of each selection answers nothing. Met.
- **The profile's tests search the store's log by generated names.** Each search of the event log in `crates/flume/tests/profiles/drive_livestore.rs` takes its bytes from a constant made with `name_of`. `the_logs_searches_are_held_to_the_definition` asserts the five names searched and that `unclassed` of them answers nothing with `v3.PlaceLaunched` passed over. A comment beside the list passed over says that those tests commit version 1's launch. Met.

### clause-coverage

- **The suite selects the store's events by their generated names.** `crates/flume-conformance/src/engine/selected.rs` gives one constant made with `name_of` for each of the twelve names, the groups `STAGE_ENDS`, `PLACE_LAUNCHES` and `ROOM_WAITS`, and `SELECTED`. `the_suites_selections_are_held_to_the_definition` asserts the list and that `unclassed(SELECTED, &[])` answers nothing. The selections in `command_stages.rs`, `launching.rs`, `deliveries.rs`, `end_delivery.rs`, `drive_store.rs`, `launch_offers.rs` and `launches.rs` take their names from those constants. `ends_with(".StageEnded")` became `STAGE_ENDS`, `ends_with(".PlaceLaunched")` became `PLACE_LAUNCHES`, `starts_with("v3.RoomWait")` became `ROOM_WAITS`, and `!name.starts_with("v4.")` became `event.version() != DELIVERIES`. Met.
- **flume-core's tests.** `a_leased_places_events_name_its_lease` selects by `name_of::<v1::PlaceEnded>()`. `a_failed_end_joins_as_failed` selects by `name_of::<v2::StageEnded>()` with `v1.StageEnded` passed over, and a comment says that the test reads a failed run's end. Each test holds its name with `unclassed`. Met.

### A search for names still spelled

A search of the conformance engine, flume-core, flume-seams, flume-events, the fakes and the profile and its tests finds no selection by name that a string spells. The spelled names that remain are the kinds that design.md's non-goals keep:

- assertions that compare a name or a whole list of names, such as `ensure_eq!(names, vec!["v1.QuestionAsked"])`, the waits' order in `drive_store.rs`, and `served.rs`'s `assert_eq!(ended.name(), "v2.StageEnded")`
- events made with `Event::read`
- the fake's script `refuse_holding`
- refusal words that name an event
- flume host's socket messages, `v1.Capacity` and the rest

## The commits

Each of the change's seven commits carries a DCO sign-off. No change reaches the schema, the generated Rust, a stored event, a seam's behaviour or a dependency. `crates/flume` already depended on `flume-events`.

## Outcome

The checks pass and the work meets every requirement and scenario of the change's four delta specs. The change is archived with `openspec archive flume-reads-each-event-by-its-generated-name --yes`.
