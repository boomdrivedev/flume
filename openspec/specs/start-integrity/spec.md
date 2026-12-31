# start-integrity Specification

## Purpose
A start checked against the settings it was given: the start's record
of its program and its variables' digests, compared by the agent's own
SessionStart hook before it acks, and a start that began without them
ended and started afresh, never sent a prompt.

## Requirements

### Requirement: A start records what its agent runs under

At each start flume SHALL record, as the start's `start_record`, the
agent's program, its account and,
for each variable of its resolved environment and `FLUME_AGENT`,
`FLUME_PLACE` and `FLUME_STAGE`, a digest keyed by the start's secret
over the variable's name and value, and never a value; the variables a
terminal sets for itself and the login environment beneath the settings
SHALL not be in it (161; core.10, core.30).

#### Scenario: The record holds no value

- **WHEN** a start's resolved environment gives `CLAUDE_CONFIG_DIR` and a token
- **THEN** its held record names both with digests, the token's value is in no held state, answer or log, and a digest computed with another secret differs (161)

#### Scenario: What the terminal sets is left out

- **WHEN** the herdr profile sets `PATH` and `SHELL` on the pane for the start
- **THEN** neither is in the start's record (161)

### Requirement: What the agent program keeps from its hooks is in no record

A start's record SHALL leave out each variable the agent program keeps
from every process it starts, as its profile's `withheld` names them,
since the program's word that it started cannot show them (161).

#### Scenario: A token the program keeps to itself

- **WHEN** a start's account gives `AGENT_HOME` and `AGENT_TOKEN`, and the agent program keeps `AGENT_TOKEN` from every process it starts
- **THEN** the start's record names `AGENT_HOME` and not `AGENT_TOKEN`, the agent is started with both, and its word that it started is taken (161)

### Requirement: The started ack is taken only where the record matches

The agent's word that it started SHALL be taken only where its program,
every variable the record names and, where the record names a mode its
profile reads back, its mode match the start's record; an agent whose
word shows otherwise SHALL not be the stage's, and its start SHALL be
read as started without its settings, naming each variable that differs
by its name, whether the program did, and a mode that did by the mode
asked and the mode begun (35, 135, 161, 162).

#### Scenario: A variable missing

- **WHEN** a start's agent says it started with every `FLUME_*` of its start and no `CLAUDE_CONFIG_DIR`, which its record names
- **THEN** no started ack is recorded, `started` reads no, and the start reads started without its settings, naming `CLAUDE_CONFIG_DIR` as missing (135, 161)

#### Scenario: Everything matches

- **WHEN** a start's agent says it started with its program, its mode and every variable as its record names them
- **THEN** the started ack is taken and its prompt is sent (35, 37)

#### Scenario: Another mode

- **WHEN** a start's record names the mode `all`, and its agent says it started with every variable as recorded but in the mode `ask-each`
- **THEN** no started ack is recorded, and the start reads started without its settings, naming the mode asked `all` and the mode begun `ask-each` (135, 161, 162)

### Requirement: A stage whose agent began without its settings starts afresh

flume SHALL end an agent that began without its settings once quiet and
start its stage afresh under the settings resolved then, with no
caller's word and counting toward no bound of the kind's; a fresh start
that begins without its settings again, or a start so begun that is
not quiet by the stage's limit, SHALL be never begun, naming the same;
status SHALL name each variable by its name alone, and a mode that
differed by the mode asked and the mode begun (31, 35, 112, 161, 162).

#### Scenario: A pane brought back without its environment

- **WHEN** a code stage starts under work-1 and its program comes up in a pane that lacks work-1's `CLAUDE_CONFIG_DIR`
- **THEN** the hook acks nothing, flume ends that agent once quiet and starts code afresh under work-1 with its environment, status naming `CLAUDE_CONFIG_DIR` as missing with no value, and the kind's bound is not counted (S65)

#### Scenario: Twice in a row

