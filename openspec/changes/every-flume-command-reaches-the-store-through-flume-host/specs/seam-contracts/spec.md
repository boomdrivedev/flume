## MODIFIED Requirements

### Requirement: The drive store's operations

The drive store seam (`each-tool-keeps-its-own-store-for-each-drive`) SHALL give its store's id, `<store>_<drive>`; SHALL give each place that its events make and that is not removed, in order of its id, or why it cannot be read; SHALL give one place by its id, or none; and SHALL commit a place's events in order, all or none, at the base its caller read of the place, or say why not. Where the store no longer holds that base, the commit SHALL answer moved and take nothing. It SHALL name no tool.

#### Scenario: A commit read back

- **WHEN** the drive store scenarios commit a place's `PlaceLaunched` and a `StageChanged` of it, at the base of no place
- **THEN** `places` gives the place with that stage's state and starts, and so does a read of the place by its id

#### Scenario: A commit refused whole

- **WHEN** the scenarios' harness makes the store refuse commits, and a commit of two events is asked
- **THEN** the commit is refused with words, and once the store takes commits again, `places` gives neither event's change

#### Scenario: A commit at a base the store no longer holds

- **WHEN** the drive store scenarios commit a place's launch, then commit a `StageChanged` at the base of no place, and then at the launched place's base with its mark changed
- **THEN** both later commits are answered moved, and the place is as its launch made it

#### Scenario: No such place

- **WHEN** the drive store scenarios read a place by an id that they never committed
- **THEN** the read gives none
