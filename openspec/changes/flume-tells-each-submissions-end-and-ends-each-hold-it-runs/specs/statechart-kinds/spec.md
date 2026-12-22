# Spec Delta

## ADDED Requirements

### Requirement: A retry of a run ends each hold that kept it

A retry that starts a run on hold SHALL end, in the write that starts it, the hold on the run's name and the hold on its stage's path. No later entry of the stage SHALL wait on either. A hold that kept nothing of the run SHALL stand (`a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it`).

#### Scenario: The stage's hold ends by a retry of its run

- **WHEN** the engine scenario "statechart: a retry of a held run ends its stage's hold, and the next entry runs" launches a kind with its stage's path on hold, retries the run by its name, and has the kind enter the stage again
- **THEN** the place holds no hold after the retry, and the second entry's run starts with no retry

#### Scenario: A hold put after the run began

- **WHEN** the engine scenario "statechart: a retry of a run no hold kept leaves the stage's hold" retries a lost run of a stage whose path a caller held after the run began
- **THEN** the run starts and the hold on the path stands

### Requirement: The other held runs of an entry stay held

Where a retry of one run ends its stage's hold, each other run of the entry that only that hold kept SHALL stay on hold, by a hold on its own name with the same words, since and maker, ended by a retry of that run (`a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it`).

#### Scenario: Two runs, one retried

- **WHEN** the engine scenario "statechart: a retry of one held run leaves its siblings on hold" holds a stage's path whose entry has two runs, retries the first by its name, reads status, and retries the second by its name
- **THEN** after the first retry one agent runs and the second run is on hold with the hold's words and since, and after the second retry both run and the place holds no hold
