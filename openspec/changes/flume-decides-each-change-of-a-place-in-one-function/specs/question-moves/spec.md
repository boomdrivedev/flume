# Spec Delta

## MODIFIED Requirements

### Requirement: A move is done only while its question takes it

A move of a question the store does not hold, of a place whose work is over, whose words do not fit it, words for `answer` and `hold` and none for `retry` and `drop`, or that its question takes no longer SHALL be answered not done, with the reason, and nothing done. Flume SHALL claim the move only while its question takes it, in the place's own turn, before or with the first event that changes the place.

#### Scenario: A move its question takes no longer

- **WHEN** a member's `retry` is made on the question of a lost code stage after `flume retry` started the stage again, and flume host does it over the fakes
- **THEN** no agent is started, and the move is answered not done, its words naming `retry` and saying that the question takes no move now

#### Scenario: A retry claimed after a retry

- **WHEN** a member's `retry` of a lost code stage reaches the place's queue after `flume retry` at the host started the stage again
- **THEN** the turn refuses it, naming the question and that it takes no move now, starts no second run, and records nothing

#### Scenario: Words a move does not take

- **WHEN** a member's `retry` with words, and a member's `hold` with none, are made on the question of a lost code stage, and flume host does each over the fakes
- **THEN** each is answered not done, its words naming the move and what it takes, and nothing is started or held

#### Scenario: A move of no question

- **WHEN** a member's move names a question id that the store holds of no question of its place, and flume host does it over the fakes
- **THEN** the move is answered not done, its words naming the question's id

#### Scenario: A move of a place whose work is over

- **WHEN** a member's `retry` is made on the question of a place that the store holds ended `dropped`, and flume host does it over the fakes
- **THEN** the move is answered not done, its words saying that the place's work is over
