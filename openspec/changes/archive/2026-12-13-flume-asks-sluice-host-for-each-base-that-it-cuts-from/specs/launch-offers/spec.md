## MODIFIED Requirements

### Requirement: An offer's decision reads the copy

flume host's decision of an open offer SHALL read the launch's base as
the host's copy holds it, where its merge queue lands it, else at
`origin`, else the host's own branch, asking the host's fetcher
nothing; a decision is made at each run of the lead, and it is no act.
The launch from the host's won take SHALL read its base through the
host's fetcher, as every launch does
(`a-host-fetches-only-for-an-act-even-under-load`,
`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: An offer waiting for room

- **WHEN** the engine scenario `calls` brings an offer of a change on `main` into a stream bound at no agent and decides the drive's offers at each of 100 rounds
- **THEN** the host declines it once, naming `room`, each decision reads `main` with the fake merge queue's `base_held`, and the fake fetcher logs no `head` and no `record_default_branch`

### Requirement: A host decides an offer from its copy

flume host SHALL resolve an open offer's launch for its take or its decline with the base as the host's copy holds it: where its merge queue lands it, else `origin/<base>`, else the clone's own branch, with no call to a remote, no ask of the host's fetcher and no git process. Only a launch from a won take SHALL read its base as a launch reads it (`flumes-reads-start-no-git-process`, `sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: A decision reads the copy

- **WHEN** the engine scenario `an_offers_decision_reads_the_copy` brings an offer of a clone whose merge queue lands its base, then one of a clone whose binding names no merge queue, and flume host decides the store's offers three times
- **THEN** the store holds a take of each, the fake fetcher logs no `head` and no `record_default_branch`, and each take's kinds were read at the base as the copy holds it

### Requirement: An offer's decision records no default branch

An offer's decision SHALL record no default branch. Where the offer names no base and the host's copy names no default branch, the decision SHALL read the binding and the base at a branch the copy names, with no git process, and SHALL NOT decline the offer for that lack alone. The launch from the won take SHALL read the default branch as every launch does, and a lack it finds there SHALL end the place refused under the lease (`flumes-reads-start-no-git-process`).

#### Scenario: A decision over a copy that names no default branch

- **WHEN** the engine scenario `a_decision_records_no_default_branch` brings an offer naming no base, of a clone whose copy names no default branch, into a stream bound at no agent, and decides the drive's offers three times
- **THEN** the decisions read the binding at the clone's `main` alone, the host declines the offer once, naming `room`, and the fake fetcher logs no ask: no `record_default_branch` and no `head`

#### Scenario: A lack the take's launch finds

- **WHEN** the engine scenario `a_lack_the_takes_launch_finds_ends_refused` brings an offer naming no base, of a clone whose copy names no default branch and whose `origin` is out of reach, decides the offers, settles the take and decides them again
- **THEN** the first decision takes the offer and records nothing, the take's launch is refused naming `remote set-head origin`, and the store holds the take's place launched and ended `refused`
