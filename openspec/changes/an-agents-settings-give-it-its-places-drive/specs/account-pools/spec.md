## MODIFIED Requirements

### Requirement: A stage's pool

Accounts SHALL exist only in pools. A stage's pool SHALL be its
stream's, else the host's own; a stage with neither SHALL run under no
account, with no account's variable beyond the login environment. A pool SHALL name its accounts
in order, a strategy, `fill-first`, `least-busy` or `most-left`, and a
threshold, 90 where it states none, and an account a name, a program,
an `env`, an optional bound and an optional reading (29, 144, 184, 185,
C.7; `an-agents-settings-give-it-its-places-drive`).

#### Scenario: The stream's pool before the host's

- **WHEN** `[streams.work] pool = "work"` and `[host] pool = "personal"`, and fix@1 places run in `work` and in `default`
- **THEN** the place in `work` takes accounts of `work` and the place in `default` accounts of `personal` (144)

#### Scenario: No pool anywhere

- **WHEN** the host names no pool
- **THEN** every agent starts under no account, its environment the login environment with no account's variable, and no account's variable named in its settings (29, 144)

#### Scenario: No pool, and a drive variable

- **WHEN** the host names no pool and gives `[agents] drive_variables = ["TOOL_DRIVE"]`
- **THEN** every agent starts under no account, its environment the login environment with `TOOL_DRIVE` its place's drive and no account's variable
