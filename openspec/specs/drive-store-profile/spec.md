# drive-store-profile Specification

## Purpose
The drive store seam through LiveStore's Rust client: a drive's store in a folder of the host's state directory, its events kept by LiveStore's leader with no sync backend, its tables built from the events, and one leader at a time.

## Requirements

### Requirement: A drive's store is a folder of the host's state directory

The profile SHALL keep the store of a drive in `$XDG_STATE_HOME/flume/stores/<store id>/`, its events and its tables in LiveStore's files there, and SHALL give no store a sync backend (`the-shared-framework-is-livestore-and-effect`, `a-store-syncs-only-through-boomdrive-cloud`).

#### Scenario: The store's folder

- **WHEN** the profile opens `flume_local` over a scratch state directory and commits one event
- **THEN** `stores/flume_local/` holds LiveStore's event log and state, and the store has no sync backend

### Requirement: The drive store scenarios pass over the profile

The profile SHALL pass every scenario of the drive store seam in the conformance suite, over a scratch state directory (`one-conformance-suite-holds-every-profile-to-flumes-contracts`).

#### Scenario: The seam's scenarios

- **WHEN** the drive store scenarios run against the profile
- **THEN** each passes

### Requirement: The store keeps its events across an opening

A store opened again over the same folder SHALL give the places that its events made before, and its client id SHALL be the one made at its first opening.

#### Scenario: Opened again

- **WHEN** the profile commits a place's events, is closed, and opens the same folder again
- **THEN** `places` gives the same place, and the store's client id is the same

### Requirement: One leader at a time

The profile SHALL hold the folder's lock while the store is open, and SHALL refuse to open a store whose lock another holds, naming the folder.

#### Scenario: A second leader

- **WHEN** a second profile opens the folder while the first holds it
- **THEN** the second is refused, naming the folder, and the first still commits

### Requirement: The tables are what the events mean

The places that the profile's tables give SHALL equal the places that flume's fold of the same events gives, for every event of version 1.

#### Scenario: Each event of a place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event of a place, in an order the fold reads, through the profile and through the fold
- **THEN** the profile's `places` equals the fold's
