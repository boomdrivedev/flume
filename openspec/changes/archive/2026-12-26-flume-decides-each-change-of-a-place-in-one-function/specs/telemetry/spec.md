# Spec Delta

## ADDED Requirements

### Requirement: A log record at each change

Each change of a place SHALL also go, when a settle or an act reads it, as a log record in the place's trace, under the span it concerns: a start, an end, a wait begun or ended, a stall and a stuck stage. Each record's body SHALL be the change's name alone (217, 218).

#### Scenario: A stage running now

- **WHEN** a stage started an hour ago runs on
- **THEN** the collector holds the start's record under the start's span, the start's span not yet received (217)

## MODIFIED Requirements

### Requirement: A span for each wait

Each wait of a place SHALL be a span from the settle that first read it to the one that read it ended, naming whether it stalled. A wait whose whom or move changes SHALL end and the next SHALL begin at the settle that read the change (217; 130).

#### Scenario: A wait that stalls

- **WHEN** a place waits on its caller past five minutes
- **THEN** its wait's span names that it stalled, and a record of the stall goes when the settle reads it (217, 130)

### Requirement: The host's reading reads the places once

The host's reading, at a settle of the watch's, SHALL give the places standing and each stream's agents and room from one reading of the places, and SHALL count the live places on each base place's branch from it.

#### Scenario: Twenty base places read the places once

- **WHEN** the unit test `the_hosts_reading_and_the_list_read_the_places_once` takes the host's reading over 20 base places, each with one live place on its branch
- **THEN** it reads every place once, and counts the 20 base places as waiting on the places on their branches

## REMOVED Requirements

### Requirement: A record at each change

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "A log record at each change".
