# drive-store-schema Specification

## Purpose
flume's store's schema: the public JSON Schema of the events of flume's store for a drive, one folder for each version in weir's form, each event with its one permission, and the Rust that weir's generator writes from it, held alike by a test.

## Requirements

### Requirement: flume's store's schema is one folder in weir's form

flume's repository SHALL hold its store's schema at `crates/flume-events/schema/`, one folder for each version, in the form that weir reads (`each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`). weir SHALL read it with no refusal.

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads `crates/flume-events/schema/` through `weir_schema`
- **THEN** weir refuses nothing, and reads version 1

### Requirement: The Rust is what weir's generator writes from the schema

`crates/flume-events/src/generated/` SHALL hold the Rust that `weir schema gen` writes from the schema, byte for byte, at the revision of weir that flume's other weir crates take. A test SHALL fail, naming each file, where a file differs, is missing, or names no version (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Alike

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the schema and the Rust folder
- **THEN** it finds no difference

#### Scenario: A file changed by hand

- **WHEN** one byte of `src/generated/v1.rs` differs from what weir writes
- **THEN** the test fails, naming `v1.rs`

### Requirement: Version 1 holds a place's events

Version 1 SHALL hold `PlaceLaunched`, `PlaceEnded`, `StageChanged`, `QuestionAsked`, `QuestionAnswered` and `EndRecorded`, each naming the permission `boomdrive.host.report`. Each SHALL carry `place`, a place's id of 32 hexadecimal digits, and `lease`, a launch's id with a lease's number of at least 1, or null.

#### Scenario: A place's events and their permission

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** each of the six events is there, each names `boomdrive.host.report`, each requires `place` and `lease`, and neither `PlacePhaseChanged` nor `PlaceRemoved` is there

### Requirement: Version 1 holds a launch's offer and lease and a live control

Version 1 SHALL hold `LaunchOffered`, naming `boomdrive.launch.offer`, with the launch's id, the lease's number and its expiry; `LeaseTaken`, naming `boomdrive.host.report`, with the launch, the lease's number and the place; `LiveControlAsked`, naming `boomdrive.hosts.manage`; and `LiveControlAnswered`, naming `boomdrive.host.report`.

#### Scenario: The other events and their permissions

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** `LaunchOffered` names `boomdrive.launch.offer` and requires `launch`, `lease` and `expires_at`; `LeaseTaken` names `boomdrive.host.report`; `LiveControlAsked` names `boomdrive.hosts.manage`; and `LiveControlAnswered` names `boomdrive.host.report`

### Requirement: A live control is one act of five

`LiveControlAsked` SHALL carry the control's id and one act, tagged by `act`: `pause`, `resume` or `drain` a stream by its name, `reprioritise` a place to a priority, or `move` a place's agent to a stream.

#### Scenario: An act that is none of the five

- **WHEN** an instance of `LiveControlAsked` names the act `restart` and is checked against its JSON Schema
- **THEN** the schema refuses it

### Requirement: No event carries a path or a repository's content

No event of the schema SHALL carry a path on the host, a file of a repository, a prompt or a terminal's bytes. A repository SHALL be named by its `owner/name` alone (`a-tools-store-holds-no-repository-content`).

#### Scenario: A repository by its name

- **WHEN** an instance of `PlaceLaunched` names its repository `/Users/a/atlas`
- **THEN** the schema refuses it, and `madswan/atlas` is taken

### Requirement: Each example reads through its type and its schema

Each event's file SHALL give at least one example. Each example SHALL pass its JSON Schema, and SHALL read through the event's generated Rust type and write back as the same JSON.

#### Scenario: Each example

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs
- **THEN** each event gives an example, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

### Requirement: The events are one enum with their names

`flume-events` SHALL give one value for each event of each version, which gives the event's name, `v<N>.<Name>`, and its JSON, and which reads back from a name and its JSON. A name that is no event's SHALL be refused, naming it.

#### Scenario: An event round trips by its name

- **WHEN** the test `each_event_reads_back_from_its_name_and_its_json` writes each example as a name and JSON and reads it back
- **THEN** each reads back as the same event, and the name `v1.PlaceMoved` is refused, named

### Requirement: PlaceLaunched holds the launch's facts alone

`PlaceLaunched` SHALL hold `place`, `lease`, `name`, `kind`, `repository`, `branch`, `base` and `at`, and no other field. `kind` SHALL be the kind's identity as its source spells it, `repository` the repository's `owner/name` or null, and `at` the launch's time in RFC 3339 (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A launch's facts

- **WHEN** the test `place_launched_holds_the_launchs_facts_alone` reads `PlaceLaunched`'s schema and holds its examples to it
- **THEN** it requires exactly those eight fields, each example passes, and an instance that adds `stream` is refused

### Requirement: PlaceEnded holds the work's end

`PlaceEnded` SHALL hold `place`, `lease`, `word`, `commit` and `at`, and no other field. `word` SHALL be one of `landed`, `dropped`, `done` and `refused`; `commit` the landed commit by its id, or null; and `at` the time flume read or took the end.

#### Scenario: An end's facts

- **WHEN** the test `place_ended_holds_the_works_end` reads `PlaceEnded`'s schema and holds its examples to it
- **THEN** it requires exactly those five fields, each example passes, and an instance whose word is `gone` is refused
