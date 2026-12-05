## RENAMED Requirements

- FROM: `### Requirement: Each frame is one message of version 1`
- TO: `### Requirement: Each frame is one message of a version flume host speaks`

## MODIFIED Requirements

### Requirement: Each frame is one message of a version flume host speaks

Each frame that `flume host` sends on the socket SHALL be text holding one JSON object with exactly `id`, a string of 1 to 128 characters, `name`, the message's full name, `v1.Capacity` or `v2.Repositories`, and `args`, which that message's JSON Schema takes. `flume host` SHALL send no other frame but pings, pongs and a close.

#### Scenario: A frame read by its schema

- **WHEN** a stand-in cloud reads the first frame of a socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, `name` is `v1.Capacity`, and `args` passes version 1's `Capacity.schema.json`

#### Scenario: A frame of version 2 read by its schema

- **WHEN** a stand-in cloud that sent `v2.Drives` reads a `v2.Repositories` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 2's `Repositories.schema.json`

## ADDED Requirements

### Requirement: The account's drives that the cloud sends are kept in its host.toml

At each `v2.Drives` that the cloud sends on an account's socket, `flume host` SHALL write that account's `host.toml` where its drives differ from the message's, in id, name or order: the drives as the message gives them, each other key as written. Where they are alike it SHALL write nothing. It SHALL write no other file (`flume-host-keeps-each-attachments-drives-the-same-as-its-accounts`; `flume-host-attach-writes-only-host-toml`).

#### Scenario: A drive made on the page

- **WHEN** an account's `host.toml`, written by an attach, names `atlas` and holds a tool's own key, a second account's `host.toml` is beside it, and the account's socket reads one `v2.Drives` that names `atlas` and `boreas`, in that order
- **THEN** the account's `host.toml` names `atlas` and `boreas` in that order, its host, account, origin and tool's key are as they were, the second account's file is unchanged, and no other file under the scratch host's folders is written

#### Scenario: A drive renamed, and a drive removed

- **WHEN** the socket of an account whose `host.toml` names `atlas` and `boreas` reads `v2.Drives` naming `atlas` as `Atlas`, and then `v2.Drives` naming `Atlas` alone
- **THEN** the file names `Atlas` and `boreas` after the first, and `Atlas` alone after the second

#### Scenario: Drives alike

- **WHEN** the socket reads `v2.Drives` naming the drives that the account's `host.toml` names, in its order
- **THEN** the file is not written, and its modification time is unchanged

### Requirement: A host.toml that a person wrote stays as the person wrote it

Where an account's `host.toml` does not begin with the attach's line, `flume host` SHALL leave it as it is at each `v2.Drives`, and SHALL say one line for each connection naming the file and that a person wrote it (`flume-host-attach-writes-only-host-toml`).

#### Scenario: A file a person wrote

- **WHEN** an account's `host.toml` that does not begin with the attach's line names `atlas`, and its socket reads two `v2.Drives`, each naming `atlas` and `boreas`
- **THEN** the file is unchanged, and one line names the file and says that a person wrote it

### Requirement: A message of version 2 goes only where the cloud spoke version 2

`flume host` SHALL send no frame of version 2 on a connection until it has read, on that connection, a `v2.Drives` that version 2's schema takes, so a cloud that speaks version 1 alone reads `v1.Capacity` alone (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A cloud of version 1

- **WHEN** repositories were given for a drive that the account's `host.toml` names, and a stand-in cloud that sends no frame takes the socket while the host's capacity changes once
- **THEN** the stand-in reads two `v1.Capacity` and no frame of version 2

### Requirement: A frame of the cloud's that flume host does not take is left unread

A frame of the cloud's that is not text holding one JSON object with exactly `id`, `name` and `args`, that names a message other than `v2.Drives`, or whose `args` its schema refuses, SHALL be left unread. `flume host` SHALL say one line for it naming the account and the check, and the socket SHALL stay open.

#### Scenario: Frames left unread, then one read

- **WHEN** an account's socket reads a binary frame, a frame naming `v3.Drives`, a `v2.Drives` whose drive has an empty id, and then a `v2.Drives` naming `atlas`
- **THEN** three lines name the account and the check of each, the socket stays open, and the account's `host.toml` names `atlas` alone
