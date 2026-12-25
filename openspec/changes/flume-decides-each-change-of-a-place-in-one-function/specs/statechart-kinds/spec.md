# Spec Delta

## ADDED Requirements

### Requirement: A retry of an agent stage's path is refused naming its runs

A retry that names the path of a statechart kind's agent stage SHALL be refused, naming each run of the stage, or saying that it has none yet, and SHALL end no agent and change nothing (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A stage with two runs, and one not entered

- **WHEN** the engine scenario `a_retry_of_a_stages_path_names_its_runs` retries the path of a stage whose entry has two runs, and the path of a stage that the kind has not entered
- **THEN** the first is refused naming both runs, the second saying that it has none yet, and no agent is opened or ended

## REMOVED Requirements

### Requirement: A retry of a run ends each hold that kept it

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`).
**Migration**: None: no run is kept by a hold.

### Requirement: The other held runs of an entry stay held

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`).
**Migration**: None: each run of an entry starts with it.

### Requirement: A retry by a stage's path gives its words to each run it starts

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`). Only a hold let a retry of an agent stage's path start its runs.
**Migration**: Retry each run by its name.
