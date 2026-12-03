## MODIFIED Requirements

### Requirement: A drive's store is a folder of the host's state directory

The profile SHALL take flume's store as weir-resident opens a tool's store: the store `flume` of the drive `local`, in `$XDG_STATE_HOME/flume/stores/flume_local/`, its events and its tables in LiveStore's files there. It SHALL open no store of its own, and SHALL give no store a sync backend (`a-tool-opens-its-store-for-a-drive-through-weir-resident`, `the-shared-framework-is-livestore-and-effect`).

#### Scenario: The store's folder

- **WHEN** a test opens flume's store through flume's opening in the kit's state folder, on the kit's tasks, and commits one event through the profile
- **THEN** `stores/flume_local/` holds LiveStore's event log and state, and the store has no backend

### Requirement: The store keeps its events across an opening

A store opened again over the same folder SHALL give the places that its events made before, and its client id SHALL be the one that the folder keeps from its first opening.

#### Scenario: Opened again

- **WHEN** the profile commits a place's events, the store is shut, and the same folder is opened again through the kit
- **THEN** `places` gives the same place, and the store's client id is the same

### Requirement: One leader at a time

The store SHALL be held by one leader while it is open: an opening of a folder whose lock another holds SHALL be refused, naming the folder, as weir-resident refuses it.

#### Scenario: A second leader

- **WHEN** a second opening of the folder is asked while the first holds it
- **THEN** the second is refused, naming the folder, and the profile over the first still commits

### Requirement: The store's task is flume host's

The store's end SHALL run on the tracker of flume host's tasks, under a child of flume host's stop token. Once that token is cancelled, the store SHALL shut, and SHALL let its lock go only once LiveStore lets its databases go (`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`). The profile's tests SHALL run through weir-resident's kit, on a runtime of one thread with its clock paused (`the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`).

#### Scenario: The token ends the task

- **WHEN** the test `the_store_ends_with_its_token_and_lets_its_lock_go` commits a place through the profile, cancels the token that the store was opened under and waits on the kit's tracker
- **THEN** a call on the profile answers that the store is shut, and the store opens again over the same folder with the place

## ADDED Requirements

### Requirement: The profile reads one place

The profile SHALL give one place by its id as its tables hold it, with its stages, questions and ends, or none where the tables hold no such place.

#### Scenario: One place and none

- **WHEN** the profile commits two places' events, and is asked for one of them and for an id it never committed
- **THEN** it gives the first place as `places` gives it, and none for the second id

### Requirement: The profile commits one place at a time, at its base

The profile SHALL read a place, compare it with the commit's base and commit the place's events as one turn, which no other commit through the profile enters. Where the place differs from the base, it SHALL answer moved and commit nothing.

#### Scenario: Two commits at one base at once

- **WHEN** two threads each commit a `StageChanged` of one place at the same base through the profile at once
- **THEN** one commit is taken and the other is answered moved, and the store holds one `StageChanged`
