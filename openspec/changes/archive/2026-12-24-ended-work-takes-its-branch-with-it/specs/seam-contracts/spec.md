# Spec Delta

## MODIFIED Requirements

### Requirement: The type of an end with nothing left to do

The held state SHALL hold the end of a place with nothing left to do with its words and the commit at the branch's head that flume compared, keyed `over/nothing`. An end written with no commit SHALL read back with none. It SHALL serialize to JSON and back unchanged, its key SHALL be read back from its token alone, its recipients SHALL be each of the place's, and a notice SHALL carry it.

#### Scenario: The end round-trips

- **WHEN** held state that holds the end, for the recipients `east/planner` and `boomdrive`, is written and read back
- **THEN** it reads back equal, `over/nothing` reads back to its key, and the end is noticed and owed to both

#### Scenario: An end of an older flume

- **WHEN** held state whose end `over/nothing` holds words and no commit is read and written again
- **THEN** the end reads back with its words and no commit, and is written with no field for one

## ADDED Requirements

### Requirement: The place seam removes a branch at the commit its work ended at

The place seam's remove-branch SHALL take the commit that a place's work ended at with nothing left to do, or none. Where the branch's head is that commit, it SHALL remove the branch, whatever commits the branch holds. Where the head is another, or no commit is given, it SHALL keep a branch that holds a commit whose change the base lacks, naming the commits (`the-place-seam-makes-and-removes-a-worktree-all-or-nothing`).

#### Scenario: Remove-branch over each place profile

- **WHEN** the place seam's scenario `place: remove-branch removes a branch holding a change its base lacks at the commit its work ended at, and keeps one whose head moved past it, naming its commits` runs against the fake and against the git worktree profile
- **THEN** a branch at the commit given is removed and reads gone after, and one with a commit past it is kept naming that commit, its head as it stood
