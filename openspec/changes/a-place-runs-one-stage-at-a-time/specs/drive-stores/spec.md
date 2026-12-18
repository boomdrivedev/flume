## ADDED Requirements

### Requirement: A retry ends a wait before its fresh run

Where the store holds a stage's wait open, a retry of the stage SHALL commit `RoomWaitEnded` of that wait, at the retry's time, before its fresh run's `StageStarted` or `RoomWaitBegan` (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: A retry that ends a wait

- **WHEN** over the fakes, on a full host whose fake drive store speaks versions 1, 2 and 3, a caller retries a code stage that waits for room with words, then again with other words, and the first fix lands
- **THEN** the store gives the stage three waits, the first ended at the first retry, the second begun then and ended at the second, the third begun at the second retry; each `RoomWaitEnded` is committed before the next `RoomWaitBegan`, the two retries' ends before the stage's `StageStarted`; and one agent opens, given the second retry's words and not the first's
