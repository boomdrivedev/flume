## ADDED Requirements

### Requirement: Version 2 holds a failed run's end

Version 2 SHALL hold `StageEnded` alone, naming `boomdrive.host.report`, with version 1's fields and an `outcome` of version 1's five or `failed`, and a `shared.schema.json` of its own. Version 1 SHALL keep its tree, which the cloud speaks (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: A failed run's end

- **WHEN** the test `version_two_holds_a_failed_runs_end` reads version 2's `StageEnded` and holds its examples to it, and holds an instance whose outcome is `failed` to version 1's
- **THEN** version 2 holds that one event, requires exactly version 1's five fields, takes `failed` and each of version 1's outcomes, refuses `stuck`, and version 1 refuses `failed`

## MODIFIED Requirements

### Requirement: flume's store's schema is one folder in weir's form

flume's repository SHALL hold its store's schema at `crates/flume-events/schema/`, one folder for each version, in the form that weir reads (`each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`). weir SHALL read it with no refusal.

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads `crates/flume-events/schema/` through `weir_schema`
- **THEN** weir refuses nothing, and reads versions 1 and 2

### Requirement: The events are one enum with their names

`flume-events` SHALL give one value for each event of each version, which gives the event's name, `v<N>.<Name>`, and its JSON, and which reads back from a name and its JSON. A name that is no event's SHALL be refused, naming it.

#### Scenario: An event round trips by its name

- **WHEN** the test `each_event_reads_back_from_its_name_and_its_json` writes each example as a name and JSON and reads it back
- **THEN** each reads back as the same event, `v2.StageEnded` among them, and the names `v1.PlaceMoved` and `v2.PlaceLaunched` are refused, named
