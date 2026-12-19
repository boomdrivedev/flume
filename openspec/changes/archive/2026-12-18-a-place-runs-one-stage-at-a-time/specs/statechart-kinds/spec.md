## ADDED Requirements

### Requirement: A session that waits for room is its one run

Each session SHALL have at most one run, a session that waits for room counting as that run. Before a session starts, flume SHALL end the wait for room of each session whose stage no longer works at its entry (30, 49, 70, 175).

#### Scenario: A retry of a session that waits for room

- **WHEN** the conformance scenario "a retry naming a session that waits for room ends its wait" holds the host's room so `main.build#1/1` waits, then retries it with words twice
- **THEN** each retry ends the wait and the session alone waits anew since that retry, with its words, status's current run is `main.build#1/1`, and once room frees one agent opens, given the last retry's words and not the first's (30, 49, 70, 175)

#### Scenario: A waiting session of a passed stage

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3, build's second session waits for room while its first works, and the first delivers so build passes under a join of `any`
- **THEN** build's second session reads stopped, and the store holds its `RoomWaitEnded` before test's session's `StageStarted` (30, 70, 175)
