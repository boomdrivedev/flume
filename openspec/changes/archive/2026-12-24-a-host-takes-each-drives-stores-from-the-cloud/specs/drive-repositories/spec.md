# Spec Delta

## MODIFIED Requirements

### Requirement: The repositories go again at each change

While a connection is open, when an ask changes the repositories held or a `v2.Drives` or a `v8.Drives` makes the account's `host.toml` name another drive, `flume host` SHALL send, under a new id each, one `v2.Repositories` for each drive of the file whose repositories differ from those last sent for it on that connection, and none for a drive whose repositories are alike.

#### Scenario: A repository added

- **WHEN** the socket sent `drv-a`'s repositories, and an ask gives `drv-a` one more
- **THEN** the stand-in reads one more `v2.Repositories`, giving `drv-a` all its repositories, and none for another drive

#### Scenario: A drive made on the page

- **WHEN** repositories were given for `drv-b`, which the account's `host.toml` does not name, and the stand-in then sends `v2.Drives` naming `drv-a` and `drv-b`
- **THEN** the stand-in reads one `v2.Repositories` giving `drv-b` its repositories, and none for `drv-a`, whose were sent before

#### Scenario: A drive made on the page, with its stores

- **WHEN** repositories were given for `drv-b`, which the account's `host.toml` does not name, and the stand-in then sends `v2.Drives` and `v8.Drives`, each naming `drv-a` and `drv-b`
- **THEN** the stand-in reads one `v2.Repositories` giving `drv-b` its repositories, and none for `drv-a`, whose were sent before

#### Scenario: A drive the client no longer gives

- **WHEN** the socket sent `drv-a`'s repositories, and an ask gives other drives and not `drv-a`
- **THEN** the stand-in reads one `v2.Repositories` giving `drv-a` none
