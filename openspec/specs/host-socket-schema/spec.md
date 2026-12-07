# host-socket-schema Specification

## Purpose
The schema of flume host's socket: the public JSON Schema of the messages that flume host sends on its host's socket, one folder for each version in weir's form, each message with its one permission, and the Rust that weir's generator writes from it, held alike by a test.

## Requirements

### Requirement: The socket's schema is one folder in a store's form

flume's repository SHALL hold the schema of flume host's socket at `crates/flume-host-socket/schema/`, one folder for each version, each message one file `<Name>.schema.json` named `v<N>.<Name>` with its one permission at its root, in the form that weir reads for a store's schema (`each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`). weir SHALL read it with no refusal.

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads `crates/flume-host-socket/schema/` through `weir_schema` in a store's form
- **THEN** weir refuses nothing, and reads version 1

### Requirement: The socket's Rust is what weir's generator writes from its schema

`crates/flume-host-socket/src/generated/` SHALL hold the Rust that `weir schema gen` writes from the socket's schema, byte for byte, at the revision of weir that flume's other weir crates take. A test SHALL fail, naming each file, where a file differs, is missing, or names no version (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Alike

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the socket's schema and its Rust folder
- **THEN** it finds no difference

#### Scenario: A file changed by hand

- **WHEN** one byte of a copy of `src/generated/v1.rs` differs from what weir writes
- **THEN** the test names `v1.rs`, and no other file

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

`Capacity` and each of its streams SHALL be closed: a field that the schema does not name SHALL be refused, and so SHALL a capacity that lacks a field it requires.

#### Scenario: A field beside the capacity's or a stream's

- **WHEN** an instance of `Capacity` with a field `host` beside its own, one whose stream holds a field `labels`, and one that lacks `streams` are checked against its JSON Schema
- **THEN** the schema refuses each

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

`Drives`, each of its drives, and `Repositories` SHALL be closed: a field that the schema does not name SHALL be refused, and so SHALL a message that lacks a field it requires.

#### Scenario: A field beside a message's or a drive's

- **WHEN** an instance of `Drives` with a field `account` beside its own, one whose drive holds a field `repositories`, one that lacks `drives`, an instance of `Repositories` with a field `host` beside its own, and one that lacks `repositories` are checked against their JSON Schema
- **THEN** the schema refuses each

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

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, a `v3.DriveRepositories` naming `flume`, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, the name `flume` is refused naming `v3.DriveRepositories`, `/repositories/0` and `pattern`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1, 2 and 3, and the names are `v1.Capacity`, `v2.Drives`, `v2.Repositories` and `v3.DriveRepositories`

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

`DriveRepositories` SHALL be closed: a field that the schema does not name SHALL be refused, and so SHALL a message that lacks a field it requires.

#### Scenario: A field beside the message's

- **WHEN** an instance of `DriveRepositories` with a field `account` beside its own, one that lacks `drive`, and one that lacks `repositories` are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: Version 3's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v3.rs` beside `v1.rs` and `v2.rs`, each as weir's generator writes it from the socket's schema, and the crate SHALL give `flume_host_socket::v3` beside `v1` and `v2`.

#### Scenario: Alike with version 3

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the socket's schema and its Rust folder
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs`, `v2.rs` and `v3.rs`

#### Scenario: Each example of version 3

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the socket's schema
- **THEN** `v3.DriveRepositories` gives at least two examples, one naming no repository, each passes its JSON Schema, and each comes back from its Rust type as the same JSON
