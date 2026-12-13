## ADDED Requirements

### Requirement: launches reads past a reader's position

`flume launches` SHALL take `--after <number>`, which it requires, and `--drive <drive>`, and answer in the JSON form `launches`: the drive it read, the number given, each launch and end read, each with its `number`, its `place` and either `launch` or `end` holding its event's facts, and `last`. Its help SHALL say that it reads each launch and end past a reader's own position in a drive's store, and records nothing (`a-reader-keeps-its-own-position`).

#### Scenario: A read of launches and ends through the binary

- **WHEN** a fix launched over a scratch repository is dropped, and `flume launches --after 0 --json` runs twice on the host, which serves `local` alone
- **THEN** each answer gives the drive `local`, the fix's launch with its kind, branch and base, then its end `dropped` with no commit, each with its number in `local`'s store, the end's number as `last`, and exits 0; and the second answer is the first's

#### Scenario: The help, and no --after

- **WHEN** `flume launches --help` runs, and `flume launches` runs with no `--after`
- **THEN** the help names `--after` and `--drive` and says that the read records nothing; the second is refused naming `--after`, exits non-zero and reads nothing
