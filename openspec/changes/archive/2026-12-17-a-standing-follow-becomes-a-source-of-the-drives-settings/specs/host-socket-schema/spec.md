## MODIFIED Requirements

### Requirement: The socket's schema is one folder in a store's form

The schema of flume host's socket SHALL be `sockets/flume-host/` of the copy of `boomdrivedev/schemas` that flume's devenv shell pins, the folder `FLUME_PUBLISHED_SCHEMAS` names: one folder for each version, each message one file `<Name>.schema.json` named `v<N>.<Name>` with its one permission, in weir's store form, and `marks.json`. flume SHALL hold no schema folder of the socket's own (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads the version folders of the pinned copy's `sockets/flume-host/` through `weir_schema` in a store's form
- **THEN** weir refuses nothing, and reads versions 1 to 7

#### Scenario: No schema folder of flume's own

- **WHEN** the test `the_crate_holds_no_schema_of_its_own` reads `crates/flume-host-socket/`
- **THEN** it holds no `schema/` folder and no file whose name ends `.schema.json`

#### Scenario: Each version the crate gives is marked stable

- **WHEN** the test `each_version_the_crate_gives_is_marked_stable` reads `marks.json` of the pinned copy's `sockets/flume-host/`
- **THEN** it marks each of versions 1 to 7 `stable` (`each-tool-offers-only-schema-versions-the-cloud-speaks`)

### Requirement: The socket's Rust is what weir's generator writes from its schema

`crates/flume-host-socket/src/generated/` SHALL hold the Rust that `weir schema gen` writes from the pinned copy's version folders, byte for byte, at the revision of weir that flume's other weir crates take. `host-socket:schema-generated`, in the gate, SHALL fail naming each file that differs, is missing or names no version, and SHALL fail naming `FLUME_PUBLISHED_SCHEMAS` where it is unset (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Alike

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the pinned copy's version folders and the crate's Rust folder
- **THEN** it finds no difference

#### Scenario: A file changed by hand

- **WHEN** one byte of a copy of `src/generated/v1.rs` differs from what weir writes
- **THEN** the test names `v1.rs`, and no other file

#### Scenario: No pinned copy named

- **WHEN** the test `the_check_names_the_variable_where_it_is_unset` runs the check of `examples/schema-generated` with `FLUME_PUBLISHED_SCHEMAS` given as unset, and then as empty
- **THEN** each fails naming `FLUME_PUBLISHED_SCHEMAS` and the devenv shell, and checks nothing

### Requirement: The socket's check is weir's generated check

`flume-host-socket` SHALL give the check of a message's arguments against its version that weir's generated Rust gives from the socket's schema, each version's files held in the build, and SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the message's file, fetch nothing, and refuse naming each place and keyword and no value, or naming a name that is no message's (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Each example passes, and a message past its file is refused

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, a `v3.DriveRepositories` naming `flume`, a `v4.Capacity` whose stream's first waiting stage has a line of 0, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, the name `flume` is refused naming `v3.DriveRepositories`, `/repositories/0` and `pattern`, the line of 0 is refused naming `v4.Capacity`, `/streams/0/waiting/0/line` and `minimum`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1 to 7, and the names are `v1.Capacity`, `v2.Drives`, `v2.Repositories`, `v3.DriveRepositories`, `v4.Capacity`, `v4.Spoken`, `v5.Versions`, `v6.DriveFollows` and `v7.DriveFollows`

## ADDED Requirements

### Requirement: Versions 5 and 6 are the pinned copy's

Version 5 SHALL hold one message, `Versions`, which names `boomdrive.host.report` and requires `set` and `tools`. Version 6 SHALL hold one message, `DriveFollows`, which names `boomdrive.account.write` and requires `drive` and `follows`. flume host SHALL send no message of version 5 or 6. Versions 1 to 4 SHALL be as before, byte for byte (`a-released-schema-version-only-grows`).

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
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs`, `v2.rs`, `v3.rs`, `v4.rs`, `v5.rs`, `v6.rs` and `v7.rs` and no other file

#### Scenario: Each example of versions 5 to 7

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the pinned copy
- **THEN** `v5.Versions`, `v6.DriveFollows` and `v7.DriveFollows` each give an example, each passes its JSON Schema, and each comes back from its Rust type as the same JSON
