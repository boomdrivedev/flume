## MODIFIED Requirements

### Requirement: flume-events gives its store as the cloud speaks it

`flume-events` SHALL list the versions of its store that flume writes, each a version that its schema holds and that the cloud speaks, and each event that names its maker with the field that names it, as the cloud names them (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`, `an-event-that-names-its-maker-is-pushed-by-its-maker`). It SHALL name the version that holds a host's decline of an offer, and list it.

#### Scenario: The spoken versions and the maker of a move

- **WHEN** the test `the_store_as_the_cloud_speaks_it` reads the spoken versions, the makers and the version of a decline that flume-events gives
- **THEN** the spoken versions are 1, 2, 4 and 5, each one of the schema's versions, version 3 is not among them, the version of a delivery's events and the version of a decline are among them, the version of a decline is 5, and the one maker is `v1.MoveMade`'s field `by`, which its schema requires
