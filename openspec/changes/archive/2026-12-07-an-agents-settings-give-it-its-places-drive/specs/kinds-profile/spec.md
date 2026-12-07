## ADDED Requirements

### Requirement: A declaration gives no drive variables

A declaration's agents table, a kind's, a stage's, or a repository's for every kind or for a kind it does not declare, that gives `drive_variables` SHALL fail to read, naming the field and that the host gives it, so the launch is refused whole (`an-agents-settings-give-it-its-places-drive`; `a-kind-names-nothing-a-host-owns`).

#### Scenario: A repository's drive variables

- **WHEN** a repository's `.config/flume.toml` gives `[kinds.fix.agents] drive_variables = ["TOOL_DRIVE"]`, or `[agents] drive_variables = ["TOOL_DRIVE"]`
- **THEN** a launch of a fix is refused naming the field and saying that the host gives it, and nothing is made

#### Scenario: A kind's drive variables

- **WHEN** a package's kind declares a stage whose `agents` entry gives `drive_variables = ["TOOL_DRIVE"]`
- **THEN** a launch of that kind is refused naming the stage's `drive_variables`, and nothing is made
