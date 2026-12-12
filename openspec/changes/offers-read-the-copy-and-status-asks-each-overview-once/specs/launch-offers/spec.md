## ADDED Requirements

### Requirement: An offer's decision reads the copy

flume host's decision of an open offer SHALL read the launch's base as
the host's copy holds it, where its merge queue lands it, else at
`origin` as the copy holds it, else the host's own branch, with no call
to a remote; a decision is made at each run of the lead, and it is no
act. The launch from the host's won take SHALL read its base where the
remote holds it, as every launch does
(`a-host-fetches-only-for-an-act-even-under-load`,
`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: An offer waiting for room

- **WHEN** the engine scenario `calls` brings an offer of a change on `main` into a stream bound at no agent and decides the drive's offers at each of 100 rounds
- **THEN** the host declines it once, naming `room`, each decision reads `main` with the fake merge queue's `base_held`, and the fakes log no `base_revision` and no `origin_branch`
