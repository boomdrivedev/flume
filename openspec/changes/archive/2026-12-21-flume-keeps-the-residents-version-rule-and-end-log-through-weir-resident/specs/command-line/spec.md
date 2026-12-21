## ADDED Requirements

### Requirement: flume host writes why it ends

A `flume host` that started SHALL write one line to its log before it
ends: its time in UTC, `flume host: ends: ` and why, the signal on a
SIGTERM or a SIGINT, or `error: ` and the words of what ended it, such
as a store of the host that did not open. It SHALL then remove the mark
of its run, `resident/run` in flume's state folder, and write no
`stopped` line (`a-resident-writes-why-it-ends`).

#### Scenario: Ended by its service manager

- **WHEN** the end-to-end test `flume_host_writes_why_it_ends` serves flume host through the kit and the kit ends it with a SIGTERM to its group
- **THEN** its log's last line is its time in UTC, then `flume host: ends: signal SIGTERM`, no line says `stopped`, and flume's state folder holds no `resident/run` (`crates/flume/tests/commands.rs`)

#### Scenario: Ended by an error

- **WHEN** the same test runs `flume host` where flume's data folder is a file, so flume's store of the host does not open
- **THEN** it exits non-zero, its log's last line names `flume host: ends: error: ` and the store `flume_host`, and flume's state folder holds no `resident/run`

### Requirement: flume host says how the last run ended where it wrote no line

Where the mark of the last run, `resident/run` in flume's state folder,
is still there when `flume host` starts, as a run killed by SIGKILL
leaves it, the start SHALL write one line to its log first: that the
last run ended with no line, naming its version or no version, its
process id and its start time (`a-resident-writes-why-it-ends`).

#### Scenario: A run killed with no line

- **WHEN** the end-to-end test `flume_host_writes_why_it_ends` serves flume host, kills its group with SIGKILL, and serves flume host again
- **THEN** the second run's log names `the last run, of no version, pid <pid>`, the first run's process id, and `ended with no line`, before the line that says it serves status (`crates/flume/tests/commands.rs`)
