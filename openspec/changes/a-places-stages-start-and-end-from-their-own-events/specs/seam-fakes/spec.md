## MODIFIED Requirements

### Requirement: The fake drive store holds each event to its schema

The fake drive store SHALL hold each event of a commit to its version's JSON Schema, as flume's store's schema gives it, before it takes the commit, and SHALL refuse the whole commit where one event fails, naming the event and the place in it where it failed.

#### Scenario: An event its schema refuses

- **WHEN** a test commits to the fake drive store a `PlaceLaunched` and then a `StageStarted` whose place is `abc`
- **THEN** the fake refuses the commit, naming `v1.StageStarted` and `/place`, and takes neither event
