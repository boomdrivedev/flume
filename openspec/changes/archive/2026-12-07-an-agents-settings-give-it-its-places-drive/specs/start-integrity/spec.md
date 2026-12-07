## ADDED Requirements

### Requirement: A start's record holds each drive variable

A start's record SHALL hold a digest of each of its agent's drive variables, keyed by the start's secret over the variable's name and the place's drive, as for each variable of its resolved environment, so the started ack is taken only where each drive variable matches (`an-agents-settings-give-it-its-places-drive`; `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A drive variable's digest

- **WHEN** the host gives `[agents] drive_variables = ["TOOL_DRIVE"]`, and a fix of the drive `drv-a` starts its code agent; then the agent says it started with `TOOL_DRIVE` `local`
- **THEN** the start's record names `TOOL_DRIVE` with the digest of `drv-a`, and the agent's word is not taken, naming `TOOL_DRIVE` as a variable that differs
