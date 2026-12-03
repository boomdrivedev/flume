## MODIFIED Requirements

### Requirement: A drive's store is a folder of the host's state directory

The profile SHALL take flume's store as weir-resident opens a tool's store: the store `flume` of the drive `local`, in `$XDG_STATE_HOME/flume/stores/flume_local/`, its events and its tables in LiveStore's files there. It SHALL open no store of its own, and SHALL give no store a sync backend (`a-tool-opens-its-store-for-a-drive-through-weir-resident`, `the-shared-framework-is-livestore-and-effect`).

#### Scenario: The store's folder

- **WHEN** the test `a_drives_store_is_a_folder_with_no_backend` opens flume's store through `profiles::drive_store` in the kit's state folder, commits one event through the profile, and ends the store
- **THEN** `stores/flume_local/` holds LiveStore's event log and state, and the store has no backend

### Requirement: The store keeps its events across an opening

A store opened again over the same folder SHALL give the places that its events made before, and its client id SHALL be the one that the folder keeps from its first opening.

#### Scenario: Opened again

- **WHEN** the test `a_store_opened_again_keeps_its_places_and_its_client_id` commits a place's events through the profile, ends the store, and opens the same folder again in the kit
- **THEN** `places` gives the same place, and the client id that the folder keeps is the same

### Requirement: One leader at a time

The store SHALL be held by one leader while it is open: an opening of a folder whose lock another holds SHALL be refused, naming the folder, as weir-resident refuses it.

#### Scenario: A second leader

- **WHEN** the test `a_second_leader_is_refused` asks a second opening of the folder while the first holds it
- **THEN** the second is refused, naming the folder, and the profile over the first still commits

### Requirement: The store's task is flume host's

The store's end SHALL run on flume host's tracker, under a child of its stop token. Once that token is cancelled, the store SHALL shut, and SHALL let its lock go only once LiveStore lets its databases go (`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`). The profile's tests SHALL run through weir-resident's kit (`weir-residents-kit-makes-a-unit-test-the-easy-test`).

#### Scenario: The token ends the task

- **WHEN** the test `the_store_ends_with_its_token_and_lets_its_lock_go` commits a place through the profile, then stops the tasks the store was opened on as flume host's stop does, cancelling their token and waiting on each of their tasks
- **THEN** a call on the profile answers that the store is shut, and the store opens again over the same folder with the place
