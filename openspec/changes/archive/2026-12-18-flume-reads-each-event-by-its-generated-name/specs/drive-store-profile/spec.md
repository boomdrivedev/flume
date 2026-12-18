## ADDED Requirements

### Requirement: The profile reads each event it selects by its generated name

The profile SHALL take the name of each event that it selects from the store's log, a live control's ask and its answer, a delivery's four events, and a launch's offer, a take and a decline, from the event's generated type, never from a string it spells. A test SHALL hold each of its selections to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The profile's selections held to the definition

- **WHEN** the unit test `the_profiles_selections_are_held_to_the_definition` reads the profile's selections and checks each as read
- **THEN** they are `v1.LiveControlAsked`; `v1.LiveControlAnswered`; `v4.Delivery`, `v4.Handover`, `v4.Confirmation` and `v4.Known`; and `v1.LaunchOffered`, `v1.LeaseTaken` and `v5.LaunchDeclined`; and the check names nothing of any

### Requirement: The profile's tests search the store's log by generated names

Each test of the profile that searches the store's event log for an event's name SHALL take the name from the event's generated type, and one test SHALL hold the names searched to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The names searched held to the definition

- **WHEN** the test `the_logs_searches_are_held_to_the_definition` checks the names that the profile's tests search the event log for as read, with `v3.PlaceLaunched` passed over, since those tests commit version 1's launch
- **THEN** the names searched are `v1.PlaceLaunched`, `v1.StageEnded`, `v2.StageEnded`, `v1.MoveAnswered` and `v1.LiveControlAnswered`, and the check names nothing
