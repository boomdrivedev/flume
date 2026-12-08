## ADDED Requirements

### Requirement: The tables give what version 3's events mean

The places that the profile's tables give SHALL equal the fold's for the events of version 3: a place's row SHALL hold its stream, its launch's priority and its priority now, each wait for room SHALL be a row of its own with its place, stage, begin and end, and a place's end SHALL end its waits that stand open (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: Each event of version 3

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile opened speaking every version of the schema and through the fold, the examples of each event of a place, version 3's among them, then a change of priority, the begin of two waits, the end of one, and the place's end
- **THEN** the profile's `places` equals the fold's, giving the place's stream, its priority now, the first wait ended at its own end's time and the second at the place's end's time

### Requirement: The profile opens a store speaking the versions it is given

The profile SHALL open a drive's store speaking flume-events' spoken versions, and, for a test, a store speaking every version that flume's schema holds, with the same check and makers. Its `speaks` SHALL answer the versions it opened with (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as the cloud speaks it and a store of every version

- **WHEN** the test `the_drive_store_profile_passes_the_drive_store_scenarios` opens a store of `local` through `profiles::drive_store`, and the harness opens one speaking every version of the schema
- **THEN** the first speaks versions 1 and 2 and refuses a commit of `v3.PlaceLaunched` naming it, and the second speaks versions 1, 2 and 3 and takes it
