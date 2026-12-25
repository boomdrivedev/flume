## MODIFIED Requirements

### Requirement: Nothing passed where no layer gives own settings

Where no layer gives the agent's program a key, its profile SHALL be given none, its command SHALL pass none but the one key that lets flume's notices into a session, where its profile reserves one, and status SHALL give the agent no own settings, so the account's own configuration decides the rest (144, 162, 195).

#### Scenario: A host and a repository that give none

- **WHEN** a fix is launched where no layer gives `programs`
- **THEN** the fake agent's command passes no own settings and lists no file, and status gives no own settings (S100, 195)

#### Scenario: A file that gives no key

- **WHEN** the host's `[agents.programs.agent]` names a file holding `{}` and no layer gives a key
- **THEN** the fake agent's command passes no own settings and lists no file, and status names the file with no key (195)
