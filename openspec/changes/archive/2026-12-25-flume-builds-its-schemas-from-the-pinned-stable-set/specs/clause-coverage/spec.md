# Spec Delta

## MODIFIED Requirements

### Requirement: The suite selects the store's events by their generated names

Each scenario of the suite that selects flume's store's events by name, by filtering, finding, counting or comparing an event's name, SHALL take the name from one list of the suite's, made from the events' generated types, and never from a string or a part of one that it spells. One test SHALL hold the list, with the versions the suite passes over, to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The suite's selections held to the definition

- **WHEN** the unit test `the_suites_selections_are_held_to_the_definition` checks the suite's list as read, with `v1.StageStarted`, `v1.PlaceLaunched`, `v7.LaunchOffered`, `v9.Delivery` and `v9.Handover` passed over, which flume host commits none of over the fakes
- **THEN** the list is `v8.StageStarted`, `v1.StageEnded`, `v2.StageEnded`, `v3.PlaceLaunched`, `v1.PlaceEnded`, `v1.LaunchOffered`, `v3.PlacePriorityChanged`, `v3.RoomWaitBegan`, `v3.RoomWaitEnded`, `v4.Delivery` and `v4.Handover`, and the check names nothing

#### Scenario: The scenarios that select by name

- **WHEN** the tests `the_engine_passes_its_scenarios`, `the_drive_store_agrees_with_status`, `flume_host_takes_the_launches_the_cloud_offers` and `flume_host_gives_each_launch_and_end_past_a_number` run the scenarios that select the store's events by name
- **THEN** each passes
