# Spec Delta

## MODIFIED Requirements

### Requirement: The profile opens a store speaking the versions it is given

The profile SHALL open a drive's store speaking flume-events' spoken versions, and, for a test, a store speaking every version that flume's schema holds, with the same check and makers. Its `speaks` SHALL answer the versions it opened with (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as the cloud speaks it and a store of every version

- **WHEN** the test `the_drive_store_profile_passes_the_drive_store_scenarios` opens a store of `local` through `profiles::drive_store`, and the harness opens one speaking every version of the schema
- **THEN** the first speaks versions 1, 2 and 4, takes a `v4.Delivery` and refuses a commit of `v3.PlaceLaunched` naming it, and the second speaks versions 1, 2, 3, 4 and 5 and takes it

## ADDED Requirements

### Requirement: The profile reads each launch's offers, takes and declines in its settled order

The profile SHALL give each launch's offers, takes and declines from LiveStore's stream of the store's events, of every writer: those the cloud confirmed where the store has a backend, in their order there, and every event of its log where it has none. It SHALL give no event of the host's that waits for the cloud to confirm it (`one-host-at-a-time-holds-a-launchs-numbered-lease`).

#### Scenario: Offers, takes and declines of a store of local

- **WHEN** the test `the_profile_reads_offers_takes_and_declines_in_settled_order` opens a store of `local` speaking every version, brings planning's offer at lease 1, another host's take of it and an offer at lease 2 as its sync would, commits the host's own decline of lease 2, and reads the offers
- **THEN** the launch's newest lease is 2 with its expiry, lease 1 holds the other host's take, and lease 2 holds the host's decline with its lack and words

#### Scenario: Read again after an opening

- **WHEN** the same store is shut, opened again and its offers read
- **THEN** they are the same

### Requirement: The profile takes version 5's event into no table

The profile SHALL take `v5.LaunchDeclined` into its event log and into no table, so the places that its tables give are the fold's whatever declines the store holds (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: A place beside a decline

- **WHEN** the test `the_tables_give_what_the_events_mean` commits a place's events and the examples of `v5.LaunchDeclined` through the profile opened speaking every version and through the fold
- **THEN** the profile's `places` equals the fold's
