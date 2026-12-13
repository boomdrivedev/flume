## ADDED Requirements

### Requirement: The profile reads its launch and end events in its settled order

The profile SHALL give the `PlaceLaunched` and `PlaceEnded` events of every writer of its store after a number, each with its number in the store's settled order, from LiveStore's stream of the store's events: those the cloud confirmed where the store has a backend, and every event of its log where it has none (`a-reader-keeps-its-own-position`).

#### Scenario: Launch and end events of a store of local

- **WHEN** the test `the_profile_reads_its_launch_and_end_events_after_a_number` opens a store of `local` speaking every version, commits a place's `v1.PlaceLaunched`, a `v4.Delivery`, the place's end and a second place's `v3.PlaceLaunched`, then reads the launch and end events after 0 and after the end's number
- **THEN** the first read gives the two launches and the end, each with a number, the numbers rising, and no delivery; the second gives the second place's launch alone

#### Scenario: Read again after an opening

- **WHEN** the same store is shut, opened again and read after 0
- **THEN** it gives the same three events with the same numbers
