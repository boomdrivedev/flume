## ADDED Requirements

### Requirement: The fake terminal logs each read of a watch

The fake terminal SHALL log each read of a watch it armed as `heard <identity>`, beside the log line of each arm, so a test counts how many times one act read a start's watch (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: Reads counted

- **WHEN** the test `the_fake_terminal_sends_each_watched_exit` arms a watch on an agent and reads it three times
- **THEN** the fake terminal's log holds one `watch <identity>` line and three `heard <identity>` lines for that agent

#### Scenario: The seam's scenarios

- **WHEN** the terminal seam's scenarios run against the fake terminal in `the_fake_terminal_passes_the_terminal_scenarios`
- **THEN** the watch's scenarios pass with the others
