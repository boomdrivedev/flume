# Spec Delta

## ADDED Requirements

### Requirement: Version 4 holds the capacity with its waiting stages and the versions the cloud speaks

Version 4 SHALL hold two messages. `Capacity`, which flume host sends, SHALL name the permission `boomdrive.host.report` and require `running`, `bound`, `room` and `streams`, each stream requiring `name`, `priority`, `running`, `bound`, `room` and `waiting`. `Spoken`, which the cloud sends, SHALL name `boomdrive.account.write` and require `versions`. Versions 1, 2 and 3 SHALL keep their files as they are (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: The two messages and their permissions

- **WHEN** the test `version_four_holds_the_capacity_and_the_spoken_versions` reads version 4 through `weir_schema` in a store's form
- **THEN** weir refuses nothing, version 4 holds `v4.Capacity` and `v4.Spoken` and no other message, `v4.Capacity` names `boomdrive.host.report` and requires `running`, `bound`, `room` and `streams`, each stream requires `name`, `priority`, `running`, `bound`, `room` and `waiting`, and `v4.Spoken` names `boomdrive.account.write` and requires `versions`

#### Scenario: Versions 1, 2 and 3 as they were

- **WHEN** the tests `version_one_holds_the_capacity_alone`, `version_two_holds_the_drives_and_the_repositories` and `version_three_holds_the_drives_repositories` read versions 1, 2 and 3
- **THEN** each holds the messages it held before, as before

### Requirement: Version 4's host and streams take version 1's forms

In `v4.Capacity`, the host's and each stream's `running`, `bound`, `room` and `priority`, and each stream's `name`, SHALL take version 1's forms and ranges, and `streams` SHALL hold at most 16 streams.

#### Scenario: Instances that read

- **WHEN** instances of `v4.Capacity` with a bound of 4, 4 running and a room of 0 and one stream the same, one whose bound and room are null with a stream of priority -5, one whose every number is 9007199254740991, and one of 16 streams with one named in 64 characters, each stream's `waiting` empty, are checked against its JSON Schema
- **THEN** the schema takes each

#### Scenario: Instances that do not read

- **WHEN** instances of `v4.Capacity` that differ from a taken one in one value each, a bound of 0, a room of -1, a priority of 1.5, a running of 9007199254740992, 17 streams, a stream named in 65 characters and a stream named by the empty string, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: A waiting stage names its place, its stage, its place in line and the room it lacks

Each stream's `waiting` SHALL hold at most 64 stages, possibly none. Each SHALL require `place`, a place's id in flume's store, 32 lowercase hexadecimal digits; `stage`, a string of 1 to 300 characters; `line`, an integer of 1 to 9007199254740991; and `lacks`, one of `host`, `stream`, `label` and `pool`. The JSON Schema SHALL say nothing of the stages' order or of two that give the same line.

#### Scenario: Waiting stages that read

- **WHEN** instances of `v4.Capacity` whose stream waits on 64 stages, one whose stage is 300 characters and whose line is 9007199254740991, and one whose stream's stages each lack one of `host`, `stream`, `label` and `pool`, are checked against its JSON Schema
- **THEN** the schema takes each

#### Scenario: Waiting stages that do not read

- **WHEN** instances of `v4.Capacity` whose stream waits on 65 stages, and whose one waiting stage has a place of 31 digits, a place holding `A`, an empty stage, a stage of 301 characters, a line of 0, a line of 1.5, or lacks `kept-free`, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: The spoken versions are a list of versions of the socket

`versions` SHALL hold at most 64 integers, each of 1 to 9007199254740991, and MAY be empty. The JSON Schema SHALL say nothing of a version given twice, and `flume host` SHALL take the list as a set, folding a repeat into one and never refusing the list for it.

#### Scenario: Versions that read

- **WHEN** instances of `v4.Spoken` naming 1, 2, 3 and 4, naming none, naming 64 versions, and naming 4 twice, are checked against its JSON Schema
- **THEN** the schema takes each

#### Scenario: Versions that do not read

- **WHEN** instances of `v4.Spoken` naming 65 versions, a version of 0, a version of 1.5, a version of 9007199254740992, and a version given as the string `"4"`, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: Version 4's messages hold no field their schema does not name

`v4.Capacity`, each of its streams, each waiting stage, and `v4.Spoken` SHALL be closed: a field that the schema does not name SHALL be refused, and so SHALL a message that lacks a field it requires.

#### Scenario: A field beside a message's, a stream's or a stage's

- **WHEN** an instance of `v4.Capacity` with a field `host` beside its own, one whose stream holds a field `labels`, one whose waiting stage holds a field `label`, one whose stream lacks `waiting`, one whose waiting stage lacks `line`, an instance of `v4.Spoken` with a field `account` beside its own, and one that lacks `versions` are checked against their JSON Schema
- **THEN** the schema refuses each

### Requirement: Version 4's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v4.rs` beside `v1.rs`, `v2.rs` and `v3.rs`, each as weir's generator writes it from the socket's schema, and the crate SHALL give `flume_host_socket::v4` beside `v1`, `v2` and `v3`.

#### Scenario: Alike with version 4

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the socket's schema and its Rust folder
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs`, `v2.rs`, `v3.rs` and `v4.rs`

#### Scenario: Each example of version 4

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the socket's schema
- **THEN** `v4.Capacity` gives at least two examples, one whose streams wait on no stage and one whose stream waits on stages that lack each of `host`, `stream`, `label` and `pool`, `v4.Spoken` gives at least one, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

## MODIFIED Requirements

### Requirement: The socket's check is weir's generated check

`flume-host-socket` SHALL give the check of a message's arguments against its version that weir's generated Rust gives from the socket's schema, each version's files held in the build, and SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the message's file, fetch nothing, and refuse naming each place and keyword and no value, or naming a name that is no message's (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Each example passes, and a message past its file is refused

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, a `v3.DriveRepositories` naming `flume`, a `v4.Capacity` whose stream's first waiting stage has a line of 0, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, the name `flume` is refused naming `v3.DriveRepositories`, `/repositories/0` and `pattern`, the line of 0 is refused naming `v4.Capacity`, `/streams/0/waiting/0/line` and `minimum`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1, 2, 3 and 4, and the names are `v1.Capacity`, `v2.Drives`, `v2.Repositories`, `v3.DriveRepositories`, `v4.Capacity` and `v4.Spoken`
