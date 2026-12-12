## MODIFIED Requirements

### Requirement: The merge queue seam reads the copy

The merge queue seam SHALL give `base_held`, a base where its profile
says it lives as the host's copy holds it, and `copies`, the age of
each remote's copy of a repository as the merge queue keeps it, each
with no call to a remote. `base_revision` SHALL stay the read of an
act alone: a launch's base, a launch from a take, a submit and a take
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 126).

#### Scenario: The calls of reads under load

- **WHEN** 100 rounds of a settle, a status of every place, a status of each of five live bolts, a status of the repository, a wake of a live role's address and a decision of a drive's offers, with one offer into a stream with no room, run over the fakes, six seconds of the fake host's clock apart
- **THEN** the fakes log no `origin_branch` and no `base_revision` for them, the offer's base is read with `base_held` at each decision, and the offer is declined once, naming `room`

## ADDED Requirements

### Requirement: The merge queue seam reads a repository once

The merge queue seam SHALL give `read_repository`: the newest
submission of each branch asked, as read-submission gives them, and
the copies of the repository, as copies gives them, in one read, so a
status reads each repository's merge queue once. With no branch asked,
it SHALL read no submission
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 58).

#### Scenario: A repository's read with no branch

- **WHEN** the unit test `a_repository_is_read_with_its_copies_and_only_the_branches_asked` asks the fake merge queue, which keeps the seam's own `read_repository`, with no branch, then with two
- **THEN** the first gives no submission and the repository's copies, reading no submission, and the second gives one submission for each branch, read once
