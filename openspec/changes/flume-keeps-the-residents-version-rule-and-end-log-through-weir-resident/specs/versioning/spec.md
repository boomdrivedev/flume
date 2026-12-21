## MODIFIED Requirements

### Requirement: A running flume reads its version from its package

A running flume SHALL take its version from `flume.version` in the
folder of its executable, the path resolved through every link: one line
of a SemVer version with no build metadata, a prerelease among them, as
weir-resident reads a version. Where no such file is there, or it holds
anything else, flume SHALL have no version. flume SHALL take no version
from its environment, its arguments or the tree it was built from
(`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: A package that names a version

- **WHEN** a copy of flume in a folder whose `flume.version` holds `9.8.7` runs `flume mcp` and is sent `initialize`
- **THEN** the answer's `serverInfo.version` is `9.8.7` (`a_flume_reads_its_version_beside_its_executable` in `crates/flume/tests/commands.rs`)

#### Scenario: A package that names a prerelease

- **WHEN** a copy of flume in a folder whose `flume.version` holds `0.45.3-pre.2` runs `flume mcp` and is sent `initialize`
- **THEN** the answer's `serverInfo.version` is `0.45.3-pre.2` (`a_flume_reads_its_version_beside_its_executable` in `crates/flume/tests/commands.rs`)

#### Scenario: Run through a link

- **WHEN** a link in another folder points at that copy, and `flume mcp` runs through the link and is sent `initialize`
- **THEN** the answer's `serverInfo.version` is `9.8.7`

#### Scenario: No version beside it

- **WHEN** a copy of flume runs `flume mcp` from a folder that holds no `flume.version`, and then from one whose `flume.version` holds `9.8`, and is sent `initialize`
- **THEN** each answer's `serverInfo.version` is empty

#### Scenario: The line of the file

- **WHEN** the unit test `a_version_is_read_beside_an_executable` reads `flume.version` beside an executable holding, in turn, `9.8.7`, `9.8.7-pre.1`, `0.45.3-pre.2`, `9.8`, `9.8.7.6`, `v9.8.7`, ` 9.8.7`, `01.2.3`, `9.8.7+build.1` and nothing
- **THEN** the first three are versions as written, and each of the others is no version (`crates/flume/src/version.rs`)

## ADDED Requirements

### Requirement: An older flume starts no flume host

Once it holds its lock, `flume host` SHALL start no resident where the
record of the newest version that has run as flume host, `resident/newest`
in flume's state folder, names a newer version than its own by SemVer
precedence, where it has no version and the record is there, or where
the record does not read. It SHALL write why in one line of its log,
naming the record's version and file, bind no socket, and exit non-zero
(`an-older-client-never-ends-a-newer-resident`).

#### Scenario: An older version, a prerelease and no version

- **WHEN** the end-to-end test `an_older_flume_starts_no_flume_host` has served flume host from a copy of flume beside a `flume.version` of `2.0.0` and ended it, then runs `flume host` from copies beside a `flume.version` of `1.0.0` and of `2.0.0-pre.1`, and from one beside none
- **THEN** each exits non-zero, its log line names `starts no resident`, `2.0.0` and `resident/newest` in flume's state folder, and nothing answers on flume host's socket (`crates/flume/tests/commands.rs`)

#### Scenario: A record that does not read

- **WHEN** the same test writes `resident/newest` holding no format line, and runs `flume host` from the copy beside `2.0.0`
- **THEN** it exits non-zero, its log line names the record's file and says it does not read, and nothing answers on flume host's socket

### Requirement: flume host raises the record of the newest version

A `flume host` that starts SHALL raise the record of the newest version
that has run as flume host to its own version where the record names an
older one or none is there, writing the record whole, and SHALL never
lower it. A flume host of no version SHALL write no record
(`an-older-client-never-ends-a-newer-resident`,
`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: A newer version, then a prerelease of it

- **WHEN** the end-to-end test `an_older_flume_starts_no_flume_host` serves flume host in a state folder with no record from a copy of flume of no version, then from copies beside a `flume.version` of `2.0.0-pre.1` and then of `2.0.0`, each ended before the next
- **THEN** no record is there after the first, the record names `2.0.0-pre.1` after the second and `2.0.0` after the third (`crates/flume/tests/commands.rs`)
