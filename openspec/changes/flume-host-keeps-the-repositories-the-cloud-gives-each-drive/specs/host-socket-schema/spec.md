## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The socket's check is weir's generated check

`flume-host-socket` SHALL give the check of a message's arguments against its version that weir's generated Rust gives from the socket's schema, each version's files held in the build, and SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the message's file, fetch nothing, and refuse naming each place and keyword and no value, or naming a name that is no message's (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Each example passes, and a message past its file is refused

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, a `v3.DriveRepositories` naming `flume`, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, the name `flume` is refused naming `v3.DriveRepositories`, `/repositories/0` and `pattern`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1, 2 and 3, and the names are `v1.Capacity`, `v2.Drives`, `v2.Repositories` and `v3.DriveRepositories`
