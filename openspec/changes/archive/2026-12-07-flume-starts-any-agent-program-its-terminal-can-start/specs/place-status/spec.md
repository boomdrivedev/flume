## MODIFIED Requirements

### Requirement: Status gives an agent's effort

Status SHALL give the current agent's effort as its layer wrote it, with its layer, the program whose table entry it took, the value passed, and that it was not read back; none where its settings give none. Where the agent's account's environment names the variable its program reads over the effort, status SHALL name that variable as outranking it, never its value, in the JSON form and the person's (`status-gives-each-fact-of-each-place-with-where-it-came-from`).

#### Scenario: An effort from the launch

- **WHEN** status is asked of a place whose agent took `xhigh` from `--agent effort=xhigh`
- **THEN** the agent's settings give the effort `xhigh` from `launch`, passed and not read back, in the JSON and the person's form (S103, 56)

#### Scenario: An effort's table entry

- **WHEN** status is asked of a place whose agent took the `agent` entry of `{ agent = "high", other = "max" }` from `kind`
- **THEN** the agent's effort reads the table as written from `kind`, the entry `agent` and `high` passed, and the person's form names the entry

#### Scenario: An account's variable that outranks it

- **WHEN** status is asked of a place whose agent took `high` from `host-kind` and whose account's `env` names the variable the fake names as read over its effort
- **THEN** the agent's effort names that variable as outranking it, and no value of it (56, 197)

#### Scenario: No effort

- **WHEN** status is asked of a place whose agent's settings give no effort
- **THEN** the agent's settings give no effort, and the JSON form holds no `effort` for it (197)

## ADDED Requirements

### Requirement: Status gives an agent's model

Status SHALL give the current agent's model as its layer wrote it, a table of programs as written, with the layer it came from, the program whose table entry the agent took, none for a name given whole, and the name its command passed. An agent whose settings give no model SHALL be given none, in the JSON form and the person's (`status-gives-each-fact-of-each-place-with-where-it-came-from`).

#### Scenario: A model given whole

- **WHEN** status is asked of a place whose agent took `large` from `--agent model=large`
- **THEN** the agent gives the model `large` from `launch`, no entry and `large` passed, in the JSON and the person's form

#### Scenario: A model's table entry

- **WHEN** status is asked of a place whose agent took the `agent` entry of `{ agent = "large", other = "small" }` from `host-kind`
- **THEN** the agent's model reads the table as written from `host-kind`, the entry `agent` and `large` passed, and the person's form names the entry and the name passed

#### Scenario: No model

- **WHEN** status is asked of a place whose agent's settings give no model
- **THEN** the JSON form holds no `model` for the agent beyond its settings', and the person's form names none

### Requirement: Status names each degraded part of an agent

Status SHALL give, with the current agent, each part of the agent seam that its program's profile does not build, in the parts' order, with how flume reads it: in the JSON form as `degraded`, each with its `part` and `read`, left out where none is, and in the person's form as a line for each. It SHALL name no part degraded that the profile builds (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A profile that offers no hooks

- **WHEN** status is asked of a place whose fake agent offers no send-back, guard or on-quiet and builds every other part
- **THEN** the agent's `degraded` gives `send_back`, `guard` and `on_quiet` in that order, each with how flume reads it, and the person's form a line for each, as `send-back degraded: not offered, so it may go quiet with its deliverable missing`

#### Scenario: A profile that builds every part

- **WHEN** status is asked of a place whose agent's profile builds every part
- **THEN** the agent's JSON holds no `degraded`, and the person's form names no part degraded

#### Scenario: A profile that reads the five from its terminal

- **WHEN** status is asked of a place whose fake agent reads received, asking, own work, ended and last words from its terminal and builds every other part
- **THEN** the agent's `degraded` gives `received`, `asking`, `own_work`, `ended` and `last_words` in that order, each with how flume reads it from the terminal, and the person's form a line for each, as `own work degraded: read from the terminal, none once two settles a minute or more apart read the agent waiting, and running until then`

### Requirement: Status gives the program an account named

Status SHALL give the current agent of a stage whose layers name no program, run on a pool, with its program from `account`, beside the account and where it came from, in the JSON form and the person's (`status-gives-each-fact-of-each-place-with-where-it-came-from`).

#### Scenario: A review on the account's program

- **WHEN** status is asked of a place whose review names no program and started on other-1 of `other` from the strategy
- **THEN** the agent's program reads `other` with its layer `account`, its account other-1 from the strategy, and the person's form says the program came from the account
