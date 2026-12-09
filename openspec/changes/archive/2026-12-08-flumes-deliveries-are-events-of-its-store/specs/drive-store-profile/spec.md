## ADDED Requirements

### Requirement: The profile reads its delivery events in its settled order

The profile SHALL give the events of version 4 that its host's copy of the store committed after a number, each with its number in the store's settled order, from LiveStore's stream of the store's events: those the cloud confirmed where the store has a backend, and every event of its log where it has none (`a-reader-keeps-its-own-position`).

#### Scenario: Delivery events of a store of local

- **WHEN** the test `the_profile_reads_its_delivery_events_after_a_number` opens a store of `local` speaking every version, commits a place's launch, a `v4.Delivery`, the place's end and a `v4.Confirmation`, then reads the delivery events after 0 and after the delivery's number
- **THEN** the first read gives the delivery and the confirmation, each with a number, the confirmation's greater, and no event of version 1; the second gives the confirmation alone

#### Scenario: Read again after an opening

- **WHEN** the same store is shut, opened again and read after 0
- **THEN** it gives the same two events with the same numbers

### Requirement: The profile takes version 4's events into no table

The profile SHALL take each event of version 4 into its event log and into no table, so the places that its tables give are the fold's whatever delivery events the store holds (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A place beside its deliveries

- **WHEN** the test `the_tables_give_what_the_events_mean` commits a place's events and the examples of each event of version 4 through the profile opened speaking every version and through the fold
- **THEN** the profile's `places` equals the fold's

## MODIFIED Requirements

### Requirement: The profile opens a store speaking the versions it is given

The profile SHALL open a drive's store speaking flume-events' spoken versions, and, for a test, a store speaking every version that flume's schema holds, with the same check and makers. Its `speaks` SHALL answer the versions it opened with (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as the cloud speaks it and a store of every version

- **WHEN** the test `the_drive_store_profile_passes_the_drive_store_scenarios` opens a store of `local` through `profiles::drive_store`, and the harness opens one speaking every version of the schema
- **THEN** the first speaks versions 1 and 2 and refuses a commit of `v3.PlaceLaunched` naming it, and the second speaks versions 1, 2, 3 and 4 and takes it
