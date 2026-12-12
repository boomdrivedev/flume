## ADDED Requirements

### Requirement: Version 5 holds the host's versions

Version 5 SHALL hold one message, `Versions`, which flume host sends. It SHALL name the permission `boomdrive.host.report` and require `set` and `tools`, each tool requiring `name` and `version`. Versions 1, 2, 3 and 4 SHALL keep their files as they are (`each-machine-tells-the-cloud-its-sets-version-and-each-tools`; `a-released-schema-version-never-changes`).

#### Scenario: The message and its permission

- **WHEN** the test `version_five_holds_the_hosts_versions` reads version 5 through `weir_schema` in a store's form
- **THEN** weir refuses nothing, version 5 holds `v5.Versions` and no other message, it names `boomdrive.host.report`, it requires `set` and `tools`, and each tool requires `name` and `version`

#### Scenario: Versions 1 to 4 as they were

- **WHEN** the tests `version_one_holds_the_capacity_alone`, `version_two_holds_the_drives_and_the_repositories`, `version_three_holds_the_drives_repositories` and `version_four_holds_the_capacity_and_the_spoken_versions` read versions 1 to 4
- **THEN** each holds the messages it held before, as before

### Requirement: A version is as its tool names it, a digit first

The set's version and each tool's version SHALL be a string of 1 to 64 characters: a digit first, then letters, digits, `.`, `+`, `_` and `-`. `set` SHALL be such a version, or null where the host runs no set.

#### Scenario: Versions that read

- **WHEN** instances of `v5.Versions` whose `set` is `0.55.4`, null, `0.56.0-beta.1+build.7` and a version of 64 characters, each with the one tool `flume` at `0.51.4`, and one whose tool's version is `0-unstable-2026-12-01`, are checked against its JSON Schema
- **THEN** the schema takes each

#### Scenario: Versions that do not read

- **WHEN** instances of `v5.Versions` whose `set` is `v0.55.4`, the empty string, a version of 65 characters, `0.55 4` and the number 55, and one whose tool's version is `latest`, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: The tools are 1 to 64, each named in lowercase

`tools` SHALL hold 1 to 64 tools. Each tool's `name` SHALL be 1 to 64 characters, lowercase letters, digits and `-`, a letter or a digit first. The JSON Schema SHALL say nothing of the tools' order or of a tool named twice, and flume host SHALL send each tool once.

#### Scenario: Tools that read

- **WHEN** instances of `v5.Versions` naming `boom`, `flume`, `millpond`, `sluice` and `timber`, one naming `claude-code`, one naming 64 tools, and one naming a tool of 64 characters, are checked against its JSON Schema
- **THEN** the schema takes each

#### Scenario: Tools that do not read

- **WHEN** instances of `v5.Versions` naming no tool, naming 65 tools, and naming a tool `Sluice`, `-flume`, `flume host` or a name of 65 characters, are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: Version 5's message holds no field its schema does not name

`v5.Versions` and each of its tools SHALL be closed: a field that the schema does not name SHALL be refused, and so SHALL a message or a tool that lacks a field it requires.

#### Scenario: A field beside the message's or a tool's

- **WHEN** an instance of `v5.Versions` with a field `host` beside its own, one whose tool holds a field `path`, one that lacks `set`, one that lacks `tools`, and one whose tool lacks `version` are checked against its JSON Schema
- **THEN** the schema refuses each

### Requirement: Version 5's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v5.rs` beside `v1.rs` to `v4.rs`, each as weir's generator writes it from the socket's schema, and the crate SHALL give `flume_host_socket::v5` beside `v1` to `v4`.

#### Scenario: Alike with version 5

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the socket's schema and its Rust folder
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs`, `v2.rs`, `v3.rs`, `v4.rs` and `v5.rs`

#### Scenario: Each example of version 5

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the socket's schema
- **THEN** `v5.Versions` gives at least two examples, one of a set with five tools and one whose `set` is null with `flume` alone, each passes its JSON Schema, and each comes back from its Rust type as the same JSON

## MODIFIED Requirements

### Requirement: The socket's check is weir's generated check

`flume-host-socket` SHALL give the check of a message's arguments against its version that weir's generated Rust gives from the socket's schema, each version's files held in the build, and SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the message's file, fetch nothing, and refuse naming each place and keyword and no value, or naming a name that is no message's (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Each example passes, and a message past its file is refused

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, a `v3.DriveRepositories` naming `flume`, a `v4.Capacity` whose stream's first waiting stage has a line of 0, a `v5.Versions` whose first tool's version is `v0.51.4`, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, the name `flume` is refused naming `v3.DriveRepositories`, `/repositories/0` and `pattern`, the line of 0 is refused naming `v4.Capacity`, `/streams/0/waiting/0/line` and `minimum`, the version `v0.51.4` is refused naming `v5.Versions`, `/tools/0/version` and `pattern`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1, 2, 3, 4 and 5, and the names are `v1.Capacity`, `v2.Drives`, `v2.Repositories`, `v3.DriveRepositories`, `v4.Capacity`, `v4.Spoken` and `v5.Versions`
