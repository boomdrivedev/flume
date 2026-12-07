## ADDED Requirements

### Requirement: flume host commits a commit ask's events in one batch

flume host's socket SHALL take `{"ask":"commit","drive":<id>,"events":[...]}`, whose `drive` its form requires, each event as `{"name": "v<N>.<Name>", "args": {...}}` of a version flume's store's schema holds, commit them through that drive's store in one batch, answer one `{"committed": <n>}` line with the number of events the store took, and close the connection (`each-command-of-flume-asks-flume-host`).

#### Scenario: A commit

- **WHEN** the unit test `a_commit_ask_commits_through_the_open_store` asks `commit` naming `local` of flume host's socket with one place's `PlaceLaunched`, served in the kit over an open store, and asks the same again
- **THEN** the first answer is `{"committed": 1}`, the second `{"committed": 0}`, and the store holds the place once

#### Scenario: A failed run's end of version 2

- **WHEN** the unit test `a_commit_ask_takes_a_failed_end_of_version_two` asks `commit` naming `local` with a run's `v1.StageStarted`, then with its `v2.StageEnded` whose outcome is `failed`
- **THEN** each answer is `{"committed": 1}`, and the store holds the run with one end, `failed`

### Requirement: flume host commits nothing of a commit ask its store refuses

Where the drive's store refuses a commit ask's events, or is not open, flume host's socket SHALL answer one `error` line naming why, and SHALL commit nothing (`each-command-of-flume-asks-flume-host`).

#### Scenario: A commit the store refuses

- **WHEN** the unit test `a_refused_commit_ask_commits_nothing` asks `commit` naming `local` with a `PlaceEnded` of a place the store does not hold
- **THEN** the answer is one `error` line naming the place, and the store holds nothing of it

## REMOVED Requirements

### Requirement: flume host answers a commit ask

**Reason**: It ran past 500 characters, which `openspec validate --strict` fails, it stated two behaviours, and OpenSpec's archive keeps every scenario of a MODIFIED requirement, so its halves are requirements of their own.

**Migration**: "flume host commits a commit ask's events in one batch" and "flume host commits nothing of a commit ask its store refuses" state it whole, each with the scenarios that prove it, every scenario under its own name.
