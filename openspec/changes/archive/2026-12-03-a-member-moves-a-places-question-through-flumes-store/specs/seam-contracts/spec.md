## MODIFIED Requirements

### Requirement: The drive store's operations

The drive store seam (`each-tool-keeps-its-own-store-for-each-drive`) SHALL give its store's id, `<store>_<drive>`; SHALL give each place that its events make and that is not removed, in order of its id, or why it cannot be read; SHALL give each move that it holds with no answer, in order of its id, or why it cannot be read; and SHALL commit a list of events in order, all or none, or say why not. It SHALL name no tool.

#### Scenario: A commit read back

- **WHEN** the drive store scenarios commit a place's `PlaceLaunched`, a `StageStarted` of its code stage and a `StageEnded` of that run
- **THEN** `places` gives the place with the code stage, its run under its id and number, and the run's end with its outcome

#### Scenario: A commit refused whole

- **WHEN** the scenarios' harness makes the store refuse commits, and a commit of two events is asked
- **THEN** the commit is refused with words, and once the store takes commits again, `places` gives neither event's change

#### Scenario: A move and its answer read back

- **WHEN** the drive store scenarios commit a place's `PlaceLaunched`, a `QuestionAsked` and a `MoveMade` of that question, and then the move's `MoveAnswered`
- **THEN** after the move, `places` gives the question with its id, its time and its moves and the place's move with no answer, and the moves with no answer give it; after its answer, `places` gives the move with its answer, and the moves with no answer give none

### Requirement: The types of the drive store

The seam SHALL pass flume's events, each of one version of flume's store's schema, and a place as the store gives it: its id, its lease, the facts it was launched with, its end with its outcome and commit, its stages by their names, each with its runs and each run's ends, its questions with their ids, times, moves, holds and answers, and each move made on its questions with its answer.

#### Scenario: A place launched twice

- **WHEN** the drive store scenarios commit two `PlaceLaunched` events for one place, the second at another time
- **THEN** `places` gives the place once, launched at the first's time

#### Scenario: A place removed

- **WHEN** the drive store scenarios commit a place's `PlaceEnded`
- **THEN** `places` still gives the place, with its end
