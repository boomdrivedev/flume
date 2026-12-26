# Spec Delta

## ADDED Requirements

### Requirement: The repositories given stand in the store of the host

`flume host` SHALL commit the repositories it is given as `RepositoriesChanged` of the store of the host, only where an ask changes them, and SHALL hold after a start what those events give. A store that cannot be read or written SHALL leave the ask refused, saying why (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A restart

- **WHEN** a client asks repositories giving `drv-a` `boomdrivedev/flume`, flume host stops and starts again, and the cloud of the account whose `host.toml` names `drv-a` takes its socket and sends `v2.Drives` naming `drv-a`
- **THEN** the stand-in reads `v2.Repositories` giving `drv-a` `boomdrivedev/flume`

#### Scenario: The same ask again

- **WHEN** a client asks the same repositories twice
- **THEN** the store of the host holds one `RepositoriesChanged` of them, and no socket sends a frame at the second

## MODIFIED Requirements

### Requirement: Each connection sends the repositories of each drive of its host.toml

Once a connection read a `v2.Drives` and kept its drives, `flume host` SHALL send, under a new id each, one `v2.Repositories` for each drive that the account's `host.toml` names, in the file's order: the repositories held for it, sorted, or none. Where no ask ever gave repositories, it SHALL send none.

#### Scenario: Two drives, one given

- **WHEN** repositories were given for `drv-a` alone, and a stand-in cloud whose account's `host.toml` names `drv-a` and `drv-b` takes the socket and sends `v2.Drives` naming both
- **THEN** after `v1.Capacity` the stand-in reads `v2.Repositories` giving `drv-a` its repositories, then `v2.Repositories` giving `drv-b` none, each under an id of its own

#### Scenario: A name given twice goes once

- **WHEN** an ask gives `drv-a` `boomdrivedev/flume` twice, and a stand-in cloud whose account's `host.toml` names `drv-a` takes the socket and sends `v2.Drives` naming it
- **THEN** the stand-in reads `v2.Repositories` giving `drv-a` `boomdrivedev/flume` once

#### Scenario: No repositories ever given

- **WHEN** no ask gave repositories and the store of the host holds none, and the stand-in sends `v2.Drives`
- **THEN** the stand-in reads `v1.Capacity` and no `v2.Repositories`

## REMOVED Requirements

### Requirement: The repositories given are kept across a restart

**Reason**: They are events of the store of the host.

**Migration**: The requirement "The repositories given stand in the store of the host".
