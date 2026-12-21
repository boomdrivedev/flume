## ADDED Requirements

### Requirement: The host's versions are the set's and each tool's, flume's its own

`v5.Versions` SHALL give `set`, the managed layer's `[set] version`, or null where the configuration gives no `[set]`, and `tools`: each tool that `[set.tools]` names with its version, but `flume`, and `flume` at the version that the running flume reads beside its executable, where it reads one; each tool once, sorted by name. Each account's socket SHALL carry the same `v5.Versions` under the same id (`flume-reads-the-sets-versions-from-its-managed-layers-set-table`).

#### Scenario: A host of a set

- **WHEN** the managed layer gives `[set] version = "0.55.4"` and `[set.tools]` naming `sluice` at `0.125.0` and `boom` at `0.38.0`, flume's own version is `0.51.4`, and the host's versions are read
- **THEN** `v5.Versions` gives `set` `0.55.4` and the tools `boom` at `0.38.0`, `flume` at `0.51.4` and `sluice` at `0.125.0`, in that order, and passes version 5's schema

#### Scenario: A flume installed alone

- **WHEN** the host's configuration gives no `[set]`, flume's own version is `0.51.4`, and the host's versions are read
- **THEN** `v5.Versions` gives `set` null and the one tool `flume` at `0.51.4`

#### Scenario: A set that names flume

- **WHEN** the managed layer gives `[set] version = "0.55.4"` and `[set.tools]` naming `flume` at `0.1.0`, and flume's own version is `0.51.4`
- **THEN** `v5.Versions` names `flume` once, at `0.51.4`

#### Scenario: A flume with no version of its own

- **WHEN** flume reads no version beside its executable, and the managed layer gives `[set] version = "0.55.4"` and `[set.tools]` naming `flume` at `0.51.4` and `sluice` at `0.125.0`
- **THEN** `v5.Versions` gives `set` `0.55.4` and the one tool `sluice` at `0.125.0`

#### Scenario: Two accounts

- **WHEN** `flume host` holds the sockets of two accounts, each at a stand-in cloud that names 5 in a `v4.Spoken`
- **THEN** each stand-in reads one `v5.Versions`, each with the same `args` under the same id

### Requirement: No versions go where flume host has no tool to name

Where flume reads no version beside its executable and `[set.tools]` names no tool but `flume`, `flume host` SHALL send no `v5.Versions`, since version 5 requires at least one tool, and SHALL send the host's versions at the first reading that gives a tool to name.

#### Scenario: No version and no set

- **WHEN** flume reads no version beside its executable, the configuration gives no `[set]`, and a stand-in cloud sends `v4.Spoken` naming 1, 2, 3, 4 and 5
- **THEN** it reads `v1.Capacity`, then one `v4.Capacity`, and no frame of version 5

### Requirement: The host's versions go only where the cloud spoke version 5

`flume host` SHALL send no `v5.Versions` on a connection until it has read there a `v4.Spoken` that names 5. At the first such `v4.Spoken` it SHALL send the host's versions, after the account's `v4.Capacity` where that `v4.Spoken` also names 4 (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A cloud that speaks version 5

- **WHEN** a stand-in cloud takes a socket, then sends `v2.Drives` and `v4.Spoken` naming 1, 2, 3, 4 and 5
- **THEN** it reads `v1.Capacity` first, then one `v4.Capacity`, then one `v5.Versions`, and no other frame

#### Scenario: A cloud that does not name version 5

- **WHEN** a stand-in cloud sends `v4.Spoken` naming 1, 2, 3 and 4, and the host's versions then change
- **THEN** it reads no frame of version 5

#### Scenario: Version 5 named later on the connection

- **WHEN** a stand-in cloud sends `v4.Spoken` naming 1, 2, 3 and 4, and later on the same connection `v4.Spoken` naming 1, 2, 3, 4 and 5
- **THEN** it reads its first `v5.Versions` after the second `v4.Spoken`, and one alone

### Requirement: The host's versions go again once on each change of them

`flume host` SHALL read the host's versions at each reading of the host's capacity. Where they differ from those it last read, it SHALL send `v5.Versions` once, under a new id, on each connection where the cloud spoke version 5. Where they are the same, it SHALL send none.

#### Scenario: The set moves

- **WHEN** the socket of a stand-in that spoke version 5 is open, and the managed layer's `[set] version` changes from `0.55.4` to `0.56.0` before a settle
- **THEN** the stand-in reads one more `v5.Versions`, under an id it has not read before, whose `set` is `0.56.0`

#### Scenario: A settle that changes no version

- **WHEN** the socket of a stand-in that spoke version 5 is open, and an agent starts on the host
- **THEN** the stand-in reads a `v4.Capacity` for the start and no `v5.Versions`

### Requirement: After a reconnect the host's versions go again whole

On a connection opened again, the `v5.Versions` that `flume host` sends at the `v4.Spoken` naming 5 SHALL be the host's versions whole: under the id they were last sent with where they did not change while the socket was closed, and under a new id where they did.

#### Scenario: A reconnect with no change

- **WHEN** the stand-in that spoke version 5 closes the socket abnormally and takes the next one, and sends `v4.Spoken` naming 5 on it, and the host's versions did not change
- **THEN** the new socket's `v5.Versions` is the one last sent, under the same id

#### Scenario: A reconnect after a change

- **WHEN** the managed layer's `[set] version` changes while the socket is closed, and the stand-in then takes the next socket and sends `v4.Spoken` naming 5 on it
- **THEN** the new socket's `v5.Versions` gives the new version, under a new id

## MODIFIED Requirements

### Requirement: Each frame is one message of a version flume host speaks

Each frame that `flume host` sends on the socket SHALL be text holding one JSON object with exactly `id`, a string of 1 to 128 characters, `name`, the message's full name, `v1.Capacity`, `v2.Repositories`, `v4.Capacity` or `v5.Versions`, and `args`, which that message's JSON Schema takes. `flume host` SHALL send no other frame but pings, pongs and a close.

#### Scenario: A frame read by its schema

- **WHEN** a stand-in cloud reads the first frame of a socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, `name` is `v1.Capacity`, and `args` passes version 1's `Capacity.schema.json`

#### Scenario: A frame of version 2 read by its schema

- **WHEN** a stand-in cloud that sent `v2.Drives` reads a `v2.Repositories` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 2's `Repositories.schema.json`

#### Scenario: A frame of version 4 read by its schema

- **WHEN** a stand-in cloud that sent `v4.Spoken` naming 4 reads a `v4.Capacity` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 4's `Capacity.schema.json`

#### Scenario: A frame of version 5 read by its schema

- **WHEN** a stand-in cloud that sent `v4.Spoken` naming 5 reads a `v5.Versions` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 5's `Versions.schema.json`
