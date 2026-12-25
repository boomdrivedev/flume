# Spec Delta

## MODIFIED Requirements

### Requirement: flume's store's schema is one folder in weir's form

The schema of flume's store SHALL be `stores/flume/` of the copy of `boomdrivedev/schemas` that flume's devenv shell pins, the folder `FLUME_PUBLISHED_SCHEMAS` names: one folder for each version, in the form that weir reads. weir SHALL read it with no refusal. flume SHALL hold no schema folder of the store's own, and SHALL read no version's mark (`a-tool-builds-each-schema-only-from-its-pinned-set`, `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`).

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads the pinned copy's `stores/flume/` through `weir_schema`
- **THEN** weir refuses nothing, and reads versions 1 to 9

#### Scenario: No schema folder of flume's own

- **WHEN** the test `the_crate_holds_no_schema_of_its_own` reads `crates/flume-events/`
- **THEN** it holds no `schema/` folder and no file whose name ends `.schema.json`

### Requirement: The Rust is what weir's generator writes from the schema

`crates/flume-events/src/generated/` SHALL hold the Rust that `weir schema gen` writes from the pinned copy's `stores/flume/`, byte for byte, at the revision of weir that flume's other weir crates take. `events:schema-generated`, tagged `check-static`, SHALL fail naming each file that differs, is missing or names no version, and naming `FLUME_PUBLISHED_SCHEMAS` where it is unset. It SHALL reach no network, run no test and write nothing (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Alike

- **WHEN** `events:schema-generated` runs `weir_schema::check` with the pinned copy's `stores/flume/` and the Rust folder, and the test `the_generated_rust_is_what_weir_writes` runs the same check
- **THEN** each finds no difference, and the task passes

#### Scenario: A file changed by hand

- **WHEN** one byte of `src/generated/v1.rs` differs from what weir writes
- **THEN** the check names `v1.rs` alone, so `events:schema-generated` fails naming it, and the test fails

#### Scenario: The check in the gate's sandbox

- **WHEN** `events:schema-generated` runs under `sluice exec`, in the gate's sandbox, whose network reaches localhost alone
- **THEN** it reports that `src/generated/` is what weir writes from the schema, runs no test, and leaves the tree as it was

#### Scenario: No pinned copy named

- **WHEN** the test `the_check_names_the_variable_where_it_is_unset` runs the check of `examples/schema-generated` with `FLUME_PUBLISHED_SCHEMAS` given as unset, and then as empty
- **THEN** each fails naming `FLUME_PUBLISHED_SCHEMAS` and the devenv shell, and checks nothing

### Requirement: The schema's versions, names and check are weir's generated Rust

`flume-events` SHALL give the versions of its schema, each event's name and the check of an event's arguments against its version, as weir's generated Rust gives them from the pinned copy, each version's files held in the build. It SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the event's file, fetch nothing, and refuse naming each place and keyword and no value (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: The versions and the names

- **WHEN** the test `the_schemas_versions_and_names_are_weirs` reads the versions and the names that flume-events gives, and the files of the pinned copy's `stores/flume/`
- **THEN** the versions are 1 to 9, and the names are `v<N>.<Name>` of each file `<Name>.schema.json` of `stores/flume/v<N>/` but `shared.schema.json`, by version and then by name

#### Scenario: Each example passes the check, and a value past its file is refused

- **WHEN** the test `the_check_holds_each_limit_and_format` checks each example of each event, a `PlaceLaunched` whose repository is `/Users/a/atlas`, and a name of no event
- **THEN** each example passes, the launch is refused naming `/repository` and `pattern` and not `/Users/a/atlas`, and the name is refused, named

### Requirement: flume-events gives its store as the cloud speaks it

`flume-events` SHALL give, as the versions that flume writes, each version that the pinned set holds, as weir's generated Rust lists them, and SHALL list none by hand. It SHALL give each event that names its maker with the field that names it, as the cloud names them (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`, `an-event-that-names-its-maker-is-pushed-by-its-maker`). It SHALL name the version of a delivery's events and that of a host's decline.

#### Scenario: The spoken versions and the maker of a move

- **WHEN** the test `the_store_as_the_cloud_speaks_it` reads the versions, the makers, the version of a delivery's events and the version of a decline that flume-events gives
- **THEN** the versions are those of the folders of the pinned copy's `stores/flume/`, the version of a delivery's events is 4 and that of a decline 5, each among them, and the makers are the field `by` of `v1.MoveMade` and of `v9.MoveSigned`, which each one's schema requires

### Requirement: flume-events names each maker's event by its generated type

`flume-events` SHALL take the name of each event that names its maker from the event's generated type, and a test SHALL hold the list of makers to the definition with the check (`an-event-that-names-its-maker-is-pushed-by-its-maker`, `a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The makers held to the definition

- **WHEN** the test `the_makers_are_held_to_the_definition` checks the names of the makers' events as read
- **THEN** the makers are the field `by` of `v1.MoveMade` and of `v9.MoveSigned`, and the check names nothing

## ADDED Requirements

### Requirement: A place's launch is made in version 3 and a run's start in version 8

flume-events SHALL make a place's launch as `v3.PlaceLaunched`, with its stream and priority, and a run's start as `v8.StageStarted`, whose `runs` is `agent` or `command`. It SHALL make neither `v1.PlaceLaunched` nor `v1.StageStarted` (`version-three-of-flumes-store-holds-each-places-stream-priority-and-waits`).

#### Scenario: A launch and two starts made

- **WHEN** the test `a_launch_and_a_runs_start_are_made_in_their_newest_versions` makes the launch of a place in `work` at priority 5, the start of an agent's run and the start of a command's run
- **THEN** they are `v3.PlaceLaunched` holding `work` and 5, `v8.StageStarted` whose `runs` is `agent`, and `v8.StageStarted` whose `runs` is `command`, and each passes its check

#### Scenario: A launch read from version 1

- **WHEN** the same test asks for the launch event of a place folded from a `v1.PlaceLaunched`, which holds no stream
- **THEN** it is given none

### Requirement: The events of version 1 that a store holds are still read

The fold SHALL read `v1.PlaceLaunched` and `v1.StageStarted` beside `v3.PlaceLaunched` and `v8.StageStarted`, each giving the same facts of its place, so that a store's log, which is only added to, stays readable whole. A launch of version 1 SHALL give no stream and no priority.

#### Scenario: A stage's runs across the two versions

- **WHEN** the test `a_stages_runs_fold_across_versions_one_and_eight` folds a `v1.PlaceLaunched`, a `v1.StageStarted` of run 1 with its end, and a `v8.StageStarted` of run 2, and then offers the guard run 2 again and run 4
- **THEN** the place gives the stage's runs 1 and 2 in order, run 2 again is dropped as a repeat, and run 4 is refused naming the place, the stage and the run

### Requirement: A signed move is known and changes no place

flume SHALL know `v9.MoveSigned`, a member's signed claim of a move, and SHALL do nothing of it: it does the move from its `v1.MoveMade`. The fold SHALL change no place for it, and the guard SHALL pass it.

#### Scenario: A signed move beside its move

- **WHEN** the test `a_signed_move_changes_no_place` folds a place's launch, its question and a `v1.MoveMade`, and then the `v9.MoveSigned` of that move
- **THEN** the event names its place, the guard passes it, and the places before and after it are equal
