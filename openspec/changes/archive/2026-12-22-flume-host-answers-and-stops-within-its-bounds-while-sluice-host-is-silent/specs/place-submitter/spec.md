# Spec Delta

## ADDED Requirements

### Requirement: flume host sends its client lines while it makes a submitter's act

Where a `submitter` ask carries `"lines":true`, flume host SHALL send its client one `{"waiting":<words>}` line every ten seconds until it answers. The words SHALL name the act and its place and say how long since the ask. flume host SHALL put no bound of its client's on the act, and SHALL answer it once it is made or refused. An ask without `lines` SHALL get its one answer alone (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A submit that takes long

- **WHEN** the unit test `a_long_submit_sends_its_client_a_line_every_ten_seconds` asks flume host's socket, over a paused clock, for a submit with `"lines":true` that is held for 95 seconds and then made
- **THEN** the client reads nine `waiting` lines, ten seconds apart, each naming the submit, its place and the seconds since the ask, and then `{"taken":true}`

#### Scenario: A client that reads one line

- **WHEN** the same test asks the same submit with no `lines`
- **THEN** the client reads `{"taken":true}` alone, once the submit is made

### Requirement: A submitter's client bounds each line and never the whole answer

A command that asks flume host for a submitter's act SHALL ask it with `"lines":true`, pass over each `waiting` line, and wait at most its bound of 60 seconds for each line. It SHALL NOT bound the whole answer, and SHALL NOT refuse the act while lines come (`a-client-waits-on-a-busy-flume-host`, `sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change`).

#### Scenario: An answer past the bound for a line

- **WHEN** the unit test `a_submit_answered_past_the_bound_for_a_line_is_taken` asks a submit through the socket's submitter, its bound for a line cut to 200 milliseconds, of a flume host that sends a `waiting` line every 50 milliseconds and answers after 600
- **THEN** the act is taken, and its ask carried `"lines":true`

#### Scenario: Lines that stop

- **WHEN** the same test asks a flume host that sends one `waiting` line and nothing after it
- **THEN** the act is refused, its words naming the bound, `200ms`
