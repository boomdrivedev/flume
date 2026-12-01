## MODIFIED Requirements

### Requirement: The store keeps its events across an opening

A store opened again over the same folder SHALL give the places, their state and each place's events that it gave before it closed, and its client id SHALL be the one made at its first opening.

#### Scenario: Opened again

- **WHEN** the profile commits a place's events, is closed, and opens the same folder again
- **THEN** it gives the same place in the same state with the same events in the same order, and the store's client id is the same

### Requirement: The tables are what the events mean

The state of each place that the profile's tables give SHALL equal the state that flume's fold of the same events gives, for every event of version 1 (`each-place-is-a-state-machine-built-from-its-events`).

#### Scenario: Each event of a place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event of a place, in an order the machine makes them, through the profile and through the fold
- **THEN** the place's state that the profile gives equals the fold's after each event

### Requirement: Each event is checked against its schema before a commit

The profile SHALL hold each event of a commit to its version's JSON Schema, through the check that flume-events gives, before it asks the store, and SHALL refuse the whole commit where one event fails, naming the event and where it fails (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: Words past their limit

- **WHEN** the drive store scenario `an event its schema refuses` commits a place's `LaunchAsked` and an `AnswerGiven` whose words are longer than its schema allows
- **THEN** the commit is refused, naming `v1.AnswerGiven` and `/words`, and the store holds no place

## ADDED Requirements

### Requirement: The profile tells of each change of a place

The profile SHALL give flume host, through a subscription to its tables, the id of each place whose tables a commit changed, once for each commit, whoever made it.

#### Scenario: A commit wakes its place

- **WHEN** the test `a_commit_tells_of_its_place` subscribes, then commits one event of each of two places in one commit and one more of the first
- **THEN** the subscription gives each place's id for the first commit, and the first place's id for the second
