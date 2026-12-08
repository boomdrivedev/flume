## ADDED Requirements

### Requirement: Version 3 holds a place's stream, its priority and its waits for room

Version 3 SHALL hold `PlaceLaunched`, `PlacePriorityChanged`, `RoomWaitBegan` and `RoomWaitEnded`, each naming `boomdrive.host.report` and carrying `place` and `lease` as version 1 gives them, and a `shared.schema.json` of its own. Versions 1 and 2 SHALL keep their trees (`flumes-store-records-each-wait-for-room-and-each-priority`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: Version 3's events and their permission

- **WHEN** the test `version_three_holds_each_event_with_its_permission` reads version 3
- **THEN** it holds those four events and no other, each names `boomdrive.host.report` and requires `place` and `lease`, and versions 1 and 2 hold the events they held

### Requirement: Version 3's PlaceLaunched holds the launch's facts, its stream and its priority

`v3.PlaceLaunched` SHALL hold version 1's eight fields, `stream` and `priority`, and no other field. `stream` SHALL be the stream's name, 1 to 64 characters, and `priority` an integer from -9007199254740991 to 9007199254740991.

#### Scenario: A launch with its stream and priority

- **WHEN** the test `version_three_place_launched_holds_its_stream_and_priority` reads version 3's `PlaceLaunched` and holds its examples to it
- **THEN** it requires exactly those ten fields, each example passes, a priority of -3 is taken, an instance with no `stream`, an empty stream, a stream of 65 characters or a priority of -9007199254740992 is refused, and version 1's `PlaceLaunched` still refuses `stream`

### Requirement: PlacePriorityChanged holds a change of a place's priority

`PlacePriorityChanged` SHALL hold `place`, `lease`, `priority` and `changed_at`, and no other field. `priority` SHALL be the place's new priority, an integer from -9007199254740991 to 9007199254740991, and `changed_at` the time flume took the change.

#### Scenario: A change of priority

- **WHEN** the test `place_priority_changed_holds_the_new_priority` reads `PlacePriorityChanged`'s schema and holds its examples to it
- **THEN** it requires exactly those four fields, each example passes, and an instance whose priority is `"high"`, one that holds a `stream`, and one that names its time `at` are each refused

### Requirement: RoomWaitBegan holds a wait's stage and when flume first read it

`RoomWaitBegan` SHALL hold `place`, `lease`, `stage` and `began_at`, and no other field. `stage` SHALL be the stage's name, 1 to 300 characters, as `StageStarted` gives it, and `began_at` the time flume first read the wait. It SHALL hold neither its place's stream nor its priority, nor the stage's place among the stages that wait.

#### Scenario: A wait's begin

- **WHEN** the test `room_wait_began_holds_its_stage_and_its_time` reads `RoomWaitBegan`'s schema and holds its examples to it
- **THEN** it requires exactly those four fields, each example passes, and an instance whose stage is empty, and one that holds a `stream`, a `priority` or a `line`, are each refused

### Requirement: RoomWaitEnded holds a wait's stage and when it ended

`RoomWaitEnded` SHALL hold `place`, `lease`, `stage` and `ended_at`, and no other field. `stage` SHALL name the stage whose wait for room ended, and `ended_at` the time flume read the end.

#### Scenario: A wait's end

- **WHEN** the test `room_wait_ended_holds_its_stage_and_its_time` reads `RoomWaitEnded`'s schema and holds its examples to it
- **THEN** it requires exactly those four fields, each example passes, and an instance that holds a `began_at`, and one whose stage is empty, are each refused

## MODIFIED Requirements

### Requirement: flume's store's schema is one folder in weir's form

flume's repository SHALL hold its store's schema at `crates/flume-events/schema/`, one folder for each version, in the form that weir reads (`each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`). weir SHALL read it with no refusal.

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads `crates/flume-events/schema/` through `weir_schema`
- **THEN** weir refuses nothing, and reads versions 1, 2 and 3

### Requirement: The events are one enum with their names

`flume-events` SHALL give the `Event` that weir's generator writes, one value for each event of each version, which gives the event's name, `v<N>.<Name>`, its version and its arguments, and which reads back from a name and its arguments only once they pass their version's check. A name that is no event's SHALL be refused, naming it, and so SHALL arguments that the version refuses. flume-events SHALL write no list of its events (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: An event round trips by its name

- **WHEN** the test `each_event_reads_back_from_its_name_and_its_json` writes each example as a name and its arguments and reads it back
- **THEN** each reads back as the same event, `v2.StageEnded`, `v3.PlaceLaunched` and `v3.RoomWaitBegan` among them, with the version its name gives and a LiveStore input of its name and its arguments, and the names `v1.PlaceMoved`, `v2.PlaceLaunched` and `v3.StageEnded` are refused, named

#### Scenario: Arguments past a limit are refused at the read

- **WHEN** the test `an_event_past_its_schema_is_refused_at_its_read` reads a `v1.QuestionAsked` whose words are 8001 characters and a `v1.MoveMade` whose `made_at` is `soon`
- **THEN** the first is refused naming `v1.QuestionAsked`, `/words` and `maxLength`, the second naming `v1.MoveMade`, `/made_at` and `format`, and neither refusal holds the words or `soon`

### Requirement: Each integer is at most 2^53 − 1

Each integer of each version SHALL give `maximum` 9007199254740991, the greatest integer JavaScript holds exactly, set in place in versions 1 and 2, which the cloud speaks, with no new version (the user, 2026-12-07: "Allow it: whole numbers in formats the cloud reads get the limit it keeps"; `a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: The greatest integer and the next

- **WHEN** the test `each_integer_is_at_most_the_greatest_javascript_holds` reads each file of versions 1, 2 and 3 and holds instances to their events' schemas
- **THEN** each integer of each file gives that `maximum`, a lease of 9007199254740991 is taken, and a lease, a lease's number, a run, version 2's end and version 3's priority of 9007199254740992 are each refused

### Requirement: The schema's versions, names and check are weir's generated Rust

`flume-events` SHALL give the versions of its schema, each event's name and the check of an event's arguments against its version, as weir's generated Rust gives them from `schema/`, each version's files held in the build. It SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the event's file, fetch nothing, and refuse naming each place and keyword and no value (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: The versions and the names

- **WHEN** the test `the_schemas_versions_and_names_are_weirs` reads the versions and the names that flume-events gives, and the files of `schema/`
- **THEN** the versions are 1, 2 and 3, and the names are `v<N>.<Name>` of each file `<Name>.schema.json` of `schema/v<N>/` but `shared.schema.json`, by version and then by name

#### Scenario: Each example passes the check, and a value past its file is refused

- **WHEN** the test `the_check_holds_each_limit_and_format` checks each example of each event, a `PlaceLaunched` whose repository is `/Users/a/atlas`, and a name of no event
- **THEN** each example passes, the launch is refused naming `/repository` and `pattern` and not `/Users/a/atlas`, and the name is refused, named
