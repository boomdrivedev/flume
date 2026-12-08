## ADDED Requirements

### Requirement: A start holds since when its agent was read unread

A start's held record SHALL carry since when the settles have read its agent neither quiet nor working, asking or waiting on its own work, a part of it unread; none while they read it otherwise. It SHALL be left out of the JSON while none, and be none in a start written before (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start whose agent was read unread

- **WHEN** the unit test `a_start_read_unread_reads_back` writes and reads a start whose agent a settle first read unread at 100
- **THEN** it reads back unchanged with that time

#### Scenario: A start written before any unread reading

- **WHEN** the same test reads a start written before, with no field for its agent's unread reading
- **THEN** it reads with none, and writes back with no such field
