## ADDED Requirements

### Requirement: Status gives an agent's drive variables with their layer

Status SHALL give an agent's `drive_variables` with its settings, the names as written in their order, with the layer they came from, in the JSON form and the person's. An agent whose layers give none SHALL be given no `drive_variables` (`an-agents-settings-give-it-its-places-drive`).

#### Scenario: From the host's kind

- **WHEN** the host gives `[kinds.fix.agents] drive_variables = ["TOOL_DRIVE", "OTHER_DRIVE"]`, and status is asked of a fix of the drive `drv-a` whose code agent started
- **THEN** status gives the agent's `drive_variables` `["TOOL_DRIVE", "OTHER_DRIVE"]` from `host-kind`, the place's drive `drv-a`, and no value of either variable among its account's variables
