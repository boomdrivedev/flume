## MODIFIED Requirements

### Requirement: A drive's store is a folder of the host's state directory

The profile SHALL keep the store of a drive in `$XDG_STATE_HOME/flume/stores/<store id>/`, its events and its tables in LiveStore's files there, and SHALL give no store a sync backend (`the-shared-framework-is-livestore-and-effect`).

#### Scenario: The store's folder

- **WHEN** the profile opens `flume_local` over a scratch state directory and commits one event
- **THEN** `stores/flume_local/` holds LiveStore's event log and state, and the store has no sync backend

## ADDED Requirements

### Requirement: Each event is checked against its schema before a commit

The profile SHALL hold each event of a commit to its version's JSON Schema, through the check that flume-events gives, before it asks the store, and SHALL refuse the whole commit where one event fails, naming the event and where it fails (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: Words past their limit

- **WHEN** the drive store scenario `an event its schema refuses` commits a place's `PlaceLaunched` and a `QuestionAsked` whose words are longer than its schema allows
- **THEN** the commit is refused, naming `v1.QuestionAsked` and `/words`, and the store holds no place

### Requirement: The store's task is flume host's

The task that owns the store SHALL run on the tracker that it is given, flume host's, and SHALL shut the store down and let its lock go once the token that it is given is cancelled, a child of flume host's (`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`). The profile's tests SHALL run on a runtime of one thread with its clock paused (`the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`).

#### Scenario: The token ends the task

- **WHEN** the test `the_stores_task_ends_with_its_token_and_lets_its_lock_go` commits a place, cancels the root token and waits on the tracker
- **THEN** a call on the store answers that it is closed, and the store opens again over the same folder with the place
