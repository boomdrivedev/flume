## ADDED Requirements

### Requirement: launch gives no drive variables by --agent

`flume launch --agent [<stage>.]drive_variables=<value>` SHALL be refused, naming `drive_variables` and saying that the host's configuration gives it, and nothing SHALL be launched (`an-agents-settings-give-it-its-places-drive`; `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`).

#### Scenario: A launch that names a drive variable

- **WHEN** `flume launch --kind fix --agent drive_variables=TOOL_DRIVE` runs, and then with `--agent code.drive_variables=TOOL_DRIVE`
- **THEN** each is refused naming `drive_variables` and saying that the host's configuration gives it, and nothing is launched
