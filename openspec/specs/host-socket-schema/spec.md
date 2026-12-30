# host-socket-schema Specification

## Purpose
The schema of flume host's socket: the public JSON Schema of the messages that flume host sends on its host's socket, one folder for each version in weir's form, each message with its one permission, and the Rust that weir's generator writes from it, held alike by a test.

## Requirements

### Requirement: The socket's Rust is what weir's generator writes from its schema

`crates/flume-host-socket/src/generated/` SHALL hold the Rust that `weir schema gen` writes from the pinned copy's `sockets/flume-host/`, byte for byte, at the revision of weir that flume's other weir crates take. `host-socket:schema-generated`, in the gate, SHALL fail naming each file that differs, is missing or names no version, and SHALL fail naming `FLUME_PUBLISHED_SCHEMAS` where it is unset (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Alike

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with that folder and the crate's Rust folder
- **THEN** it finds no difference

#### Scenario: A file changed by hand

- **WHEN** one byte of a copy of `src/generated/v1.rs` differs from what weir writes
- **THEN** the test names `v1.rs`, and no other file

#### Scenario: No pinned copy named

- **WHEN** the test `the_check_names_the_variable_where_it_is_unset` runs the check of `examples/schema-generated` with `FLUME_PUBLISHED_SCHEMAS` given as unset, and then as empty
- **THEN** each fails naming `FLUME_PUBLISHED_SCHEMAS` and the devenv shell, and checks nothing

### Requirement: Version 1 holds the host's capacity alone

Version 1 SHALL hold one message, `Capacity`, which SHALL name the permission `boomdrive.host.report` and require the host's `running`, `bound` and `room`, and `streams`. Each stream SHALL require its `name`, `priority`, `running`, `bound` and `room`.

#### Scenario: The capacity and its permission

- **WHEN** the test `version_one_holds_the_capacity_alone` reads version 1 through `weir_schema`
- **THEN** version 1 holds `v1.Capacity` and no other message, it names `boomdrive.host.report`, it requires `running`, `bound`, `room` and `streams`, and each stream requires `name`, `priority`, `running`, `bound` and `room`

### Requirement: A count, a bound, a room and a priority are integers in their ranges

Agents running SHALL be an integer of 0 or more. A bound SHALL be an integer of 1 or more, or null for unbounded. A room, the agents that may still start, SHALL be an integer of 0 or more, or null for unbounded. A priority SHALL be an integer. Each SHALL be at most 9007199254740991, 2^53 − 1 (`a-stores-schema-gives-only-limits-both-ends-check`), and each SHALL hold so for the host and for each stream.

#### Scenario: A full host

- **WHEN** an instance of `Capacity` with a bound of 4, 4 running and a room of 0, whose one stream has the same, is checked against its JSON Schema
- **THEN** the schema takes it

#### Scenario: An unbounded host

- **WHEN** an instance of `Capacity` whose bound and room are null, with a stream of priority -5 whose bound and room are null, is checked against its JSON Schema
- **THEN** the schema takes it

#### Scenario: The greatest of each

- **WHEN** an instance of `Capacity` whose running, bound and room, and its one stream's priority, running, bound and room, are each 9007199254740991, is checked against its JSON Schema
- **THEN** the schema takes it

#### Scenario: A number out of its range

- **WHEN** instances of `Capacity` that differ from a taken one in one value each, a bound of 0, a room of -1, a stream's running of -1, a stream's bound of 0, a priority of 1.5, a running of 9007199254740992, and a stream's priority of 9007199254740992, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: A capacity holds at most 16 streams, each named in 1 to 64 characters

`streams` SHALL hold at most 16 streams. Each stream's name SHALL be 1 to 64 characters.

#### Scenario: The most streams and the longest name

- **WHEN** an instance of `Capacity` with 16 streams, one named in 64 characters, is checked against its JSON Schema
- **THEN** the schema takes it

#### Scenario: Too many streams or a name out of its length

- **WHEN** an instance of `Capacity` with 17 streams, one with a stream named in 65 characters, and one with a stream named by the empty string are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: A capacity holds no field its schema does not name

`Capacity` and each of its streams SHALL be closed: the schema SHALL refuse a field that it does not name, and a capacity that lacks a field it requires. The generated Rust type SHALL read past a field that the schema does not name (`a-reader-ignores-properties-its-pinned-set-lacks`), and SHALL refuse a message that lacks a required field.

#### Scenario: A field beside the capacity's or a stream's

- **WHEN** an instance of `Capacity` with a field `host` beside its own, one whose stream holds a field `labels`, and one that lacks `streams` are checked against its JSON Schema
- **THEN** the schema refuses each, and the generated type reads each that holds a field beside its own and refuses each that lacks one

### Requirement: Each example of the socket reads through its type and its schema

Each message's file SHALL give at least one example. Each example SHALL pass its JSON Schema, and SHALL read through the message's generated Rust type and write back as the same JSON.

#### Scenario: Each example

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the socket's schema
- **THEN** each message gives an example, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

### Requirement: Version 2 holds the account's drives and a drive's repositories

Version 2 SHALL hold two messages. `Drives`, which the cloud sends, SHALL name the permission `boomdrive.account.write` and require `drives`, each drive requiring its `id` and holding at most its `name`. `Repositories`, which flume host sends, SHALL name the permission `boomdrive.host.report` and require `drive` and `repositories`. Version 1 SHALL keep its files as they are but for each integer's `maximum`.

#### Scenario: The two messages and their permissions

- **WHEN** the test `version_two_holds_the_drives_and_the_repositories` reads version 2 through `weir_schema` in a store's form
- **THEN** weir refuses nothing, version 2 holds `v2.Drives` and `v2.Repositories` and no other message, `v2.Drives` names `boomdrive.account.write` and requires `drives`, each drive requires `id`, and `v2.Repositories` names `boomdrive.host.report` and requires `drive` and `repositories`

#### Scenario: Version 1 as it was

- **WHEN** the test `version_one_holds_the_capacity_alone` reads version 1
- **THEN** version 1 holds `v1.Capacity` alone, as before

### Requirement: A drive's id and name are text of their lengths

A drive's `id`, in `Drives` and in `Repositories`, SHALL be a string of 1 to 128 characters. A drive's `name` SHALL be a string of 1 to 64 characters, the cloud's bound on a drive's name, and MAY be left out. `drives` SHALL hold at most 256 drives.

#### Scenario: The longest id and name

- **WHEN** an instance of `Drives` with 256 drives, one with an id of 128 characters and a name of 64, and one with no name, is checked against its JSON Schema
- **THEN** the schema takes it

#### Scenario: An id or a name out of its length

- **WHEN** instances of `Drives` with 257 drives, with a drive whose id is empty, one whose id is 129 characters, one whose name is empty and one whose name is 65 characters, and an instance of `Repositories` whose drive is empty, are checked against their JSON Schema
- **THEN** the schema refuses each

### Requirement: A drive's repositories are names of an owner and a repository, each once

`repositories` SHALL hold at most 512 names, and MAY be empty. Each name SHALL be `<owner>/<name>`: an owner of 1 to 39 characters, letters, digits and `-`, that begins with a letter or a digit, then `/`, then a name of 1 to 100 characters, letters, digits, `.`, `_` and `-`. The JSON Schema SHALL say nothing of a name given twice. `flume host` SHALL send each name once, and a receiver SHALL take the list as a set, folding a repeat into one and never refusing the list for it.

#### Scenario: Names that read

- **WHEN** instances of `Repositories` naming `boomdrivedev/flume`, `madswan-dev/website` and `a/.github`, one naming 512 names, and one naming none, are checked against its JSON Schema
- **THEN** the schema takes each

#### Scenario: Names that do not read

- **WHEN** instances of `Repositories` naming `flume`, `-a/b`, `a/b/c`, `a/b c`, an owner of 40 characters, a name of 101 characters, and 513 names, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: Version 2's messages hold no field their schema does not name

`Drives`, each of its drives, and `Repositories` SHALL be closed: the schema SHALL refuse a field that it does not name, and a message that lacks a field it requires. The generated Rust type SHALL read past a field that the schema does not name (`a-reader-ignores-properties-its-pinned-set-lacks`), and SHALL refuse a message that lacks a required field.

#### Scenario: A field beside a message's or a drive's

- **WHEN** an instance of `Drives` with a field `account` beside its own, one whose drive holds a field `repositories`, one that lacks `drives`, an instance of `Repositories` with a field `host` beside its own, and one that lacks `repositories` are checked against their JSON Schema
- **THEN** the schema refuses each, and the generated type reads each that holds a field beside its own and refuses each that lacks one

### Requirement: Version 2's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v2.rs` beside `v1.rs`, each as weir's generator writes it from the socket's schema, and the crate SHALL give `flume_host_socket::v2` beside `v1`.

#### Scenario: Alike with version 2

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the socket's schema and its Rust folder
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs` and `v2.rs`

#### Scenario: Each example of version 2

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the socket's schema
- **THEN** `v2.Drives` and `v2.Repositories` each give an example, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

### Requirement: The socket's check is weir's generated check

`flume-host-socket` SHALL give the check of a message's arguments against its version that weir's generated Rust gives from the socket's schema, each version's files held in the build, and SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the message's file, fetch nothing, and refuse naming each place and keyword and no value, or naming a name that is no message's (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Each example passes, and a message past its file is refused

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, a `v3.DriveRepositories` naming `flume`, a `v4.Capacity` whose stream's first waiting stage has a line of 0, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, the name `flume` is refused naming `v3.DriveRepositories`, `/repositories/0` and `pattern`, the line of 0 is refused naming `v4.Capacity`, `/streams/0/waiting/0/line` and `minimum`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1 to 10, and the names are `v1.Capacity`, `v2.Drives`, `v2.Repositories`, `v3.DriveRepositories`, `v4.Capacity`, `v4.Spoken`, `v5.Versions`, `v6.DriveFollows`, `v7.DriveFollows`, `v8.DrivePhases`, `v8.Drives`, `v9.Kinds`, `v10.Amendment`, `v10.AmendmentAnswered`, `v10.Amendments`, `v10.RelayAsked`, `v10.RelayEnded`, `v10.RelayKeys`, `v10.RelayLeft`, `v10.RelayOffered`, `v10.RelayRefused`, `v10.RelayScreen` and `v10.Terminals`

### Requirement: Version 3 holds one drive's registered repositories

Version 3 SHALL hold one message, `DriveRepositories`, which the cloud sends. It SHALL name the permission `boomdrive.account.write` and require `drive` and `repositories`. Versions 1 and 2 SHALL keep their files as they are (`flume-hosts-socket-version-3-carries-each-drives-registered-repositories`; `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: The message and its permission

- **WHEN** the test `version_three_holds_the_drives_repositories` reads version 3 through `weir_schema` in a store's form
- **THEN** weir refuses nothing, version 3 holds `v3.DriveRepositories` and no other message, it names `boomdrive.account.write`, and it requires `drive` and `repositories`

#### Scenario: Versions 1 and 2 as they were

- **WHEN** the tests `version_one_holds_the_capacity_alone` and `version_two_holds_the_drives_and_the_repositories` read versions 1 and 2
- **THEN** each holds the messages it held before, as before

### Requirement: Version 3's drive and repositories take version 2's forms

In `DriveRepositories`, `drive` SHALL be a drive's id as version 2 gives it, a string of 1 to 128 characters, and `repositories` SHALL hold at most 512 names, possibly none, each `<owner>/<name>` as version 2's `Repositories` reads it. The JSON Schema SHALL say nothing of a name given twice, and `flume host` SHALL take the list as a set, folding a repeat into one and never refusing the list for it.

#### Scenario: Instances that read

- **WHEN** instances of `DriveRepositories` naming `boomdrivedev/flume`, `madswan-dev/website` and `a/.github`, one naming 512 names, one naming none, and one whose drive's id is 128 characters, are checked against its JSON Schema
- **THEN** the schema takes each

#### Scenario: Instances that do not read

- **WHEN** instances of `DriveRepositories` naming `flume`, `-a/b`, `a/b/c`, `a/b c`, an owner of 40 characters, a name of 101 characters, and 513 names, one whose drive is empty, and one whose drive's id is 129 characters, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: Version 3's message holds no field its schema does not name

`DriveRepositories` SHALL be closed: the schema SHALL refuse a field that it does not name, and a message that lacks a field it requires. The generated Rust type SHALL read past a field that the schema does not name (`a-reader-ignores-properties-its-pinned-set-lacks`), and SHALL refuse a message that lacks a required field.

#### Scenario: A field beside the message's

- **WHEN** an instance of `DriveRepositories` with a field `account` beside its own, one that lacks `drive`, and one that lacks `repositories` are checked against its JSON Schema
- **THEN** the schema refuses each, and the generated type reads each that holds a field beside its own and refuses each that lacks one

### Requirement: Version 3's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v3.rs` beside `v1.rs` and `v2.rs`, each as weir's generator writes it from the socket's schema, and the crate SHALL give `flume_host_socket::v3` beside `v1` and `v2`.

#### Scenario: Alike with version 3

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the socket's schema and its Rust folder
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs`, `v2.rs` and `v3.rs`

#### Scenario: Each example of version 3

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the socket's schema
- **THEN** `v3.DriveRepositories` gives at least two examples, one naming no repository, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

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

`v4.Capacity`, each of its streams, each waiting stage, and `v4.Spoken` SHALL be closed: the schema SHALL refuse a field that it does not name, and a message that lacks a field it requires. The generated Rust type SHALL read past a field that the schema does not name (`a-reader-ignores-properties-its-pinned-set-lacks`), and SHALL refuse a message that lacks a required field.

#### Scenario: A field beside a message's, a stream's or a stage's

- **WHEN** an instance of `v4.Capacity` with a field `host` beside its own, one whose stream holds a field `labels`, one whose waiting stage holds a field `label`, one whose stream lacks `waiting`, one whose waiting stage lacks `line`, an instance of `v4.Spoken` with a field `account` beside its own, and one that lacks `versions` are checked against their JSON Schema
- **THEN** the schema refuses each, and the generated type reads each that holds a field beside its own and refuses each that lacks one

### Requirement: Version 4's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v4.rs` beside `v1.rs`, `v2.rs` and `v3.rs`, each as weir's generator writes it from the socket's schema, and the crate SHALL give `flume_host_socket::v4` beside `v1`, `v2` and `v3`.

#### Scenario: Alike with version 4

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the socket's schema and its Rust folder
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs`, `v2.rs`, `v3.rs` and `v4.rs`

#### Scenario: Each example of version 4

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the socket's schema
- **THEN** `v4.Capacity` gives at least two examples, one whose streams wait on no stage and one whose stream waits on stages that lack each of `host`, `stream`, `label` and `pool`, `v4.Spoken` gives at least one, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

### Requirement: Versions 5 and 6 are the pinned copy's

Version 5 SHALL hold one message, `Versions`, which names `boomdrive.host.report` and requires `set` and `tools`. Version 6 SHALL hold one message, `DriveFollows`, which names `boomdrive.account.write` and requires `drive` and `follows`. flume host SHALL send `v5.Versions` only where host-socket says, and no message of version 6. Versions 1 to 4 SHALL be as before, byte for byte (`a-released-schema-version-only-grows`).

#### Scenario: The two versions and their permissions

- **WHEN** the test `versions_five_and_six_are_the_pinned_copys` reads versions 5 and 6 through `weir_schema` in a store's form
- **THEN** version 5 holds `v5.Versions` alone, naming `boomdrive.host.report` and requiring `set` and `tools`, and version 6 holds `v6.DriveFollows` alone, naming `boomdrive.account.write` and requiring `drive` and `follows`

#### Scenario: Versions 1 to 4 as they were

- **WHEN** the tests `version_one_holds_the_capacity_alone`, `version_two_holds_the_drives_and_the_repositories`, `version_three_holds_the_drives_repositories` and `version_four_holds_the_capacity_and_the_spoken_versions` read versions 1 to 4 of the pinned copy
- **THEN** each holds the messages it held before, as before

### Requirement: Version 7 holds one drive's follows with what each reads

Version 7 SHALL hold one message, `DriveFollows`, which the cloud sends, naming `boomdrive.account.write` and requiring `drive` and `follows`. Each follow SHALL require `id`, `channel` and `repositories`, and each repository SHALL require `name` and `packages`. No object of the message SHALL hold a field it does not name.

#### Scenario: The message, its permission and its fields

- **WHEN** the test `version_seven_holds_the_drives_follows` reads version 7 through `weir_schema` in a store's form
- **THEN** version 7 holds `v7.DriveFollows` alone, it names `boomdrive.account.write`, it requires `drive` and `follows`, each follow requires `id`, `channel` and `repositories`, and each repository requires `name` and `packages`

### Requirement: Version 7's follows take their forms

A follow's `id` SHALL be a lowercase version 4 UUID, its `channel` 1 to 64 letters, digits, `.`, `_` or `-`, and its `repositories` at most 512, possibly none. A repository's `name` SHALL be `<owner>/<name>` as version 3 reads it, and its `packages` 1 to 64, each `pkg:github/<owner>/<name>` in lower case. `follows` SHALL hold at most 256.

#### Scenario: Follows that read

- **WHEN** the test `version_sevens_follows_take_their_forms` checks `v7.DriveFollows` with one follow on `stable` reading `MadSwan/Web-App` with `pkg:github/madswan/web-app`, with no follow, with a follow that reads no repository, and with 256 follows
- **THEN** the check takes each

#### Scenario: Follows that do not read

- **WHEN** the same test checks `v7.DriveFollows` with a follow whose id is `FOLLOW-1`, a follow on `next release`, a repository named `atlas`, a repository of no package, a package `pkg:npm/react`, a package `pkg:github/MadSwan/web`, a follow holding `followed`, and 257 follows
- **THEN** the check refuses each, naming `v7.DriveFollows` and the place

### Requirement: Versions 5 to 7's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v5.rs`, `v6.rs` and `v7.rs` beside `v1.rs` to `v4.rs`, each as weir's generator writes it from the pinned copy, and the crate SHALL give `flume_host_socket::v5`, `v6` and `v7` beside `v1` to `v4`.

#### Scenario: Alike with version 7

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the pinned copy's version folders and the crate's Rust folder
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs`, `v2.rs`, `v3.rs`, `v4.rs`, `v5.rs`, `v6.rs`, `v7.rs` and `v8.rs` and no other file

#### Scenario: Each example of versions 5 to 7

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the pinned copy
- **THEN** `v5.Versions`, `v6.DriveFollows` and `v7.DriveFollows` each give an example, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

### Requirement: Version 5's versions and tools take their forms

In `v5.Versions`, `set` SHALL be a version or null, and `tools` SHALL hold 1 to 64 tools, each with a `name` of 1 to 64 lowercase letters, digits and `-`, a letter or a digit first, and a `version`. A version SHALL be 1 to 64 characters, a digit first, then letters, digits, `.`, `+`, `_` and `-`. The message and each tool SHALL hold no field they do not name (`flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions`).

#### Scenario: Versions that read

- **WHEN** the test `version_fives_versions_and_tools_take_their_forms` checks `v5.Versions` whose `set` is `0.55.4`, null, `0.56.0-beta.1+build.7` and a version of 64 characters, each with the one tool `flume` at `0.51.4`, one whose tool's version is `0-unstable-2026-12-01`, one naming `timber-action`, and one naming 64 tools
- **THEN** the check takes each

#### Scenario: Versions that do not read

- **WHEN** the same test checks `v5.Versions` whose `set` is `v0.55.4`, the empty string or a version of 65 characters, one whose tool's version is `latest`, one naming no tool, 65 tools, or a tool `Weir`, `-flume` or `flume host`, one holding `host` beside its own fields, and one whose tool holds `path`
- **THEN** the check refuses each, naming `v5.Versions` and the place

### Requirement: Version 8 holds the drives with their stores, and a drive's phases

Version 8 SHALL hold two messages, which the cloud sends, each naming `boomdrive.account.write`. `Drives` SHALL require `drives`, each drive requiring `id` and `stores` and holding at most `name` beside them. `DrivePhases` SHALL require `drive`, `defaults` and `exceptions`, and flume host SHALL read none. Versions 1 to 7 SHALL be as before, byte for byte (`a-released-schema-version-only-grows`).

#### Scenario: The two messages, their permission and their fields

- **WHEN** the test `version_eight_holds_the_drives_with_their_stores` reads version 8 through `weir_schema` in a store's form
- **THEN** version 8 holds `v8.DrivePhases` and `v8.Drives` and no other message, each names `boomdrive.account.write`, `v8.Drives` requires `drives`, each of its drives requires `id` and `stores`, and `v8.DrivePhases` requires `drive`, `defaults` and `exceptions`

### Requirement: Version 8's drives take their forms

`v8.Drives` SHALL hold at most 256 drives, possibly none. A drive's `stores` SHALL hold any number of stores, possibly none, each a lowercase letter and then at most 31 lowercase letters and digits. The message and each drive SHALL hold no field they do not name.

#### Scenario: Drives that read

- **WHEN** the test `version_eights_drives_take_their_forms` checks `v8.Drives` with one drive of the stores `flume` and `timber`, with a drive of no name and no stores, with a store of 32 characters, with no drive, and with 256 drives
- **THEN** the check takes each

#### Scenario: Drives that do not read

- **WHEN** the same test checks `v8.Drives` with a drive that has no `stores`, a store `Flume`, a store `no-store`, a store of 33 characters, a drive holding `repositories`, a field `account` beside `drives`, and 257 drives
- **THEN** the check refuses each, naming `v8.Drives` and the place

### Requirement: Version 8's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v8.rs` beside `v1.rs` to `v7.rs`, as weir's generator writes it from the pinned copy, and the crate SHALL give `flume_host_socket::v8` beside `v1` to `v7`.

#### Scenario: Each example of version 8

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the pinned copy
- **THEN** `v8.DrivePhases` and `v8.Drives` each give an example, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

### Requirement: The socket's schema is the pinned set's folder

The schema of flume host's socket SHALL be `sockets/flume-host/` of the copy of `boomdrivedev/schemas` that flume's devenv shell pins, the folder `FLUME_PUBLISHED_SCHEMAS` names: one folder for each version, each message one file `<Name>.schema.json` with its one permission, in weir's store form. weir SHALL read that folder as it stands. flume SHALL read no version's mark, and SHALL hold no schema folder of the socket's own (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads the pinned copy's `sockets/flume-host/` through `weir_schema` in a store's form
- **THEN** weir refuses nothing, and reads versions 1 to 10

#### Scenario: No schema folder of flume's own

- **WHEN** the test `the_crate_holds_no_schema_of_its_own` reads `crates/flume-host-socket/`
- **THEN** it holds no `schema/` folder and no file whose name ends `.schema.json`

### Requirement: Version 9 holds the host's kinds

Version 9 SHALL hold one message, `Kinds`, which names `boomdrive.host.report` and requires `kinds`, at most 256, each requiring `kind`, a whole identity, `hash`, `sha256:` and 64 hex digits, and `label`, 1 to 64 characters or null.

#### Scenario: The message and its examples

- **WHEN** the test `version_nine_holds_the_kinds_alone` reads version 9
- **THEN** it holds `Kinds` alone, naming `boomdrive.host.report`, and each example passes the check and comes back from its Rust type as the same JSON

#### Scenario: Kinds that read and kinds that do not

- **WHEN** the test `version_nines_kinds_take_their_forms` checks no kind, a kind with no label, a label of 64 characters, names of 64 characters and 256 kinds, then 257 kinds, a kind with no version or version 0, a name or a label of 65 characters, an empty label, a kind with no `label`, a short hash, and a field `drive` beside `kinds`
- **THEN** the check takes the first five and refuses each of the rest, naming `v9.Kinds` and the place

### Requirement: Version 10 holds the messages of a terminal's relay

Version 10 SHALL hold eight messages of a relay, beside those of amendments: `RelayAsked`, `RelayKeys` and `RelayLeft`, which name `boomdrive.account.write`, and `RelayOffered`, `RelayRefused`, `RelayScreen`, `RelayEnded` and `Terminals`, which name `boomdrive.host.report`.

#### Scenario: The messages and their examples

- **WHEN** the test `version_ten_holds_the_messages_of_a_relay` reads version 10
- **THEN** it holds the eight and the three of amendments alone, each naming its permission, each example passes the check, and each but one of `AmendmentAnswered` comes back from its Rust type as the same JSON

#### Scenario: Parts out of their form

- **WHEN** the test `version_tens_messages_take_their_forms` checks messages each with one part out of its form, a short key, nonce or signature, a place that is no id of the store, a key of another spelling, a reason that is no lowercase words joined by `_` or is over 64 characters, a number below 0 and a sealed line past its limit among them
- **THEN** the check refuses each, naming the message and the part

#### Scenario: A reason that no list names yet

- **WHEN** the test `a_relays_reasons_can_grow` checks a `RelayRefused` and a `RelayEnded` whose reason is a word that the form does not name
- **THEN** the check takes each

### Requirement: The pinned socket holds the amendment and its answer

Version 10 of the pinned copy's `sockets/flume-host/` SHALL hold `Amendment`, which the cloud sends and which names `boomdrive.account.write`, and `Amendments` and `AmendmentAnswered`, which flume host sends and which name `boomdrive.host.report`. Flume SHALL name them by their generated types (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: The three messages

- **WHEN** the test `the_pinned_socket_holds_the_amendment_and_its_answer` reads version 10 through `weir_schema`
- **THEN** `Amendment` requires `drive`, `place` and `amendment`, `AmendmentAnswered` requires `drive`, `place`, `amendment_id`, `answer` and `at`, `Amendments` requires `takes`, each names its permission, each example passes the check, each of `Amendment` and `Amendments` comes back from its Rust type as the same JSON, and the check takes each answer and reason of `AmendmentAnswered` and no reason of another answer

#### Scenario: One form of an amendment in both

- **WHEN** the test `the_store_and_the_socket_hold_one_form_of_an_amendment` compares `unit_amendment` of version 10 of the store and of the socket in the pinned copy
- **THEN** the two are the same but for their descriptions