- **WHEN** the fresh start's agent also comes up without `CLAUDE_CONFIG_DIR`
- **THEN** the stage ends never begun, its end naming `CLAUDE_CONFIG_DIR`, delivered to the place's recipients once (35, 43, 161)

#### Scenario: Never quiet by the stage's limit

- **WHEN** an agent begun without `CLAUDE_CONFIG_DIR` still runs own work at the stage's limit
- **THEN** the stage ends never begun, its end naming `CLAUDE_CONFIG_DIR`, and no prompt was sent to it (35, 43, 161)

#### Scenario: No prompt to the agent ended

- **WHEN** a start reads started without its settings
- **THEN** no prompt is sent to its agent from then until flume ends it, and one its program held back at its first prompt is not sent again (37, 161)

#### Scenario: A mode the account's configuration disables

- **WHEN** a code stage's settings give `full`, and its agent begins in another mode, as its account's configuration disabling the mode leaves it, at its start and at the fresh start after it
- **THEN** flume ends the first agent once quiet and starts code afresh, counting no bound, and the fresh start is never begun, its end and status naming the mode asked and the mode it began in (S67, 35, 161, 162)

### Requirement: A start records the mode its profile passes

At each start flume SHALL record in the start's `start_record` the mode
its agent's profile passes, and none where its settings give none (161,
162; core.10).

#### Scenario: The mode as passed

- **WHEN** a start's settings give `edits`, which its profile passes as `edit-files`, and another start's settings give no mode
- **THEN** the first start's record names the mode `edit-files` and the second's names none (161, 162)

### Requirement: A mode its program names only at the first prompt

Where the agent's program names its mode only at its start's first
prompt, flume SHALL compare the mode in the agent's word at that
prompt; where it differs, that word SHALL not be taken as received, and
the start SHALL be read as started without its settings although its
started ack was taken (37, 161, 162).

#### Scenario: Another mode at the first prompt

- **WHEN** a start's record names the mode `all`, its agent's word that it started is taken, and its word at its start's first prompt names `ask-each`
- **THEN** the prompt is sent once and not received, the start reads started without its settings, naming the mode asked `all` and the mode begun `ask-each`, and no prompt is sent to it again before flume ends it (37, 161, 162)

### Requirement: A profile that reads no mode back compares none

Where the agent's profile does not read back the mode its program began
in, a start SHALL record the mode its profile passes and compare none,
and status SHALL say the mode was not read back (161, 169).

#### Scenario: The fake reading no mode back

- **WHEN** the fake agent's profile reads no mode back, and a start's settings give `edits`
- **THEN** the start's record names the value passed, its word that it started is taken with no mode in it, and status gives the agent's mode as not read back (161, 169)

### Requirement: A carried start's record names the session it resumes

At a start that carries a conversation flume SHALL record, in the
start's record, the session the start resumes, and SHALL record none at
any other start (146, 161, 179; core.10).

#### Scenario: The session recorded

- **WHEN** a start carries the conversation of session `s-1`, and another start of the place carries none
- **THEN** the first start's record names `s-1` and the second's names no session (161, 179)

### Requirement: The started ack is taken only in the session the record names

Where a start's record names a session, the agent's word that it
started SHALL be taken only where it names that session; otherwise the
start SHALL read started without its settings, saying it came up in
another conversation than the one it resumes, and naming no session
(35, 135, 161, 179).

#### Scenario: Another session

- **WHEN** a start's record names the session `s-1`, and its agent says it started with every variable as recorded in the session `s-2`
- **THEN** no started ack is recorded, and the start reads started without its settings, saying it came up in another conversation, naming neither session (161, 179)

#### Scenario: The session resumed

- **WHEN** a start's record names the session `s-1`, and its agent says it started in `s-1` with every variable as recorded
- **THEN** the started ack is taken and its prompt is sent (35, 37, 179)

### Requirement: What flume sets for an agent's telemetry is in no record

