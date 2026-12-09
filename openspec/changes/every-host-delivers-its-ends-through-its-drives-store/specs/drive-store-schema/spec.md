## MODIFIED Requirements

### Requirement: flume-events gives its store as the cloud speaks it

`flume-events` SHALL list the versions of its store that the cloud speaks, each a version that its schema holds, and each event that names its maker with the field that names it, as the cloud names them (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`, `an-event-that-names-its-maker-is-pushed-by-its-maker`).

#### Scenario: The spoken versions and the maker of a move

- **WHEN** the test `the_store_as_the_cloud_speaks_it` reads the spoken versions and the makers that flume-events gives
- **THEN** the spoken versions are 1, 2 and 4, each one of the schema's versions, version 3 is not among them, the version of a delivery's events is among them, and the one maker is `v1.MoveMade`'s field `by`, which its schema requires
