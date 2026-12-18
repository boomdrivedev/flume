## ADDED Requirements

### Requirement: flume-events gives each event's name by its generated type

`flume-events` SHALL give the name `v<N>.<Name>` of each event from the type that weir's generator writes for it, in a constant context, so a reader names an event by its type and a type that the definition no longer holds fails the reader's build. It SHALL spell no name of its own (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The names of three types

- **WHEN** the test `each_type_gives_its_generated_name` reads the names of the types of version 1's `LaunchOffered`, version 3's `PlaceLaunched` and version 5's `LaunchDeclined`
- **THEN** they are `v1.LaunchOffered`, `v3.PlaceLaunched` and `v5.LaunchDeclined`, each among the definition's names

### Requirement: flume-events holds a selection of names to its definition

`flume-events` SHALL give one check of a selection of names, the names a reader reads and the names it passes over. The check SHALL name each name of either list that the definition lacks, and each name of the definition that names, in another version, an event that the reader reads and that neither list holds. A selection that it names nothing of SHALL pass (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: Selections held to the definition

- **WHEN** the test `a_selection_is_held_to_the_definition` checks `v1.StageEnded` read alone, then with `v2.StageEnded` passed over, then `v1.PlaceMoved` read, then `v1.PlaceLaunched` and `v1.PlaceEnded` read
- **THEN** the first names `v2.StageEnded`, the second names nothing, the third names `v1.PlaceMoved`, and the fourth names `v3.PlaceLaunched`

### Requirement: flume-events names each maker's event by its generated type

`flume-events` SHALL take the name of each event that names its maker from the event's generated type, and a test SHALL hold the list of makers to the definition with the check (`an-event-that-names-its-maker-is-pushed-by-its-maker`, `a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The makers held to the definition

- **WHEN** the test `the_makers_are_held_to_the_definition` checks the names of the makers' events as read
- **THEN** the one maker is `v1.MoveMade`'s field `by`, and the check names nothing
