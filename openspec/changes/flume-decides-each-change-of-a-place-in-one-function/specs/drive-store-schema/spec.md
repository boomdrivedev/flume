# Spec Delta

## ADDED Requirements

### Requirement: Version 10 holds every event of a place

Version 10 of flume's store's schema SHALL hold each event that the design lists for a drive's store. Each SHALL be a closed object that holds `place`, `lease`, `cause` and `at` beside its own fields. None SHALL be of a hold.

#### Scenario: The events of version 10
- **WHEN** the test `version_10_holds_the_designs_events` reads the generated names of version 10
- **THEN** they are the 71 names of the design's list, and each holds the four shared fields

### Requirement: Version 10's events say what a reader may pass over

An event of version 10 SHALL be marked skippable only where a reader that passes over it gets no state wrong that Flume decides on (`each-event-is-critical-unless-its-schema-marks-it-skippable`).

#### Scenario: The skippable events
- **WHEN** the test `version_10_marks_only_the_designs_events_skippable` reads the schema's marks
- **THEN** the marked events are those that the design's list marks, and no other

### Requirement: An act's start and end are two events with one id

`ActStarted` SHALL hold an act's id, its kind, its stage and run where it has them, its limit and the file of what it was given, where it has one. `ActEnded` SHALL hold the same id, and whether the act was done, failed, reached its limit or did not start, with its words.

#### Scenario: An act that ended

- **WHEN** an act of a place begins and ends over the fakes
- **THEN** the store holds one `ActStarted` and one `ActEnded` of one id, and the place reads with no act open

### Requirement: The store keeps each event of a place, and the fold gives its meaning

Flume's store SHALL keep each event of a place whole, in the store's order, and one fold SHALL give what they mean, for every version that a place's events are read in: 1, 2, 3, 8 and 10. The events of versions 6, 7 and 9 SHALL be taken and SHALL change no place (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: Each event's meaning

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event through the profile and through the fold
- **THEN** both give the same places

#### Scenario: A place of the older forms

- **WHEN** the test `a_place_of_the_older_forms_takes_its_next_acts` commits later events of a place launched by `v1.PlaceLaunched`
- **THEN** after each the store gives the fold's facts of the place
