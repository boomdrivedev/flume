## MODIFIED Requirements

### Requirement: The profile opens a store speaking the versions it is given

The profile SHALL open a drive's store speaking flume-events' spoken versions, and, for a test, a store speaking every version that flume's schema holds, with the same check and makers. Its `speaks` SHALL answer the versions it opened with (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as the cloud speaks it and a store of every version

- **WHEN** the test `the_drive_store_profile_passes_the_drive_store_scenarios` opens a store of `local` through `profiles::drive_store`, and the harness opens one speaking every version of the schema
- **THEN** the first speaks versions 1, 2, 4 and 5, takes a `v4.Delivery` and a `v5.LaunchDeclined` and refuses a commit of `v3.PlaceLaunched` naming it, and the second speaks versions 1, 2, 3, 4 and 5 and takes it
