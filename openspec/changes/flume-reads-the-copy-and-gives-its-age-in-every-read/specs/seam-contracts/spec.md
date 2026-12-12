## ADDED Requirements

### Requirement: The merge queue seam reads the copy

The merge queue seam SHALL give `base_held`, a base where its profile
says it lives as the host's copy holds it, and `copies`, the age of
each remote's copy of a repository as the merge queue keeps it, each
with no call to a remote. `base_revision` SHALL stay the read of an
act alone: a launch's base, a submit and a take
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 126).

#### Scenario: A conflict's base read from the copy

- **WHEN** the fake merge queue decides a submission in conflict and its record names no base, and the next settle reads the outcome
- **THEN** the settle reads the base with `base_held`, and the fake logs no `base_revision`

#### Scenario: The calls of reads under load

- **WHEN** 100 rounds of a settle, a status of every place, a status of each of five live bolts and a wake of a live role's address run over the fakes, six seconds of the fake host's clock apart
- **THEN** the fakes log no `origin_branch` and no `base_revision` for them
