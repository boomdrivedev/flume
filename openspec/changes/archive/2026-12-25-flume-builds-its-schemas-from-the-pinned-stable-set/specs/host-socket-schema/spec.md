# Spec Delta

## REMOVED Requirements

### Requirement: The socket's schema is one folder in a store's form

**Reason**: flume reads no version's mark: the set it pins holds what production speaks.

**Migration**: `The socket's schema is the pinned set's folder` states it.

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: The socket's schema is the pinned set's folder

The schema of flume host's socket SHALL be `sockets/flume-host/` of the copy of `boomdrivedev/schemas` that flume's devenv shell pins, the folder `FLUME_PUBLISHED_SCHEMAS` names: one folder for each version, each message one file `<Name>.schema.json` with its one permission, in weir's store form. weir SHALL read that folder as it stands. flume SHALL read no version's mark, and SHALL hold no schema folder of the socket's own (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: weir reads the schema

- **WHEN** the test `the_generated_rust_is_what_weir_writes` reads the pinned copy's `sockets/flume-host/` through `weir_schema` in a store's form
- **THEN** weir refuses nothing, and reads versions 1 to 8

#### Scenario: No schema folder of flume's own

- **WHEN** the test `the_crate_holds_no_schema_of_its_own` reads `crates/flume-host-socket/`
- **THEN** it holds no `schema/` folder and no file whose name ends `.schema.json`
