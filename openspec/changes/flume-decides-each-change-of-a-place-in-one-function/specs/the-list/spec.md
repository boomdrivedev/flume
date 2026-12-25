# Spec Delta

## ADDED Requirements

### Requirement: The list gives each place a line under its repository

The core SHALL answer the list with a line for each place on the host
that it lists, a place that landed or was dropped only where every
place is asked and a tidied place whose document stays among them then,
under the place's repository: `<kind>--<name> · <stage> · <state>`, the
stage the place's line names without a repeating stage's group, and the
state in the words the place's line gives it; a part the place has none
of left out (56, 62, 63, 139, 200).

#### Scenario: A working fix and a construct that waits

- **WHEN** the list is asked of a host holding a fix place named one whose code agent works and a change place named two whose kind has its construct stage wait for its caller, both of the repository `/r`
- **THEN** it gives under `/r` the lines `change--two · construct · waiting for a retry · waits on its caller` and `fix--one · code · working` in that order (47, 56, 130, 200)

#### Scenario: A repeating stage and a place being made

- **WHEN** the list is asked of a change@2 place whose code stage repeats at its second task group, and of a place a launch is still making
- **THEN** the first's line is `change--parser · code · working`, with no group, run or tasks, and the second's names no stage and reads `being made` (140, 200)

#### Scenario: Places of two repositories

- **WHEN** the list is asked of a host holding places of the repositories `/b` and `/a`
- **THEN** it gives `/a`'s places first and then `/b`'s, each repository's by `<kind>--<name>` (200)

## MODIFIED Requirements

### Requirement: The list gives none of a place's long words

Neither the list's lines nor its JSON SHALL hold a stop-short's words, a readiness step's words, a failed submission's words,
a teardown's words, or an agent's last words;
`flume status` gives each of them of the place (56, 200).

#### Scenario: Every long word left to status

- **WHEN** the list is asked of places whose stop-short says `which design?`, whose readiness step failed with `moon setup` printing `no toolchain`, whose submission failed with `check failed`, and whose agent's last words are `done for now`
- **THEN** none of those words is in the list's JSON, and status of each place gives them (42, 47, 12, 112, 200)

## REMOVED Requirements

### Requirement: The list gives a line for each place under its repository

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "The list gives each place a line under its repository".

### Requirement: The list says held for each place that waits on a hold

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`).
**Migration**: The line of a place that waits on its caller says for what: `waiting for a retry` or `waiting on an answer`.
