## MODIFIED Requirements

### Requirement: The store keeps the host's own documents

The store seam SHALL read and write the host's own documents, each
account's spent time and reading in one document, each intent's
affinity and each kept branch's record, by its repository and branch,
by key, compare-and-set on a version as a place's held state is, and
reached by every flume process on the host (102 to 104, 153;
`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A host document written at a moved version

- **WHEN** two writers write one key at the version both read
- **THEN** one write lands and the other is refused as moved (103, 153)

#### Scenario: A kept branch's record by its repository and branch

- **WHEN** the store seam's scenario `store: a kept branch's record is read and written by its repository and branch` writes a record of the branch `fix/one` of one repository and one of `fix/one` of a second repository, then writes nothing under the first
- **THEN** each record reads back as written under its own repository and branch, and after the third write the first reads none and the second reads as written (102, 103; `one-live-place-for-each-repository-kind-and-name`)

## ADDED Requirements

### Requirement: The place seam takes up a kept branch

The place seam's take-up SHALL make a worktree at a place's location on
a branch that stands, with no hook run, only where the branch's head is
the head it is given. It SHALL refuse where the branch stands at another
head or stands not, naming the head it stands at or that none stands,
and where something stands at the location. A refused take-up SHALL
leave the branch where it stood and nothing of its own at the location
(78, 83; `one-live-place-for-each-repository-kind-and-name`).

#### Scenario: Take-up over each place profile

- **WHEN** the place seam's scenario `place: take-up makes a worktree on a branch that stands at the head named, and refuses another head, a branch that stands not and an occupied location` runs against the fake and against the git worktree profile
- **THEN** the worktree reads the branch at the head named, a take-up naming another head is refused naming the branch's head, one of a branch that stands not is refused, one over an occupied location is refused, and after each refusal the branch's head and the location are as they stood (78, 83)
