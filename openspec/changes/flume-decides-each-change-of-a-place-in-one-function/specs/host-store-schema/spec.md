# Spec Delta

## Purpose

The schema of Flume's store of the host: the events of what only this computer needs, such as folders, terminals and what Flume last read of an agent. The store has no backend and never syncs.

## ADDED Requirements

### Requirement: The store of the host has a schema of its own

Flume's store of the host SHALL hold the events of version 1 of the published schema `flume-host-store`, beside the four delivery events of Flume's store in the newest form that Flume writes. The published `flume-host` SHALL stay the schema of the messages of flume host's socket. No event name SHALL be in both schemas.

#### Scenario: The definition of the store of the host
- **WHEN** the test `the_host_store_holds_its_own_schema_and_deliveries` reads the definition that the store of the host opens with
- **THEN** it holds each event of `flume-host-store` and the four delivery events, and no other

### Requirement: No event of the host goes to a drive

Flume SHALL refuse to write an event of `flume-host-store` to a drive's store, and an event of a place's drive to the store of the host.

#### Scenario: An event for the wrong store
- **WHEN** the unit test `an_event_goes_only_to_its_own_store` writes `PlaceRegistered` to a drive and `PlaceEnded` to the store of the host
- **THEN** both are refused, naming the event and the store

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
