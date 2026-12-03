## ADDED Requirements

### Requirement: The stores of the host's drives

The core SHALL reach the store of each drive through one interface, beside the drive store seam: the store of a drive by its id, which refuses each read and commit, naming the drive and why, where none is open for it; and the id of each drive whose store is open, in order of the id, or why they cannot be read. It SHALL name no tool (`each-tool-keeps-its-own-store-for-each-drive`).

#### Scenario: A drive with no store

- **WHEN** the core asks the fake stores for the store of a drive that a test opened no store of, and reads its places
- **THEN** the read is refused, its words naming the drive

#### Scenario: Each drive's store

- **WHEN** a test opens the fake stores of `local` and `drv-a`, and the core asks for the drives
- **THEN** it reads `drv-a` and `local`, in that order, and each store's id is `flume_<drive>`

### Requirement: The host gives the drives that its attachments name

The host's facts SHALL give the id of each drive that an attachment of the host names, in order of the id, and none on a host that is not attached or whose attachments cannot be read.

#### Scenario: The fake host's drives

- **WHEN** a test sets the fake host's attached drives to `drv-b` and `drv-a`
- **THEN** the core reads `drv-a` and `drv-b`, and none where the test sets none

#### Scenario: The host's attachments

- **WHEN** the unit test `the_attached_drives_are_each_drive_an_accounts_host_toml_names` gives two accounts' `host.toml` files in a scratch accounts folder, naming `drv-b`, and `drv-a` and `drv-c`
- **THEN** the drives read are `drv-a`, `drv-b` and `drv-c`, and none from an accounts folder that does not exist

## MODIFIED Requirements

### Requirement: The types of the drive store

The seam SHALL pass flume's events, each of one version of flume's store's schema, and a place as the store gives it: its id, its lease, the facts it was launched with, its end with its outcome and commit, its stages by their names, each with its runs and each run's ends, its questions with their ids, times, moves, holds and answers, and each move made on its questions with its answer. The place seam's reference to a place SHALL carry the place's drive.

#### Scenario: A place launched twice

- **WHEN** the drive store scenarios commit two `PlaceLaunched` events for one place, the second at another time
- **THEN** `places` gives the place once, launched at the first's time

#### Scenario: A place removed

- **WHEN** the drive store scenarios commit a place's `PlaceEnded`
- **THEN** `places` still gives the place, with its end

#### Scenario: A submission's place names its drive

- **WHEN** a place of an attached drive delivers its last stage over the fakes, and the fake merge queue takes its submission
- **THEN** the place the fake merge queue was given names that drive
