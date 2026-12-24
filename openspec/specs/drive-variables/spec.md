# drive-variables Specification

## Purpose
The variables of an agent's environment that the host's settings name and flume sets to the place's drive, so a tool that the agent runs reads that drive's records while flume names no tool: the setting, how it resolves, the value of each variable, and what refuses it.

## Requirements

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

### Requirement: Each drive variable holds the place's drive

At each start, the agent's environment SHALL hold each of its drive variables, set to the id of the drive that its place keeps, under an account or under no pool alike (`an-agents-settings-give-it-its-places-drive`; `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A place of an attached drive

- **WHEN** the host gives `[agents] drive_variables = ["TOOL_DRIVE", "OTHER_DRIVE"]`, and a fix is launched over the fakes naming `drv-a` on a fake host whose attachments name `drv-a`
- **THEN** the fake terminal opens the fix's code agent with `TOOL_DRIVE` and `OTHER_DRIVE` each `drv-a`, beside its account's variables

#### Scenario: A place of local

- **WHEN** the host gives `[agents] drive_variables = ["TOOL_DRIVE"]`, and a fix is launched over the fakes naming no drive
- **THEN** the fake terminal opens the fix's code agent with `TOOL_DRIVE` `local`

#### Scenario: Under no pool

- **WHEN** the host names no pool and gives `[agents] drive_variables = ["TOOL_DRIVE"]`, and a fix is launched naming `drv-a`, which an attachment names
- **THEN** the fix's code agent starts under no account, with `TOOL_DRIVE` `drv-a`

### Requirement: flume sets no drive variable of its own

Where no layer gives `drive_variables`, the agent's environment SHALL hold no variable of its place's drive: flume names no tool's variable, and sets none by default (`an-agents-settings-give-it-its-places-drive`; `code-outside-a-profile-names-no-tool`).

#### Scenario: No layer gives one

- **WHEN** a fix is launched over the fakes naming `drv-a`, and no layer gives `drive_variables`
- **THEN** the fake terminal opens its code agent with its account's variables and flume's own alone, none of them `drv-a`, and status gives no `drive_variables`

### Requirement: A drive variable flume cannot set refuses the configuration

A `drive_variables` that is not a list of strings, a name that is no variable's name, a name given twice in one list, or a name that flume or the terminal sets for every agent, one that starts `FLUME_`, `PATH`, `SHELL`, `OTEL_RESOURCE_ATTRIBUTES` or `TRACEPARENT`, SHALL refuse every launch and start, naming the table, the key and the name, as any fault of the host's configuration does.

#### Scenario: A name that is no variable's

- **WHEN** the host gives `[kinds.fix.agents] drive_variables = ["TOOL-DRIVE"]`, or `["1DRIVE"]`, or `[""]`
- **THEN** every launch and start is refused naming `kinds.fix.agents.drive_variables` and the name

#### Scenario: A name flume sets

- **WHEN** the host gives `[agents] drive_variables = ["FLUME_DRIVE"]`, or `["PATH"]`, or `["TRACEPARENT"]`
- **THEN** every launch and start is refused naming `agents.drive_variables` and the name, and saying that flume or the terminal sets it for every agent

#### Scenario: Not a list of names

- **WHEN** the host gives `[agents] drive_variables = "TOOL_DRIVE"`, or `["TOOL_DRIVE", "TOOL_DRIVE"]`, or `[1]`
- **THEN** every launch and start is refused naming `agents.drive_variables`

### Requirement: A drive variable its account gives refuses the stage

Where the account chosen at a start gives a variable that the agent's drive variables name, that stage SHALL be refused at its start, naming the variable, the account, the stage and the layer that gave `drive_variables`; no agent SHALL start until a retry, and a retry after the host's configuration is mended SHALL start it (`an-agents-settings-give-it-its-places-drive`).

#### Scenario: An account that gives the drive

- **WHEN** the host's pool has one account whose `env` gives `TOOL_DRIVE = "drv-b"`, and the host gives `[agents] drive_variables = ["TOOL_DRIVE"]`
- **THEN** a fix's code stage is refused at its start naming `TOOL_DRIVE`, the account, `code` and `host`, no agent opens, and a retry after `drive_variables` is removed starts it
