## ADDED Requirements

### Requirement: A client waits on a busy flume host

Each command that asks the host's `flume host` on its socket SHALL wait while the socket would block, `EAGAIN` or `EWOULDBLOCK`, as for any read that is not ready yet, and SHALL NOT refuse on it. It SHALL refuse only where flume host does not take or give a line within the client's bound of 60 seconds, naming that bound, or where the socket fails (`each-command-of-flume-asks-flume-host`).

#### Scenario: A busy flume host

- **WHEN** the unit test `a_busy_flume_host_gives_its_whole_answer` asks a status of flume host's socket, served in the test, whose read holds its answer for a moment after the ask came
- **THEN** the client gives the whole document, with no refusal

#### Scenario: An answer in parts

- **WHEN** the unit test `an_answer_in_parts_is_read_whole` reads an answer that flume host writes in two parts, a moment apart
- **THEN** the client reads the one whole line

#### Scenario: No answer within the bound

- **WHEN** the unit test `no_answer_within_the_bound_is_refused_naming_it` reads from a flume host that writes part of a line and nothing more, with the client's bound cut to 50 milliseconds
- **THEN** the client refuses, its words naming the bound, `50ms`

#### Scenario: An ask that flume host does not take

- **WHEN** the unit test `a_host_that_takes_no_ask_within_the_bound_is_refused_naming_it` sends an ask larger than the socket's buffers to a flume host that reads none of it, with the client's bound cut to 50 milliseconds
- **THEN** the client refuses, its words naming the bound, `50ms`

#### Scenario: A socket that fails

- **WHEN** the unit test `a_socket_that_fails_is_refused_with_its_error` sends its hello after flume host's end of the socket has closed
- **THEN** the client refuses with the socket's error, and names no bound
