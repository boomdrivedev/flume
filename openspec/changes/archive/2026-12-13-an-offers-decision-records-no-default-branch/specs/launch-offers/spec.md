## ADDED Requirements

### Requirement: An offer's decision records no default branch

An offer's decision SHALL record no default branch. Where the offer names no base and the host's copy names no default branch, the decision SHALL read the binding and the base at a branch the copy names, with no git process, and SHALL NOT decline the offer for that lack alone. The launch from the won take SHALL read the default branch as every launch does, and a lack it finds there SHALL end the place refused under the lease (`flumes-reads-start-no-git-process`).

#### Scenario: A decision over a copy that names no default branch

- **WHEN** the engine scenario `a_decision_records_no_default_branch` brings an offer naming no base, of a clone whose copy names no default branch, into a stream bound at no agent, and decides the drive's offers three times
- **THEN** the decisions read the binding at the clone's `main` alone, the host declines the offer once, naming `room`, and the fakes log no `record_default_branch`, no `origin_branch` and no `base_revision`

#### Scenario: A lack the take's launch finds

- **WHEN** the engine scenario `a_lack_the_takes_launch_finds_ends_refused` brings an offer naming no base, of a clone whose copy names no default branch and whose `origin` is out of reach, decides the offers, settles the take and decides them again
- **THEN** the first decision takes the offer and records nothing, the take's launch is refused naming `remote set-head origin`, and the store holds the take's place launched and ended `refused`
