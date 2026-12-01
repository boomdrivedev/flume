## MODIFIED Requirements

### Requirement: The store keeps the host's own documents

The store seam SHALL read and write the host's own documents, each
account's spent time and reading in one document and each intent's
affinity, by key, compare-and-set on a version, and reached by every
flume process on the host (102 to 104, 153).

#### Scenario: A host document written at a moved version

- **WHEN** two writers write one key at the version both read
- **THEN** one write lands and the other is refused as moved (103, 153)

### Requirement: The drive store's operations

The drive store seam (`each-tool-keeps-its-own-store-for-each-drive`) SHALL give its store's id, `<store>_<drive>`; SHALL commit a list of events in order, all or none, or say why not; SHALL give one place's state, and each place's state that is not removed in order of its id; and SHALL give one place's events in the order committed, or why it cannot be read. It SHALL name no tool.

#### Scenario: A commit read back

- **WHEN** the drive store scenarios commit a place's `LaunchAsked`, the make begun and the place made
- **THEN** the place's state gives the place live, and its events are those three in that order

#### Scenario: A commit refused whole

- **WHEN** the scenarios' harness makes the store refuse commits, and a commit of two events is asked
- **THEN** the commit is refused with words, and once the store takes commits again, the place's state and its events hold neither event

### Requirement: The types of the drive store

The seam SHALL pass flume's events, each of one version of flume's store's schema, and a place's state as its events give it: the facts its launch asked, its phase, its stages and their starts, its submission, its holds and waits, its questions with their answers, its ends, its side effects begun and ended, and a statechart place's engine state (`each-place-is-a-state-machine-built-from-its-events`).

#### Scenario: A place removed

- **WHEN** the drive store scenarios commit a place's removal
- **THEN** the seam gives the place's state no more, and still gives its events

#### Scenario: A place launched twice

- **WHEN** the drive store scenarios commit a second `LaunchAsked` for a place that one already launched
- **THEN** the seam gives the place once, as its first request made it

#### Scenario: A side effect open

- **WHEN** the drive store scenarios commit `EffectBegun` for a place's make and no outcome
- **THEN** the place's state gives the make open, and once its outcome is committed, gives it ended

## ADDED Requirements

### Requirement: The store seam keeps no place's state

The store seam SHALL give each place's own folder, what its stages wrote there and its materials, and the host's own documents. It SHALL read and write no document of a place's state (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: The store's operations

- **WHEN** the store seam's scenarios run against the fake store
- **THEN** each operation they exercise is of a place's folder, its materials or a host document, and none reads or writes a place's state

### Requirement: The store keeps a place's materials

The store seam SHALL write a place's material whole and give its SHA-256, and SHALL give a material's bytes by the place and the digest, or none where it has none. A material written again SHALL change nothing (`a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).

#### Scenario: A material written twice

- **WHEN** the store seam's scenarios write one material of a place twice and read it by its digest
- **THEN** both writes give the same digest, the read gives the bytes, and a digest never written reads as none
