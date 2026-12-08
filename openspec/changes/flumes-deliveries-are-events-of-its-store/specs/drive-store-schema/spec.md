## ADDED Requirements

### Requirement: Version 4 holds a delivery's four events

Version 4 SHALL hold `Delivery`, `Handover`, `Confirmation` and `Known`, the four events of weir's delivery form, each naming `boomdrive.host.report`, and a `shared.schema.json` of its own. None SHALL carry `place` or `lease`. Versions 1, 2 and 3 SHALL keep their trees (`a-deliverys-records-name-four-formats`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: Version 4's events and their permission

- **WHEN** the test `version_four_holds_a_deliverys_four_events` reads version 4
- **THEN** it holds those four events and no other, each names `boomdrive.host.report` and requires `format`, none names `place` or `lease`, and versions 1, 2 and 3 hold the events they held

### Requirement: Version 4's Delivery holds a delivery as weir spells it

`v4.Delivery` SHALL hold `format`, the constant `weir-delivery/3`, `key`, `readers`, `message`, `recorded_at` and `expires_at`, and no other field and no number. `key` SHALL be 1 to 512 characters, each reader 1 to 200 and at least one, none twice, `message` 1 to 12000, and each time RFC 3339 (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: A delivery's fields

- **WHEN** the test `version_four_delivery_holds_weirs_fields` reads `v4.Delivery`'s schema and holds its examples to it
- **THEN** it requires exactly those six fields, each example passes, and an instance with a `number`, with no reader, with a reader named twice, with a `format` of `weir-delivery/2` or with an empty message is each refused

### Requirement: Version 4's Handover, Confirmation and Known hold their fields as weir spells them

`v4.Handover` SHALL hold `format` `weir-handover/1`, `key`, `reader`, `by` and `at`; `v4.Confirmation` `format` `weir-confirmation/3`, `key`, `reader` and `at`, and no number; and `v4.Known` `format` `weir-known/1`, `reader` and `known_at`. Each SHALL hold no other field. `by` SHALL be 1 to 32 lowercase letters and hyphens (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: A hand-over, a confirm and a known name

- **WHEN** the test `version_four_handover_confirmation_and_known_hold_weirs_fields` reads the three schemas and holds their examples to them
- **THEN** each requires exactly its fields, each example passes, a `v4.Confirmation` with a `number` and a `v4.Handover` whose `by` is `Notice` are refused, and a `v4.Known` with a `key` is refused

### Requirement: Each example of version 4 reads through weir-delivery

Each example of version 4's events SHALL read through `weir-delivery`'s JSON as the event it names, and write back through it as the same JSON, so a field that the schema adds, renames or leaves out fails the test (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: Each example through weir's reader

- **WHEN** the test `version_four_examples_read_through_weir_delivery` reads each example of version 4 through `weir_delivery::json` and writes it back
- **THEN** each reads as a `Delivery`, `Handover`, `Confirmation` or `Known` as its event's name says, and writes back as the same JSON

## MODIFIED Requirements

### Requirement: flume's store's schema is one folder in weir's form

flume's repository SHALL hold its store's schema at `crates/flume-events/schema/`, one folder for each version, in the form that weir reads (`each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`). weir SHALL read it with no refusal.

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads `crates/flume-events/schema/` through `weir_schema`
- **THEN** weir refuses nothing, and reads versions 1, 2, 3 and 4

### Requirement: The schema's versions, names and check are weir's generated Rust

`flume-events` SHALL give the versions of its schema, each event's name and the check of an event's arguments against its version, as weir's generated Rust gives them from `schema/`, each version's files held in the build. It SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the event's file, fetch nothing, and refuse naming each place and keyword and no value (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: The versions and the names

- **WHEN** the test `the_schemas_versions_and_names_are_weirs` reads the versions and the names that flume-events gives, and the files of `schema/`
- **THEN** the versions are 1, 2, 3 and 4, and the names are `v<N>.<Name>` of each file `<Name>.schema.json` of `schema/v<N>/` but `shared.schema.json`, by version and then by name

#### Scenario: Each example passes the check, and a value past its file is refused

- **WHEN** the test `the_check_holds_each_limit_and_format` checks each example of each event, a `PlaceLaunched` whose repository is `/Users/a/atlas`, and a name of no event
- **THEN** each example passes, the launch is refused naming `/repository` and `pattern` and not `/Users/a/atlas`, and the name is refused, named
