## ADDED Requirements

### Requirement: settings types a stream's threshold

`services.flume.settings` SHALL declare a stream's `threshold`, typed as
a whole number from 1 to 100 as a pool's is, null unless set, since
flume reads a stream's threshold from 1 to 100
(`a-stream-may-hold-its-own-threshold-below-its-pools`).

#### Scenario: A stream's threshold out of range

- **WHEN** `nix:test` evaluates the options with `settings.streams.vpp.threshold = 101`, and again with `settings.streams.vpp.threshold = 0`
- **THEN** each evaluation fails, and `settings.streams.vpp.threshold = 60` renders `threshold = 60` under `[streams.vpp]`

## MODIFIED Requirements

### Requirement: Each declared number says its unit, range and default

Each number's option the module declares, and the agents table's for
its `keep_open`, SHALL say in its description what the number counts,
its range and what holds where it is unset (record 0063; principles
13).

#### Scenario: Each number says its unit, range and default

- **WHEN** `nix:test` reads the descriptions of `host.agents`, `host.ends_expire`, a stream's `agents`, `priority` and `threshold`, a label's `owed` and `reserved`, a pool's `threshold`, an account's `agents` and the agents table
- **THEN** each says what its number counts, its range, `from 1`, `from 0`, `from 1 to 100`, a whole number for `priority` with which way it orders, or seconds, minutes and hours for a time, and what holds where it is unset (70, 143, 181, 185, 198, C.7)
