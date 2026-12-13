## ADDED Requirements

### Requirement: The drive store gives its launch and end events after a number

The drive store seam SHALL give the `PlaceLaunched` and `PlaceEnded` events that the store's settled order holds after a number, every writer's, each with its number in that order, the numbers rising, or why the store cannot be read. A store that wraps another SHALL forward it, and the socket's client SHALL ask flume host for it (`a-reader-keeps-its-own-position`, `each-command-of-flume-asks-flume-host`).

#### Scenario: The drive store's launch and end events over the fake and the profile

- **WHEN** the drive store scenario `launch_and_end_events_after_a_number` commits a place's launch, a run's start, a `v4.Delivery`, the place's end and a second place's launch, and reads the launch and end events after 0, then after the end's number
- **THEN** the first read gives the two launches and the end in the order they were committed, with rising numbers, and no run and no delivery; the second gives the second place's launch alone

#### Scenario: Through flume host's socket

- **WHEN** the unit test `a_launches_ask_gives_the_stores_launch_and_end_events` commits a place's launch and its end to `local` through flume host's socket, and asks `launches` naming `local` after 0, then after the launch's number
- **THEN** the first answer gives the launch and the end with the numbers the store gave them, as the open store gives them, and the second gives the end alone
