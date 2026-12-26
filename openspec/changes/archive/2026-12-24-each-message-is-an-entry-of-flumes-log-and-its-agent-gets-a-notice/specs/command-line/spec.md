## ADDED Requirements

### Requirement: A message takes no bound

`flume message` SHALL take no `--within`, refused as an option it does not know, and `flume hook` SHALL know no `deliver`. Its help SHALL say that a message to a place waits at its agent's address, that a notice tells the agent, and that status gives it (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: The option refused

- **WHEN** the test `message_takes_no_bound` in `crates/flume/tests/command_line.rs` runs `flume message fix--one "words" --within 1m`, then `flume message --help`
- **THEN** the first exits with a usage error that names `--within` and records nothing, and the help names `flume inbox` and no bound

## MODIFIED Requirements

### Requirement: tell is message's alias

`flume tell <place> <words>`, with any flag `flume message` takes, SHALL
run as `flume message` and answer as it does; `flume --help` SHALL list
`message` and not `tell` (53; record 0069).

#### Scenario: A caller not yet moved

- **WHEN** `flume tell change--x "go on" --json` runs against the fakes, the place's agent waiting
- **THEN** the message waits at the place's agent's address, the answer is the one `flume message change--x "go on" --json` gives, its `act` `message`, and `flume --help` names `message` alone

### Requirement: message to an address answers with its key

`flume message <stream>/<role> "<words>"` SHALL answer, in the JSON form
and the person's, the delivery's key, the address and what the act
found of the address: its run woken, live or waiting for room, its
standing agent, carried, or its notice posted (53, 61, 214).

#### Scenario: Through the binary

- **WHEN** `flume message east/planner "look at the nightly job" --json` runs against the fakes, the address's run live and working
- **THEN** the JSON gives the key `message/east/planner/<token>`, the address `east/planner` and its run live, and the exit is 0
