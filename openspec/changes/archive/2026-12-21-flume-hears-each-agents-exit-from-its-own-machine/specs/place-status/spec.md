# Spec Delta

## MODIFIED Requirements

### Requirement: Status gives a place's current agent

Status SHALL give a place's current agent with its identity, its
settings each with the layer it came from and its variables each from
its account, each value as written but a variable's, which status names
with the value `<set>` and never gives, its state, its observation beside
its record where they differ, whether it works past its limit, and the command to run under a terminal that prints it,
which names the file holding its environment and holds no value of it
(32, 56; records 0017, 0020).

#### Scenario: Each setting with its layer

- **WHEN** status is asked of a change whose code agent took its model from the repository and `CLAUDE_CONFIG_DIR = "~/.claude-work"` from its account
- **THEN** the agent's settings give the model from `repository` and the variable `CLAUDE_CONFIG_DIR` from `account` as `<set>` (32, 56, S44)

#### Scenario: A token in no answer and no record

- **WHEN** the stage's account gives `CLAUDE_CODE_OAUTH_TOKEN`, and the launch, status as text and as JSON, and a settle are asked
- **THEN** no answer holds the token's value, and it is in no file of flume's state but the printed command's environment file, which the host's user alone may read (32, 56)

#### Scenario: An observation in both forms

- **WHEN** the unit test `status_gives_an_agents_observation` renders an agent observed living and working with its record the same, and one observed exited with code 3 whose record holds it living since 09:41
- **THEN** the JSON form gives the first's `observation` and no `recorded`, and the second's `observation` exited with its code and `recorded` living with its time; the person's form gives `lives, working` and `exited with code 3; recorded living at 09:41`

### Requirement: Status names each degraded part of an agent

Status SHALL give, with the current agent, each part of the agent seam that its program's profile does not build, in the parts' order, with how flume reads it: in the JSON form as `degraded`, each with its `part` and `read`, left out where none is, and in the person's form as a line for each. It SHALL name no part degraded that the profile builds (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A profile that offers no hooks

- **WHEN** status is asked of a place whose fake agent offers no send-back, guard or on-quiet and builds every other part
- **THEN** the agent's `degraded` gives `send_back`, `guard` and `on_quiet` in that order, each with how flume reads it, and the person's form a line for each, as `send-back degraded: not offered, so it may go quiet with its deliverable missing`

#### Scenario: A profile that builds every part

- **WHEN** status is asked of a place whose agent's profile builds every part
- **THEN** the agent's JSON holds no `degraded`, and the person's form names no part degraded

#### Scenario: A profile that reads the five from its terminal

- **WHEN** status is asked of a place whose fake agent reads received, asking, own work and last words from its terminal and builds every other part
- **THEN** the agent's `degraded` gives `received`, `asking`, `own_work` and `last_words` in that order, each with how flume reads it from the terminal, and the person's form a line for each, as `own work degraded: read from the terminal, none once two settles a minute or more apart read the agent waiting, and running until then`
