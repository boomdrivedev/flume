## ADDED Requirements

### Requirement: The drive store names a place's launch and end events by their generated names

The drive store seam SHALL take the names of the events that its read of launches and ends gives, a place's launch of each version and its end, from their generated types, and a test SHALL hold them to the definition with flume-events' check, so a new version of a launch or an end fails that test until the seam reads it or passes it over (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The launch and end events held to the definition

- **WHEN** the unit test `the_launch_and_end_events_are_held_to_the_definition` checks the seam's launch and end events as read
- **THEN** they are `v1.PlaceLaunched`, `v3.PlaceLaunched` and `v1.PlaceEnded`, and the check names nothing
