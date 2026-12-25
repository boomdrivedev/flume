# Spec Delta

## ADDED Requirements

### Requirement: The place seam moves a branch aside

The place seam SHALL rename a branch that no worktree holds to a name it is given, at the head it is given, with every commit. It SHALL refuse where the branch stands at another head or a branch of the new name stands, leaving both as they were. Where the branch is gone and the new name stands at that head, it SHALL answer that it is done (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A rename over each place profile

- **WHEN** the place seam's scenario `place: move-aside renames a branch at the head named, answers a second time as done, and refuses another head and a name that stands` runs against the fake and against each place profile
- **THEN** the branch stands under the new name at its head, the second ask changes nothing, and each refusal leaves every branch as it was

## MODIFIED Requirements

### Requirement: The types the seams pass

The seams SHALL pass one type for each of: a launch with its priority and
its recipients (2, 3, 7, 8, 70, 130); a place and
its held state, its priority and each stage's wait for room among it
(62, 70, 73 to 76, 102 to 104); a kind with its stages as read-kinds
returns them (18, 23); a deliverable in one of the six forms (24); and a
prompt and its parts (27, 28). Each SHALL serialize to JSON and back
unchanged.

#### Scenario: A type round-trips

- **WHEN** a value of each type is written to JSON and read back
- **THEN** it equals the value written

#### Scenario: A kind with two agents or two deliverables

- **WHEN** a kind's stage carries two agents or two deliverables as read-kinds returns them
- **THEN** the type keeps both, so the core can refuse the kind (4, 23)
