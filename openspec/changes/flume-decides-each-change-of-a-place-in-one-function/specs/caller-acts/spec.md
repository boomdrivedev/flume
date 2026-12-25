# Spec Delta

## ADDED Requirements

### Requirement: A launch, a drop, a done and a tidy are asked of flume host

`flume launch`, `flume drop`, `flume done` and `flume tidy` SHALL send their request, with an id that the command makes, to `flume host` and SHALL act on nothing themselves. `flume launch` SHALL resolve the launch first, in its own process and environment. Where no `flume host` answers, it SHALL refuse before it does anything, naming the socket (`each-command-of-flume-asks-flume-host`).

#### Scenario: A drop from the command line
- **WHEN** the test `a_command_asks_flume_host_and_acts_on_nothing` runs `flume drop` over fakes of the outside with flume host's socket served in the test
- **THEN** the command's own fakes record no call, flume host's record one close, and the command prints the place's status

#### Scenario: No flume host
- **WHEN** the same test runs `flume drop` with no socket served
- **THEN** the command refuses naming the socket, and no fake records a call

### Requirement: A command waits for the end of what it asked

A command that asks `flume host` so SHALL print its answer once each act that its request began has ended, or once its own time limit passes. At the limit it SHALL say that the request is taken and what still runs. A command that is cut off SHALL leave the request as it stands.

#### Scenario: A command that is cut off
- **WHEN** the test `a_request_goes_on_when_its_command_ends` ends a launch's command while the setup runs
- **THEN** the setup ends, the first stage starts, and the act's end is in the store

#### Scenario: A limit that passes
- **WHEN** the test `a_command_says_what_still_runs` asks for a drop whose close does not answer in the command's limit
- **THEN** the command says that the drop is taken and that the close of the agent still runs
