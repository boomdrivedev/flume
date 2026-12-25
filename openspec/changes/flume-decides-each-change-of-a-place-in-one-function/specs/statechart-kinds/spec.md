# Spec Delta

## ADDED Requirements

### Requirement: A retry of an agent stage's path is refused naming its runs

A retry that names the path of a statechart kind's agent stage SHALL be refused, naming each run of the stage, or saying that it has none yet, and SHALL end no agent and change nothing (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A stage with two runs, and one not entered

- **WHEN** the engine scenario `a_retry_of_a_stages_path_names_its_runs` retries the path of a stage whose entry has two runs, and the path of a stage that the kind has not entered
- **THEN** the first is refused naming both runs, the second saying that it has none yet, and no agent is opened or ended

### Requirement: A launch of a statechart kind makes its place

A launch of a statechart kind from a repository's declaration or a launch's SHALL make its place, keep the kind and the text of the templates flume binds, `stage` and `command`, as the launch read them, record its statechart's first state as the engine starts it, and settle the place once, so a first stage's sessions start at the launch (2, 21, 175, 176).

#### Scenario: A statechart kind launched

- **WHEN** a repository declares a statechart kind whose one region starts at a state running the stage template with one agent, and it is launched
- **THEN** the launch makes the place, its held state holds the kind's statechart and the text of both templates, its region holds its initial state, and the stage's one session has started (2, 21, 175, 176)

### Requirement: A simple kind's place runs by flume's own rules

A place of a simple kind SHALL run by flume's own rules whatever statechart kinds do, holding no statechart, and nothing of it ticked on the engine (21, 177, core.41).

#### Scenario: A change@2 place

- **WHEN** a place of flume's own change@2 is settled by an engine built anew after a restart while its code stage repeats
- **THEN** its next repetition, its verify stage and its submission run by flume's own rules, and no tick is made for it (21, 140, 177, S77)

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

### Requirement: A launch of a statechart kind is taken

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A launch of a statechart kind makes its place".

### Requirement: A simple kind's place runs as before

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A simple kind's place runs by flume's own rules".
