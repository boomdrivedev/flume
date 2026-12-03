## MODIFIED Requirements

### Requirement: The tables are what the events mean

The places that the profile's tables give SHALL equal the places that flume's fold of the same events gives, for every event of version 1. A place's row SHALL hold its launch's facts and its end, each run and each end of a run a row of its own, each question a row taken once by its key, with its id, its time, its words now, its moves now, its last hold and when it ended, and its answer, and each move a row with its answer. The store SHALL keep a place once its document goes.

#### Scenario: Each event of a place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event of a place, in an order the fold reads, through the profile and through the fold, a hold's end and a change of words among them
- **THEN** the profile's `places` equals the fold's, and an answer of a question the store never asked is refused, naming the question

### Requirement: The profile's commit holds each event against the store

The profile SHALL hold a commit's launches, ends, runs, runs' ends, questions, their later acts and answers of moves against the places its tables give, as the guard of a repeated commit says, the place of a run's end found by its run's id and the place that holds a question's or a move's id found by that id, and SHALL commit only what the guard takes, one commit at a time, so two commits at once never take one fact twice.

#### Scenario: A launch committed twice

- **WHEN** the test `a_repeated_launch_commits_nothing` commits one place's `PlaceLaunched` twice through the profile, and then a `PlaceLaunched` of that place with another branch
- **THEN** the store's event log holds one `PlaceLaunched` of the place, and the third commit is refused, naming the place

#### Scenario: An end of a run committed twice

- **WHEN** the test `a_repeated_end_of_a_run_commits_nothing` commits a place's launch and a run's `StageStarted` through the profile, then the run's `StageEnded` alone twice, then its end 3
- **THEN** the store's event log holds one `StageEnded` of the run, and the last commit is refused, naming the run

#### Scenario: An answer of a move committed twice

- **WHEN** the test `a_repeated_answer_of_a_move_commits_nothing` commits a place's launch and a `MoveMade` through the profile, then the move's `MoveAnswered` done, then its `MoveAnswered` not done
- **THEN** the store's event log holds one `MoveAnswered` of the move, and the profile gives the move answered done

## ADDED Requirements

### Requirement: The profile gives the moves with no answer, and a wait on them

The profile SHALL give each move that its store holds with no answer, in order of its id, and a wait through weir-resident on those moves, which a commit that changes them wakes, whether flume committed it or the store's sync brought it (`a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`).

#### Scenario: A move committed and answered

- **WHEN** the test `a_move_committed_wakes_the_wait_on_the_moves` opens flume's store through the profile in weir-resident's kit, takes the wait on the moves, and commits a place's launch and a `MoveMade` to the open store, and then the move's `MoveAnswered`
- **THEN** the wait wakes after the move and the profile gives it as a move with no answer, and the wait wakes after its answer and the profile gives no move
