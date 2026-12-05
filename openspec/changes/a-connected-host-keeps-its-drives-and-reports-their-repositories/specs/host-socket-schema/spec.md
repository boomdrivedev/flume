## ADDED Requirements

### Requirement: Version 2 holds the account's drives and a drive's repositories

Version 2 SHALL hold two messages. `Drives`, which the cloud sends, SHALL name the permission `boomdrive.account.write` and require `drives`, each drive requiring its `id` and holding at most its `name`. `Repositories`, which flume host sends, SHALL name the permission `boomdrive.host.report` and require `drive` and `repositories`. Version 1 SHALL keep its files as they are.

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
