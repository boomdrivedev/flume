## MODIFIED Requirements

### Requirement: A session of an entry that is over starts no agent

A session whose stage no longer works at its entry SHALL start no agent, and a retry naming it SHALL be refused naming the sessions of the entry that works. Before a session starts, flume SHALL end each live agent of such a session as a stop with no force would, and the wait for room of each such session, and the session SHALL wait, its count not begun, while one works on. Each session SHALL have at most one run, a session that waits for room counting as that run (30, 31, 70, 175).

#### Scenario: A retry of an entry that is over

- **WHEN** the conformance scenario "a retry naming a session of a stage's entry that is over is refused" retries `main.build#1/1` once test found work and build was entered again
- **THEN** the retry is refused naming `main.build#2/1`, no agent opens, and `main.build#1/1` stays delivered (30, 49, 175)

#### Scenario: An earlier agent ended before a later session starts

- **WHEN** the conformance scenario "an agent of a passed stage's session working on holds the next stage's session waiting" passes build under a join of `any` while its other session's agent works, and that agent commits test's report before it is quiet
- **THEN** test's session waits until that agent is quiet and ended, then starts, and does not deliver on the report the agent committed (25, 30, 31, 175)

#### Scenario: A retry of a session that waits for room

- **WHEN** the conformance scenario "a retry naming a session that waits for room ends its wait" holds the host's room so `main.build#1/1` waits, then retries it with words twice
- **THEN** each retry ends the wait and the session alone waits anew since that retry, with its words, status's current run is `main.build#1/1`, and once room frees one agent opens, given the last retry's words and not the first's (30, 49, 70, 175)

#### Scenario: A waiting session of a passed stage

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3, build's second session waits for room while its first works, and the first delivers so build passes under a join of `any`
- **THEN** build's second session reads stopped, and the store holds its `RoomWaitEnded` before test's session's `StageStarted` (30, 70, 175)