`OTEL_RESOURCE_ATTRIBUTES` and `TRACEPARENT` as flume sets them for an
agent SHALL be in no start's record and SHALL never be compared, so
whether flume sends changes no started ack; a variable of either name
that the start's account gives SHALL be in no start's record either,
since flume rewrites the first while it sends, and SHALL be named with
its layer among the start's settings as any account's variable is
(161, 216, 219; core.10, core.30; record 0067).

#### Scenario: The ack taken whatever telemetry gave

- **WHEN** a start runs on a host that sends, and its agent's word that it started reports `OTEL_RESOURCE_ATTRIBUTES` and `TRACEPARENT` as flume set them, and another start's word reports neither
- **THEN** both starts' records name neither variable, and each word is taken (161, 216)

#### Scenario: An account's variable of either name is in no record

- **WHEN** a start's account gives `OTEL_RESOURCE_ATTRIBUTES` as `team=ops` and a `TRACEPARENT`, beside a variable of its own
- **THEN** the start's record names the account and holds its own variable's digest and neither of the two (161, 219)

### Requirement: A start's record holds each drive variable

A start's record SHALL hold a digest of each of its agent's drive variables, keyed by the start's secret over the variable's name and the place's drive, as for each variable of its resolved environment, so the started ack is taken only where each drive variable matches (`an-agents-settings-give-it-its-places-drive`; `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A drive variable's digest

- **WHEN** the host gives `[agents] drive_variables = ["TOOL_DRIVE"]`, and a fix of the drive `drv-a` starts its code agent; then the agent says it started with `TOOL_DRIVE` `local`
- **THEN** the start's record names `TOOL_DRIVE` with the digest of `drv-a`, and the agent's word is not taken, naming `TOOL_DRIVE` as a variable that differs

### Requirement: A start's record stands in its own file before its agent opens

The core SHALL write each start's record, an agent's and a command's run's alike, to `ran/<identity>/record.json` in the place's own folder, readable by the host's user alone, before the terminal opens it. The file SHALL hold no variable's value and not the start's secret. The start's environment SHALL name the file as `FLUME_RECORD`, which no start's record holds (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: The file stands at the open

- **WHEN** a fix starts under an account that gives `AGENT_HOME` and `AGENT_TOKEN`
- **THEN** the command the fake terminal opens names the file as `FLUME_RECORD` and lists it, the file reads back as the start's held record, and it holds neither a value of the two variables nor the start's secret

#### Scenario: A resume has a file of its own

- **WHEN** a hibernated stage's start is resumed under a new secret
- **THEN** the resumed agent's `FLUME_RECORD` names another file than the first agent's, and that file reads back as the record of the resumed start

#### Scenario: A start through the launcher

- **WHEN** a fix starts on a fake agent whose profile does not build started, and a command stage runs
- **THEN** each command names its own `FLUME_RECORD`, and each file reads back as the record of its start

### Requirement: Each start is given its own address

Each start of an agent and of a command's run SHALL be given `FLUME_RECIPIENT`, its own place's address. No call that flume makes of a terminal SHALL pass on a variable of another start, so nothing that outlives a start holds one (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: Two starts of two places

- **WHEN** a stage of each of two places starts, the second while flume runs in the environment of the first
- **THEN** each agent's `FLUME_RECIPIENT` is its own place's address, and the terminal's own process holds no variable of either start

### Requirement: Each agent is given its correlation id

Each start of an agent of a place that keeps an origin of its claims SHALL be given the variables that its repository's claim store gives for it, for Boom `BOOM_CORRELATION`: the id of the elaboration that its place runs, or the place's own id where no elaboration started it. A store that takes no such id gives none. The start's record SHALL hold the variable's digest (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).

#### Scenario: An elaboration's agent, and another's

- **WHEN** the engine scenario `an_agent_is_given_its_elaboration` launches a place from an offer that names an elaboration, and one from an offer that names none, in a repository that binds a claims profile
- **THEN** the first's agent is given the elaboration's id and the second's the place's own `store_id`, and each `PlaceLaunched` names what its offer named
