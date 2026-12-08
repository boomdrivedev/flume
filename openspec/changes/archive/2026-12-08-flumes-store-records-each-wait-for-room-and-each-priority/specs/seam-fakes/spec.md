## ADDED Requirements

### Requirement: The fake drive store speaks the versions a test gives it

The fake drive store SHALL speak the versions of flume's store that a test gives it, and flume-events' spoken versions where a test gives none. It SHALL refuse the whole commit where an event is of a version it does not speak, naming the event, and take none of its events, as weir-resident's commit refuses it.

#### Scenario: An event of a version the fake does not speak

- **WHEN** the test `the_fake_drive_store_speaks_the_versions_a_test_gives_it` commits a place's `v3.PlaceLaunched` to a fake drive store as it opens, then gives the fake versions 1, 2 and 3 and commits it again
- **THEN** the first commit is refused naming `v3.PlaceLaunched`, the fake gives no place, and the second commit is taken
