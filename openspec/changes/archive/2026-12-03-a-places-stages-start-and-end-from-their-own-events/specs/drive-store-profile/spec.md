## MODIFIED Requirements

### Requirement: The tables are what the events mean

The places that the profile's tables give SHALL equal the places that flume's fold of the same events gives, for every event of version 1. A place's row SHALL hold its launch's facts and its end, each run of a stage a row of its own, and each end of a run a row of its own. The store SHALL keep a place once its document goes.

#### Scenario: Each event of a place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event of a place, in an order the fold reads, through the profile and through the fold
- **THEN** the profile's `places` equals the fold's

### Requirement: The profile's commit holds each event against the store

The profile SHALL hold a commit's launches, ends, runs and runs' ends against the places its tables give, as the guard of a repeated commit says, the place of a run's end found by its run's id, and SHALL commit only what the guard takes, one commit at a time, so two commits at once never take one fact twice.

#### Scenario: A launch committed twice

- **WHEN** the test `a_repeated_launch_commits_nothing` commits one place's `PlaceLaunched` twice through the profile, and then a `PlaceLaunched` of that place with another branch
- **THEN** the store's event log holds one `PlaceLaunched` of the place, and the third commit is refused, naming the place

#### Scenario: An end of a run committed twice

- **WHEN** the test `a_repeated_end_of_a_run_commits_nothing` commits a place's launch and a run's `StageStarted` through the profile, then the run's `StageEnded` alone twice, then its end 3
- **THEN** the store's event log holds one `StageEnded` of the run, and the last commit is refused, naming the run
