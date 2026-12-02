## ADDED Requirements

### Requirement: `[host] managed` says that the service manager keeps flume host

The managed layer's `[host] managed` SHALL say whether the host's service manager keeps `flume host` running: `true` where it does, and `false` or unset on a bare install. The local layer SHALL NOT set it, and flume host SHALL refuse a value that is not `true` or `false`, naming the key (`the-service-manager-starts-each-resident`).

#### Scenario: A managed that is not true or false

- **WHEN** the managed layer says `[host] managed = "yes"`
- **THEN** the configuration is refused, naming `[host] managed`

### Requirement: A command reads `[host] managed` alone

A command that finds no flume host SHALL read `[host] managed` of the managed layer alone, every other table passed over, and SHALL read it as unset where the file is not there, cannot be read or is no TOML, as a command of sluice reads `[daemon] managed` (`each-command-of-flume-asks-flume-host`).

#### Scenario: Managed beside a table flume refuses

- **WHEN** a command finds no flume host, and the managed layer says `[host] managed = true` beside a `[roles]` table, which flume refuses
- **THEN** the command reads that the service manager keeps flume host, is refused naming the service manager, and starts none
