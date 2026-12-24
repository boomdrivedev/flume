# Spec Delta

## MODIFIED Requirements

### Requirement: The host's agents tables give drive variables

Each agents table of the host's configuration MAY give `drive_variables`, a list of names of variables. An agent's `drive_variables` SHALL be resolved at its start from the host's layers alone, taken whole from the first that gives it: the host's for the repository and kind, for the repository's every kind, for the kind, for the place's stream, for every agent, a stage's own first in each. Else it SHALL be none (`an-agents-settings-give-it-its-places-drive`).

#### Scenario: From the host's kind

- **WHEN** the host gives `[kinds.fix.agents] drive_variables = ["TOOL_DRIVE"]`
- **THEN** a fix place's code agent starts with `drive_variables` `["TOOL_DRIVE"]` from `host-kind`

#### Scenario: A stage's own before its kind's

- **WHEN** the host gives `[kinds.change.agents] drive_variables = ["TOOL_DRIVE"]` and `[kinds.change.agents.stages.verify] drive_variables = ["OTHER_DRIVE"]`
- **THEN** a change place's code agent starts with `["TOOL_DRIVE"]` and its verify agent with `["OTHER_DRIVE"]`, each from `host-kind`

#### Scenario: The host's kind before its stream

- **WHEN** the host gives `[kinds.fix.agents] drive_variables = ["TOOL_DRIVE"]` and `[agents.streams.work] drive_variables = ["OTHER_DRIVE"]`, and a fix runs in the stream `work`
- **THEN** its code agent starts with `["TOOL_DRIVE"]` from `host-kind`

#### Scenario: An empty list before a farther layer

- **WHEN** the host gives `[agents] drive_variables = ["TOOL_DRIVE"]` and `[repositories."/r".agents] drive_variables = []`
- **THEN** a fix's agent in `/r` starts with no drive variable, its `drive_variables` `[]` from `host-repository`, and a fix's agent in `/s` with `["TOOL_DRIVE"]` from `host`

#### Scenario: Read at each start

- **WHEN** the host's `[agents] drive_variables` changes from `["TOOL_DRIVE"]` to `["OTHER_DRIVE"]` while a change's code agent works
- **THEN** code's agent keeps `TOOL_DRIVE`, and verify's agent starts with `OTHER_DRIVE` and no `TOOL_DRIVE`
