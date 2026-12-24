# Spec Delta

## MODIFIED Requirements

### Requirement: settings names the managed file's tables and keys

`services.flume.settings` SHALL be free-form TOML whose keys are the
managed file's. It SHALL declare `host`, `streams`, `pools` with their
`accounts`, `kinds`, `repositories` and `agents`, and type each key that
takes one type in flume: each `max_agents` a whole number from 1, a
label's `owed` and `reserved` from 0, a pool's `threshold` from 1 to
100. It SHALL leave an agents table free-form whole (143, C.7; record
0055; record 0063).

#### Scenario: A mistyped declared key

- **WHEN** `nix:test` evaluates the options with `settings.streams.work.max_agents = "five"`
- **THEN** evaluation fails naming `services.flume.settings.streams.work.max_agents`

#### Scenario: A bound of zero

- **WHEN** `nix:test` evaluates the options with `settings.host.max_agents = 0`, and again with `settings.streams.work.max_agents = 0`
- **THEN** each evaluation fails, since flume reads each bound from 1 (70, C.7)

#### Scenario: A time with no unit

- **WHEN** `nix:test` evaluates the options with `settings.host.ends_expire = "48"`, and then with `"2d"`
- **THEN** the first fails evaluation naming `services.flume.settings.host.ends_expire`, and the second renders as written

### Requirement: Only the keys flume reads are declared

The module SHALL declare no key flume does not read at the revision it
is built from, so a stream's `points` and `pace` pass undeclared until
flume reads them (record 0025). It SHALL declare no word written before
the current one, so `repos`, a count called `agents`, `host.terminal`,
a label's `reserve` and `keep_free`, and a `stream` or `label` in a
kind's or a repository's table pass undeclared, for flume to judge
(record 0055; record 0063).

#### Scenario: The declared keys

- **WHEN** `nix:test` reads the options `services.flume.settings` declares
- **THEN** `host` declares `multiplexer` and `ends_expire` and no `terminal`, a label declares `owed` and `reserved` and neither `reserve` nor `keep_free`, a stream declares neither `points` nor `pace`, an account declares `name`, `program`, `env`, `max_agents` and `usage`, a selector declares `match`, with `repository` and `kind`, `stream` and `label`, and a kind, a repository and a repository's kind declare no `stream` and no `label`; no count is declared as `agents`, and no `repos`
- **AND** `host.terminal`, which flume reads as `multiplexer` and refuses beside it, passes undeclared to be refused

#### Scenario: A kind's stream passes undeclared

- **WHEN** `nix:test` renders `settings` holding `kinds.fix.stream = "work"`
- **THEN** the file holds `[kinds.fix]` with `stream = "work"` as written, for flume to refuse naming its selector

### Requirement: Each table merges across modules

Each table of `settings` SHALL merge across the modules that set it, and
`selectors` SHALL hold every module's selectors, so values two modules
give are written into one file.

#### Scenario: Two modules' settings merge

- **WHEN** `nix:test` evaluates the options with one module setting `settings.selectors = [ { match.repository = "acme/acme"; stream = "work"; } ]` and `settings.streams.work.max_agents = 5`, and another setting `settings.selectors = [ { match.kind = "fix"; label = "operation"; } ]`
- **THEN** the file holds both selectors as `[[selectors]]` sections and `[streams.work]` with `max_agents = 5`

### Requirement: The file is rendered at evaluation

The module SHALL render `settings` to TOML at evaluation. Its first line
SHALL say the module wrote it from `services.flume.settings`. Top-level
keys SHALL come before tables, each sorted by name, and a key SHALL be
bare where TOML allows. A non-empty list of tables only SHALL be written
as `[[...]]` sections, any other list inline, and a float with a point
or an exponent. One `settings` SHALL give one text on both platforms.

#### Scenario: Every key renders its file

- **WHEN** `nix:test` renders `nix/tests/every-key.nix`, whose `settings` sets every declared table and key, an address and a folder under `repositories`, and an account's `env` naming `$HOME`
- **THEN** the text is `nix/tests/files/every-key.toml` byte for byte

#### Scenario: No settings

- **WHEN** `nix:test` renders the default `settings`
- **THEN** the text is `nix/tests/files/empty.toml` byte for byte: the first line alone

### Requirement: Each declared number says its unit, range and default

Each number's option the module declares, and the agents table's for
its `keep_open`, SHALL say in its description what the number counts,
its range and what holds where it is unset (record 0063; principles
13).

#### Scenario: Each number says its unit, range and default

- **WHEN** `nix:test` reads the descriptions of `host.max_agents`, `host.ends_expire`, `host.max_settles`, a stream's `max_agents`, `priority` and `threshold`, a label's `owed` and `reserved`, a pool's `threshold`, an account's `max_agents` and the agents table
- **THEN** each says what its number counts, its range, `from 1`, `from 0`, `from 1 to 100`, a whole number for `priority` with which way it orders, or a whole number and one unit, `s`, `m`, `h`, `d` or `w`, for a time, and what holds where it is unset (70, 143, 181, 185, 198, C.7)
