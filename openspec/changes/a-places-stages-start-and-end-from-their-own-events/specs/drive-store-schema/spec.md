## MODIFIED Requirements

### Requirement: Version 1 holds a place's events

Version 1 SHALL hold `PlaceLaunched`, `PlaceEnded`, `StageStarted`, `StageEnded`, `QuestionAsked` and `QuestionAnswered`, each naming the permission `boomdrive.host.report` and carrying `lease`, a launch's id with a lease's number of at least 1, or null. Each but `StageEnded` SHALL carry `place`, a place's id of 32 hexadecimal digits. `StageEnded` SHALL name its run by `run_id`.

#### Scenario: A place's events and their permission

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** each of the six events is there, each names `boomdrive.host.report` and requires `lease`, each but `StageEnded` requires `place`, `StageEnded` requires `run_id`, and none of `PlacePhaseChanged`, `PlaceRemoved`, `StageChanged` and `EndRecorded` is there

### Requirement: PlaceLaunched holds the launch's facts alone

`PlaceLaunched` SHALL hold `place`, `lease`, `name`, `kind`, `repository`, `branch`, `base` and `launched_at`, and no other field. `kind` SHALL be the kind's identity as its source spells it, `repository` the repository's `owner/name` or null, and `launched_at` the launch's time in RFC 3339 (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A launch's facts

- **WHEN** the test `place_launched_holds_the_launchs_facts_alone` reads `PlaceLaunched`'s schema and holds its examples to it
- **THEN** it requires exactly those eight fields, each example passes, and an instance that adds `stream` is refused, and one that names its time `at` is refused

### Requirement: PlaceEnded holds the work's end

`PlaceEnded` SHALL hold `place`, `lease`, `outcome`, `commit` and `ended_at`, and no other field. `outcome` SHALL be one of `landed`, `dropped`, `done` and `refused`; `commit` the landed commit by its id, or null; and `ended_at` the time flume read or took the end.

#### Scenario: An end's facts

- **WHEN** the test `place_ended_holds_the_works_end` reads `PlaceEnded`'s schema and holds its examples to it
- **THEN** it requires exactly those five fields, each example passes, an instance whose outcome is `gone` is refused, and one that names its outcome `word` is refused

## ADDED Requirements

### Requirement: StageStarted holds a run's start

`StageStarted` SHALL hold `run_id`, `place`, `lease`, `stage`, `run` and `started_at`, and no other field. `run_id` SHALL be a UUID version 7 in its hyphenated lower-case form, `stage` the stage's name, `run` the run's number within its stage, at least 1, and `started_at` the time flume took the start (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A run's start

- **WHEN** the test `stage_started_holds_the_runs_start` reads `StageStarted`'s schema and holds its examples to it
- **THEN** it requires exactly those six fields, each example passes, an instance whose `run_id` is a UUID version 4 is refused, and one whose `run` is 0 is refused

### Requirement: StageEnded holds a run's end

`StageEnded` SHALL hold `run_id`, `lease`, `end`, `outcome` and `ended_at`, and no other field. `run_id` SHALL be the id of the run it ends, `end` the end's number within its run, at least 1, `outcome` one of `delivered`, `ended-short`, `finished`, `lost` and `never-begun`, and `ended_at` the time flume read the end (`each-leased-event-names-its-lease-and-each-act-runs-once`).

#### Scenario: A run's end

- **WHEN** the test `stage_ended_holds_the_runs_end` reads `StageEnded`'s schema and holds its examples to it
- **THEN** it requires exactly those five fields, each example passes, an instance whose outcome is `stuck` is refused, and one that names a `place` is refused
