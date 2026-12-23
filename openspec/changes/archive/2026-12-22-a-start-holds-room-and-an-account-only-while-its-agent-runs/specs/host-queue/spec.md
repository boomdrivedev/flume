## ADDED Requirements

### Requirement: Status gives the starts behind each count of room

Status SHALL give, with the host's, each stream's, each label's and each account's agents running, the starts that make that count. Each start SHALL carry its place, stage, identity, its stage's state, its stream, label and account, and its observation. Each count SHALL be the number of its starts, from one reading of the host's starts, whatever each start's close (56, 70; `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`, `a-start-holds-room-only-while-its-agent-lives`).

#### Scenario: Six starts behind a stream's six

- **WHEN** the engine scenario `host queue: status gives the six starts behind a stream's six` runs a stream `build` bounded at six with six live starts, two under the label `operation` and four under none, on the accounts `work-1` and `work-2` of its pool
- **THEN** status gives the host and `build` six running with those six starts, `operation` two with its two, and each account the starts on it, each start with its place, stage, identity, state, stream, label, account and its observation living (56, 70)

#### Scenario: A closed start whose agent still runs

- **WHEN** the engine scenario `host queue: a delivered start whose exit is not heard is among its stream's starts` runs a fix that delivers while the fake terminal holds its agent's exit back, and then sends that exit
- **THEN** status gives the start among its stream's starts with its state delivered and its observation living, and after the exit no count gives it (70)

### Requirement: The person's form names the starts behind each count

The person's form SHALL give, under each stream, each start that holds its room under its label's line, and under a line of its own those with no label, each by its place and stage with its account and its observation; and each account's line SHALL name the starts on it by place and stage (56, 70).

#### Scenario: A stream's starts by label

- **WHEN** the unit test `a_streams_starts_are_given_under_their_labels` gives the person's form of a stream `build` with six starts, two under `operation`, four under none, and its pool's accounts `work-1` and `work-2`
- **THEN** the two are named under `label operation`, the four under `no label: 4 agents running`, each with its account and its observation, and each account's line names its starts
