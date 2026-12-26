# host-store-schema Specification

## Purpose

The schema of Flume's store of the host: the events of what only this computer needs, such as folders, terminals and what Flume last read of an agent. The store has no backend and never syncs.

## Requirements

### Requirement: The store of the host has a schema of its own

Flume's store of the host SHALL hold the events of version 1 of the published schema `flume-host-store`, beside the four delivery events of Flume's store in the newest form that Flume writes. The published `flume-host` SHALL stay the schema of the messages of flume host's socket. No event name SHALL be in both schemas.

#### Scenario: The definition of the store of the host
- **WHEN** the test `the_host_store_holds_its_own_schema_and_deliveries` reads the definition that the store of the host opens with
- **THEN** it holds each event of `flume-host-store` and the four delivery events, and no other

### Requirement: A path is a type of its own

Each field of `flume-host-store` that holds a folder or a file of the computer SHALL be of the shared type `host_path`, and no field of Flume's store of a drive SHALL be of it. No event of `flume-host-store` SHALL hold a secret.

#### Scenario: The path fields
- **WHEN** the test `only_the_host_schema_types_a_path` reads both schemas
- **THEN** each field of the type `host_path` is in `flume-host-store`, and each field whose name ends in `_path` is of that type

### Requirement: The generated Rust of the host's schema is what weir writes

The Rust of `flume-host-store` in flume-events SHALL be, byte for byte, what weir's generator writes from the pinned published schema.

#### Scenario: A changed schema
- **WHEN** `events:schema-generated` runs on a tree whose generated file differs from what weir writes
- **THEN** it fails and names the file

### Requirement: No event of the host goes to a drive

An event of `flume-host-store` SHALL be committed to the store of the host alone, and an event of a place's drive to that drive's store alone. The definition that each store opens with SHALL lack the events of the other, but for the events of a delivery.

#### Scenario: The two definitions

- **WHEN** the tests `the_host_store_holds_its_own_schema_and_deliveries` and `the_store_registers_each_event_of_the_definition` read the definition of each store
- **THEN** the store of the host holds no event of a place's drive but a delivery's, and a drive's store holds none of `flume-host-store`

### Requirement: The computer's own records are events of the store of the host

Each account's spent time and reading, each kept branch, the host's watch, each drive's notes and live controls, the repositories given and what a terminal profile records SHALL be events of the store of the host, which `flume host` alone commits. flume SHALL keep no file of them (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: Each record read back

- **WHEN** the unit tests `an_account_reads_back_from_its_events`, `the_notes_of_a_drive_read_back_from_their_events`, `a_drives_controls_read_back_from_their_events` and `a_kept_branch_reads_back_until_it_is_released` write each record and read it through a core built anew
- **THEN** each reads as it was written

#### Scenario: Two writers at one version

- **WHEN** the unit test `of_two_writers_at_one_version_the_later_moved` has two writers write one record at the version both read
- **THEN** one write lands, and the other is refused as moved

#### Scenario: A write that changes nothing

- **WHEN** the unit test `a_write_that_changes_nothing_writes_nothing` writes a record as it stands
- **THEN** the store holds no new event

#### Scenario: A store that cannot be read

- **WHEN** the unit test `a_store_that_cannot_be_read_or_written_is_no_empty_document` reads a record while the store gives no answer
- **THEN** the read says so, and never gives an empty record
