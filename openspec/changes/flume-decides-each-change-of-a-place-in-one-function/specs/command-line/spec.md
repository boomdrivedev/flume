# Spec Delta

## ADDED Requirements

### Requirement: A hook leaves its message whether or not flume host answers

A hook of flume's plugin that has something to say, and the wrapper of a command's run, SHALL write it as a message in the place's folder whether or not a `flume host` answers. It SHALL find the folder by the file that `FLUME_RECORD` names, and SHALL write only where that file is its own start's (`each-command-of-flume-asks-flume-host`).

#### Scenario: Each message with no flume host

- **WHEN** the test `a_hook_leaves_its_message_with_no_flume_host` runs each hook that has something to say, and the wrapper as its command exits with 3, where nothing answers on flume host's socket
- **THEN** each leaves one message in the place's folder that only the host's user can read, the hooks exit 0 naming the socket on their error stream, and the wrapper exits with 3

#### Scenario: Another start's file

- **WHEN** the same test runs a hook whose secret is not that of the file that `FLUME_RECORD` names
- **THEN** it writes nothing and exits 0

### Requirement: No command takes a hold

Flume SHALL have no command, option, tool or move that puts work on hold (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: Each old spelling
- **WHEN** the test `no_command_takes_a_hold` runs `flume hold`, `flume launch` with `--hold` and with `--hold-submission`, and the MCP tool `launch` with `hold` and with `hold_submission`
- **THEN** each is refused as unknown, and no fake records a call

### Requirement: A command names a place by its location or by its kind and name

A command SHALL name a place by its location or by `<kind>--<name>` of
the repository it runs in, the repository being the directory holding a
bare repository and its worktrees, or the main worktree; a place named
by `<kind>--<name>` SHALL be the one at the location the place profile
gives it, or, where the host's store holds none there and holds one at
`<repository>/places/<kind>--<name>`, as an earlier flume made it, that
one (C.1; record 0027).

#### Scenario: Recipients at the launch

- **WHEN** `flume launch` runs with `--recipient madswan/planner` and then with neither, `FLUME_RECIPIENT` set
- **THEN** the first place's recipient is `madswan/planner`, and the second's recipient is the variable's (7)

#### Scenario: Agent settings at the launch

- **WHEN** `flume launch --kind change --agent model=opus --agent verify.model=sonnet` runs, and then with `--agent env.A=1`
- **THEN** the first's construct and code start with `opus` and verify with `sonnet`, each at the `launch` layer, and the second is refused naming `env` as no setting `--agent` gives (7, 32)

#### Scenario: A place named from inside it

- **WHEN** `flume status fix--one --json` runs inside the place `fix--one` of a clone, and `flume status ./fix--one --json` in the directory holding it
- **THEN** each answers that place's status

#### Scenario: Every place under flume's data directory

- **WHEN** `flume launch --kind fix --name one` runs in a clone, and in the main worktree of a bare repository beside its worktrees
- **THEN** each place is under `$XDG_DATA_HOME/flume/places/<id>/`, the two at two locations, nothing in either repository's directory and neither's status showing one, and `flume status fix--one` in the main worktree and in the place answers the bare repository's

#### Scenario: A place made in the repository's directory, named by its kind and name

- **WHEN** a place stands at `<repository>/places/fix--one`, as an earlier flume made it inside a clone's main worktree or beside a bare repository's worktrees, and `flume status fix--one`, `flume launch --kind fix --name one`, `flume drop fix--one` and `flume tidy` run in the repository
- **THEN** status answers that place, the launch is refused naming `fix/one` and makes nothing, and the drop and the tidy remove its worktree and its branch, nothing moved under flume's data directory

### Requirement: needs --to, retry --answers and message --answers

The command line SHALL take `flume needs [--found] --to <role or
address> "<words>"`, `flume retry
<place> --answers <key>` and `flume message <place> --answers <key>
"<words>"`, each answering from the one core in the JSON form and the
person's, and each key as the inbox and status give it (41, 42, 49, 53,
61, 130).

#### Scenario: The forms

- **WHEN** `flume retry change--x --stage construct --answers stage/construct/1/ended-short --words "yes" --json` runs against the fakes
- **THEN** it answers in the JSON form with the place's status

#### Scenario: A stop-short addressed by its role

- **WHEN** a stage's agent of a place in `east` runs `flume needs --to ops "which queue's settings are live?"` against the fakes, with `ops` in its list
- **THEN** the stop-short is taken naming `east/ops`, and its answer says so

#### Scenario: A stop-short addressed to another stream

- **WHEN** the same agent runs `flume needs --to west/ops "which queue's settings are live?"`, with `west/ops` in its list
- **THEN** the stop-short is taken naming `west/ops`, and its answer says so

#### Scenario: A tell's key

- **WHEN** `flume tell change--x --answers stage/construct/1/ended-short "yes" --json` runs against the fakes, the place's construct agent kept open for that stop-short
- **THEN** it answers in the JSON form as `flume message` does, the words delivered as the answer to that stop-short

#### Scenario: A message's key

- **WHEN** `flume message change--x --answers stage/construct/1/ended-short "yes" --json` runs against the fakes, the place's construct agent kept open for that stop-short
- **THEN** it answers in the JSON form, its `act` `message`, the message delivered as the answer to that stop-short

#### Scenario: A key in a wrong form

- **WHEN** `flume retry change--x --answers construct` runs
- **THEN** it is refused naming the forms a key takes, and no agent is ended

## MODIFIED Requirements

### Requirement: A hook that finds no flume host acts on nothing

A hook of flume's plugin that finds no `flume host` on its socket SHALL do nothing but leave its message in the place's folder, where it has one. It SHALL say the refusal on its error stream, naming the socket and the host's service manager, and SHALL exit 0, so it never holds up the agent (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A stop with no flume host

- **WHEN** the end-to-end test `with_no_flume_host_the_stop_leaves_no_process` runs `flume hook stop` in an agent that flume started, where nothing answers on flume host's socket
- **THEN** it exits 0, its error stream names the socket and the service manager, it leaves no process, and the place's held state is as it was

## REMOVED Requirements

### Requirement: A place named by its location or its kind and name

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "A command names a place by its location or by its kind and name".

### Requirement: needs --to, hold --waiting, retry --answers and message --answers

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "needs --to, retry --answers and message --answers".
