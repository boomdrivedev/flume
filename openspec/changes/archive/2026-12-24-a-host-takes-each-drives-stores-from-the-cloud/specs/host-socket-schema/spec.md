# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The socket's schema is one folder in a store's form

The schema of flume host's socket SHALL be `sockets/flume-host/` of the copy of `boomdrivedev/schemas` that flume's devenv shell pins, the folder `FLUME_PUBLISHED_SCHEMAS` names: one folder for each version, each message one file `<Name>.schema.json` named `v<N>.<Name>` with its one permission, in weir's store form, and `marks.json`. flume SHALL hold no schema folder of the socket's own (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads the version folders of the pinned copy's `sockets/flume-host/` through `weir_schema` in a store's form
- **THEN** weir refuses nothing, and reads versions 1 to 8

#### Scenario: No schema folder of flume's own

- **WHEN** the test `the_crate_holds_no_schema_of_its_own` reads `crates/flume-host-socket/`
- **THEN** it holds no `schema/` folder and no file whose name ends `.schema.json`

#### Scenario: Each version the crate gives is marked stable

- **WHEN** the test `each_version_the_crate_gives_is_marked_stable` reads `marks.json` of the pinned copy's `sockets/flume-host/`
- **THEN** it marks each of versions 1 to 8 `stable` (`each-tool-offers-only-schema-versions-the-cloud-speaks`)

### Requirement: The socket's check is weir's generated check

`flume-host-socket` SHALL give the check of a message's arguments against its version that weir's generated Rust gives from the socket's schema, each version's files held in the build, and SHALL list no file and write no checker of its own. The check SHALL hold each limit and format of the message's file, fetch nothing, and refuse naming each place and keyword and no value, or naming a name that is no message's (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Each example passes, and a message past its file is refused

- **WHEN** the test `check_holds_a_message_to_its_schema` checks each example of each message, a `v2.Drives` whose drive's id is empty, a `v3.DriveRepositories` naming `flume`, a `v4.Capacity` whose stream's first waiting stage has a line of 0, and a `v3.Drives`
- **THEN** each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength`, the name `flume` is refused naming `v3.DriveRepositories`, `/repositories/0` and `pattern`, the line of 0 is refused naming `v4.Capacity`, `/streams/0/waiting/0/line` and `minimum`, and `v3.Drives` is refused, named

#### Scenario: The socket's versions and names

- **WHEN** the test `the_sockets_versions_and_names_are_weirs` reads the versions and the names that flume-host-socket gives
- **THEN** the versions are 1 to 8, and the names are `v1.Capacity`, `v2.Drives`, `v2.Repositories`, `v3.DriveRepositories`, `v4.Capacity`, `v4.Spoken`, `v5.Versions`, `v6.DriveFollows`, `v7.DriveFollows`, `v8.DrivePhases` and `v8.Drives`

### Requirement: Versions 5 to 7's Rust is what weir's generator writes

`crates/flume-host-socket/src/generated/` SHALL hold `v5.rs`, `v6.rs` and `v7.rs` beside `v1.rs` to `v4.rs`, each as weir's generator writes it from the pinned copy, and the crate SHALL give `flume_host_socket::v5`, `v6` and `v7` beside `v1` to `v4`.

#### Scenario: Alike with version 7

- **WHEN** the test `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` with the pinned copy's version folders and the crate's Rust folder
- **THEN** it finds no difference, and the folder holds `mod.rs`, `v1.rs`, `v2.rs`, `v3.rs`, `v4.rs`, `v5.rs`, `v6.rs`, `v7.rs` and `v8.rs` and no other file

#### Scenario: Each example of versions 5 to 7

- **WHEN** the test `each_example_reads_through_its_type_and_its_schema` runs over the pinned copy
- **THEN** `v5.Versions`, `v6.DriveFollows` and `v7.DriveFollows` each give an example, each passes its JSON Schema, and each comes back from its Rust type as the same JSON
