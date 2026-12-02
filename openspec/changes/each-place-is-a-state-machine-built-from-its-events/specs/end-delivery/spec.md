## MODIFIED Requirements

### Requirement: A wait drives no settle while a caller keeps watch

A wait SHALL settle nothing and read only the host's state, whether or
not a caller keeps watch: flume host settles each place in its own task,
at its watch's rounds and at each change of the place, and a wait runs
beside every place's task (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: Under a watch

- **WHEN** a wait follows a place while a caller keeps watch
- **THEN** the wait makes no call to any seam but the store, and the place moves on only by the caller's settles

#### Scenario: Attended under any terminal

- **WHEN** a wait follows a place while no caller keeps watch
- **THEN** the wait settles nothing, and its reading answers once flume host's settle of the place records the end it waits on

## REMOVED Requirements

### Requirement: An end written before reads as delivered where it was

**Reason**: No document of a place is read: a place's state is built from its events, and no event holds an end's deliveries of the old form.

**Migration**: None: the documents on a host are moved into events once, before the new flume host runs, as the design says.
