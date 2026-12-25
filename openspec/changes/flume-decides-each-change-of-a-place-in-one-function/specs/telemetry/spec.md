# Spec Delta

## ADDED Requirements

### Requirement: A log record at each change

Each change of a place SHALL also go, when a settle or an act reads it,
as a log record in the place's trace, under the span it concerns: a
start, an end, a wait begun or ended, a stall and a
stuck stage. Each record's body SHALL be the change's name alone (217,
218).

#### Scenario: A stage running now

- **WHEN** a stage started an hour ago runs on
- **THEN** the collector holds the start's record under the start's span, the start's span not yet received (217)

## MODIFIED Requirements

### Requirement: A span for each wait

Each wait of a place SHALL be a span from the settle that first read it
to the one that read it ended, naming whether it stalled. A wait whose whom or move changes SHALL end and the
next SHALL begin at the settle that read the change (217; 130).

#### Scenario: A wait that stalls

- **WHEN** a place waits on its caller past five minutes
- **THEN** its wait's span names that it stalled, and a record of the stall goes when the settle reads it (217, 130)

## REMOVED Requirements

### Requirement: A record at each change

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "A log record at each change".
