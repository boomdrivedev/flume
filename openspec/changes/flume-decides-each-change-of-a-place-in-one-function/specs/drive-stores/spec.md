# Spec Delta

## ADDED Requirements

### Requirement: Only a place's queue commits the place's events

`flume host` SHALL commit an event of a place only in a turn of that place's queue. Its socket SHALL take no event of a place from a command (`flume-host-decides-each-places-events-in-turn`, `each-command-of-flume-asks-flume-host`).

#### Scenario: A commit asked over the socket
- **WHEN** the unit test `the_socket_takes_no_event_of_a_place` sends a `commit` ask that holds `v1.PlaceEnded`
- **THEN** flume host refuses it, naming the event, and the store holds no new event

### Requirement: A turn that a stop cut is finished

Where `flume host` stops after it wrote a turn's document and before the store held the turn's events, it SHALL write those events when the place's queue next opens, before any other message of the place. Where the store refuses a turn, the document SHALL read as before the turn.

#### Scenario: A stop between the two writes
- **WHEN** the unit test `a_turn_cut_between_its_two_writes_is_finished` stops flume host after the document's write and starts it again
- **THEN** the store holds the turn's events once, and the state is what the whole turn gives

#### Scenario: A turn the store refuses
- **WHEN** the unit test `a_turn_the_store_refuses_changes_nothing` lets the store refuse a turn's events
- **THEN** the asker gets the store's words, the place reads as before, and no act starts

### Requirement: A drive is served only where its store speaks version 6

`flume host` SHALL serve a drive only where the drive's store speaks version 6 of flume's schema. For any other it SHALL give the reason in `flume status`, naming the drive and the version, and SHALL serve the other drives.

#### Scenario: A store that is behind
- **WHEN** the unit test `a_store_behind_version_6_is_not_served` opens a drive whose store speaks versions 1 to 5
- **THEN** a launch on that drive is refused with the version named, and another drive's launch is taken
