# Spec Delta

## MODIFIED Requirements

### Requirement: One interface per seam

There SHALL be exactly one interface for each of the nine seams of
Part B: the place (78 to 83), the kinds (84, 85), the change (86, 87,
127), the agent (88 to 93, 115, 116, 121, 134, 135), the terminal (94
to 98, 122, 136 to 139, 187), the merge queue (99, 101, 117, 125, 126,
133), the store (102 to 104, 128), the window (188, 189) and the drive
store (`each-tool-keeps-its-own-store-for-each-drive`). Each SHALL
offer the operations its section names and no operation of the core's,
and no interface SHALL name a tool (core.1, core.2).

#### Scenario: Each seam's operations

- **WHEN** each seam's scenarios run against its fake
- **THEN** each operation its section of Part B names is exercised, and each scenario cites the clause of its operation

#### Scenario: No tool named outside a profile

- **WHEN** the seams', core's, fakes', suite's and commands' sources are searched for `wt`, `worktrunk`, `openspec`, `claude`, `herdr`, `sluice`, `ghostty` and `osascript` as words
- **THEN** none is found outside a `profiles` directory

## ADDED Requirements

### Requirement: The drive store's operations

The drive store seam SHALL give its store's id, `<store>_<drive>`; SHALL give each place that its events make and that is not removed, in order of its id, or why it cannot be read; and SHALL commit a list of events in order, all or none, or say why not. It SHALL name no tool.

#### Scenario: A commit read back

- **WHEN** the drive store scenarios commit a place's `PlaceLaunched` and a `StageChanged` of it
- **THEN** `places` gives the place with that stage's state and starts

#### Scenario: A commit refused whole

- **WHEN** the scenarios' harness makes the store refuse commits, and a commit of two events is asked
- **THEN** the commit is refused with words, and once the store takes commits again, `places` gives neither event's change

### Requirement: The types of the drive store

The seam SHALL pass flume's events, each of one version of flume's store's schema, and a place as the store gives it: its id, the facts it was launched with, its phase with why its work is over and its commit, its lease, its stages, its questions with their answers, and its ends.

#### Scenario: A place launched twice

- **WHEN** the drive store scenarios commit two `PlaceLaunched` events for one place, the second naming another mark
- **THEN** `places` gives the place once, with the second mark

#### Scenario: A place removed

- **WHEN** the drive store scenarios commit `PlaceRemoved` for a place
- **THEN** `places` no longer gives it
