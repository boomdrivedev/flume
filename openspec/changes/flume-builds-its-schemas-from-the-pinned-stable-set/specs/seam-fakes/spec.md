# Spec Delta

## MODIFIED Requirements

### Requirement: The fake drive store speaks the versions a test gives it

The fake drive store SHALL speak the versions of flume's store that a test gives it, and every version flume-events gives where a test gives none. It SHALL refuse the whole commit where an event is of a version it does not speak, naming the event, and take none of its events, as weir-resident's commit refuses it.

#### Scenario: An event of a version the fake does not speak

- **WHEN** the test `the_fake_drive_store_speaks_the_versions_a_test_gives_it` commits a place's `v3.PlaceLaunched` to a fake drive store given every version but 3, then to one as it opens
- **THEN** the first commit is refused naming `v3.PlaceLaunched`, the fake gives no place, and the second commit is taken

### Requirement: The fake drive store numbers each event it takes

The fake drive store SHALL number each event it takes by its place among every event it took, from 1, and SHALL give the events of version 4 after a number with those numbers. A test SHALL be able to commit events as another host's copy, which the fake keeps in its order and never gives (`a-reader-keeps-its-own-position`).

#### Scenario: Numbers among every event

- **WHEN** the test `the_fake_drive_store_numbers_each_event_it_takes` commits a place's launch, a `v4.Delivery`, a `v4.Delivery` as another host's copy and a `v4.Confirmation`, the fake as it opens, and reads the delivery events after 0
- **THEN** it gives the first delivery numbered 2 and the confirmation numbered 4, and not the other host's delivery

### Requirement: The fake drive store holds each event to its schema

The fake drive store SHALL hold each event of a commit to its version's JSON Schema, as flume's store's schema gives it, before it takes the commit, and SHALL refuse the whole commit where one event fails, naming the event and the place in it where it failed.

#### Scenario: An event its schema refuses

- **WHEN** a test commits to the fake drive store a `PlaceLaunched` and then a `StageStarted` whose place is `abc`
- **THEN** the fake refuses the commit, naming `v8.StageStarted` and `/place`, and takes neither event
