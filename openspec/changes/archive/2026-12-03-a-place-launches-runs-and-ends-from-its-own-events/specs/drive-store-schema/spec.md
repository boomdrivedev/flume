## MODIFIED Requirements

### Requirement: Version 1 holds a place's events

Version 1 SHALL hold `PlaceLaunched`, `PlaceEnded`, `StageChanged`, `QuestionAsked`, `QuestionAnswered` and `EndRecorded`, each naming the permission `boomdrive.host.report`. Each SHALL carry `place`, a place's id of 32 hexadecimal digits, and `lease`, a launch's id with a lease's number of at least 1, or null.

#### Scenario: A place's events and their permission

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** each of the six events is there, each names `boomdrive.host.report`, each requires `place` and `lease`, and neither `PlacePhaseChanged` nor `PlaceRemoved` is there

## ADDED Requirements

### Requirement: PlaceLaunched holds the launch's facts alone

`PlaceLaunched` SHALL hold `place`, `lease`, `name`, `kind`, `repository`, `branch`, `base` and `at`, and no other field. `kind` SHALL be the kind's identity as its source spells it, `repository` the repository's `owner/name` or null, and `at` the launch's time in RFC 3339 (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A launch's facts

- **WHEN** the test `place_launched_holds_the_launchs_facts_alone` reads `PlaceLaunched`'s schema and holds its examples to it
- **THEN** it requires exactly those eight fields, each example passes, and an instance that adds `stream` is refused

### Requirement: PlaceEnded holds the work's end

`PlaceEnded` SHALL hold `place`, `lease`, `word`, `commit` and `at`, and no other field. `word` SHALL be one of `landed`, `dropped`, `done` and `refused`; `commit` the landed commit by its id, or null; and `at` the time flume read or took the end.

#### Scenario: An end's facts

- **WHEN** the test `place_ended_holds_the_works_end` reads `PlaceEnded`'s schema and holds its examples to it
- **THEN** it requires exactly those five fields, each example passes, and an instance whose word is `gone` is refused
