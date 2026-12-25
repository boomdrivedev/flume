# Spec Delta

## ADDED Requirements

### Requirement: A command asks flume host for each act

A command that acts on a place SHALL send its request, with an id that it makes, to `flume host` and SHALL act on nothing itself. Where no `flume host` answers, it SHALL refuse before it does anything, naming the socket (`each-command-of-flume-asks-flume-host`).

#### Scenario: A drop from the command line
- **WHEN** the test `a_command_asks_flume_host_and_acts_on_nothing` runs `flume drop` over fakes of the outside with flume host's socket served in the test
- **THEN** the command's own fakes record no call, flume host's record one close, and the command prints the place's status

#### Scenario: No flume host
- **WHEN** the same test runs `flume drop` with no socket served
- **THEN** the command refuses naming the socket, and no fake records a call

### Requirement: A command waits for the end of what it asked

A command SHALL print its answer once each act that its request began has ended, or once its own time limit passes. At the limit it SHALL say that the request is taken and what still runs. A command that is cut off SHALL leave the request as it stands.

#### Scenario: A command that is cut off
- **WHEN** the test `a_request_goes_on_when_its_command_ends` ends a retry's command while the agent opens
- **THEN** the agent opens, and the act's end is in the store

#### Scenario: A limit that passes
- **WHEN** the test `a_command_says_what_still_runs` asks for a stop whose close does not answer in the command's limit
- **THEN** the command says that the stop is taken and that the close of the agent still runs
