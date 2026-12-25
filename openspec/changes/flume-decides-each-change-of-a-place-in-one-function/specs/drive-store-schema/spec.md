# Spec Delta

## ADDED Requirements

### Requirement: Version 10 holds every event of a place

Version 10 of flume's store's schema SHALL hold each event that the design lists for a drive's store. Each but `MoveMade`, which a member signs, SHALL be a closed object that holds `place`, `lease`, `cause` and `at` beside its own fields. None SHALL be of a hold.

#### Scenario: The events of version 10
- **WHEN** the test `version_10_holds_the_designs_events` reads the generated names of version 10
- **THEN** they are the 73 names of the design's list, and each but `MoveMade` holds the four shared fields

### Requirement: Version 10's events say what a reader may pass over

An event of version 10 SHALL be marked skippable only where a reader that passes over it gets no state wrong that Flume decides on (`each-event-is-critical-unless-its-schema-marks-it-skippable`).

#### Scenario: The skippable events
- **WHEN** the test `version_10_marks_only_the_designs_events_skippable` reads the schema's marks
- **THEN** the marked events are those that the design's list marks, and no other

### Requirement: An act's start and end are two events with one id

`ActStarted` SHALL hold an act's id, its kind, its stage and run where it has them, and its limit. `ActEnded` SHALL hold the same id, and whether the act was done, failed, reached its limit or did not start, with its words. The tables SHALL hold an act once, and an end of an act that did not begin SHALL be refused.

#### Scenario: An act in the tables
- **WHEN** the test `an_act_opens_and_closes_in_the_tables` commits an act's start and then its end to a scratch store
- **THEN** the act reads open after the first and ended after the second, and an end of an unknown act is refused by name

### Requirement: The tables read each older form of an event

Flume's tables SHALL read each older form of an event that a store holds, beside the newest: `v1.PlaceLaunched`, `v3.PlaceLaunched`, `v9.PlaceLaunched`, `v1.PlaceEnded` and `v9.PlaceEnded` among them. A field that the older form lacks SHALL read as unknown. Flume SHALL write a place's end in version 10's form alone, and SHALL never write two forms of one event (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: A store with older forms
- **WHEN** the test `the_tables_read_each_older_form` fills a scratch store with a place launched by `v1.PlaceLaunched` and ended by `v1.PlaceEnded`, one launched by `v3.PlaceLaunched`, and one that this Flume launches and drops
- **THEN** each place reads with its launch and its end, the first gives no stream and no priority, and the store holds the last one's end as `v10.PlaceEnded` alone

### Requirement: The tables and the fold give one state

Each event of version 10 SHALL have one meaning, which the fold in memory and the store's tables both take. A reader that builds the tables again from the log SHALL get the same tables (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: Any order of events
- **WHEN** the property test `the_fold_and_the_tables_agree` draws runs of events that the writer takes, and folds and stores them
- **THEN** the state from the fold and the state read from the tables are the same
