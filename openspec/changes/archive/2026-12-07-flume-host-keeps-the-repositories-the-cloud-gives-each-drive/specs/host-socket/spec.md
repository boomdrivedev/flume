## MODIFIED Requirements

### Requirement: The account's drives that the cloud sends are kept in its host.toml

At each `v2.Drives` on an account's socket, `flume host` SHALL write that account's `host.toml` where its drives differ from the message's, in id, name or order, or its registered repositories name a drive the message leaves out: the message's drives, those registered repositories dropped, each other key as written. Else it SHALL write nothing, and no other file (`flume-host-keeps-each-attachments-drives-the-same-as-its-accounts`; `flume-host-attach-writes-only-host-toml`).

#### Scenario: A drive made on the page

- **WHEN** an account's `host.toml`, written by an attach, names `atlas` and holds a tool's own key, a second account's `host.toml` is beside it, and the account's socket reads one `v2.Drives` that names `atlas` and `boreas`, in that order
- **THEN** the account's `host.toml` names `atlas` and `boreas` in that order, its host, account, origin and tool's key are as they were, the second account's file is unchanged, and no other file under the scratch host's folders is written

#### Scenario: A drive renamed, and a drive removed

- **WHEN** the socket of an account whose `host.toml` names `atlas` and `boreas` reads `v2.Drives` naming `atlas` as `Atlas`, and then `v2.Drives` naming `Atlas` alone
- **THEN** the file names `Atlas` and `boreas` after the first, and `Atlas` alone after the second

#### Scenario: Drives alike

- **WHEN** the socket reads `v2.Drives` naming the drives that the account's `host.toml` names, in its order, and the file's registered repositories name no other drive
- **THEN** the file is not written, and its modification time is unchanged

#### Scenario: A drive removed takes its registered repositories

- **WHEN** the account's `host.toml` names `atlas` and `boreas` and gives each registered repositories, and the socket reads `v2.Drives` naming `atlas` alone
- **THEN** the file names `atlas` alone, gives `atlas` its registered repositories as before, and gives `boreas` none and no key

#### Scenario: Registered repositories of a drive the file no longer names

- **WHEN** the account's `host.toml` names `atlas` alone and its registered repositories give `atlas` and `boreas`, as an attach again leaves them, and the socket reads `v2.Drives` naming `atlas`
- **THEN** the file is written once, names `atlas` alone, and its registered repositories give `atlas` as before and no key for `boreas`

### Requirement: A host.toml that a person wrote stays as the person wrote it

Where an account's `host.toml` does not begin with the attach's line, `flume host` SHALL leave it as it is at each `v2.Drives` and each `v3.DriveRepositories`, and SHALL say one line for each connection naming the file and that a person wrote it (`flume-host-attach-writes-only-host-toml`).

#### Scenario: A file a person wrote

- **WHEN** an account's `host.toml` that does not begin with the attach's line names `atlas`, and its socket reads two `v2.Drives`, each naming `atlas` and `boreas`, and then `v3.DriveRepositories` naming `atlas` with `madswan/tools`
- **THEN** the file is unchanged, and one line names the file and says that a person wrote it

### Requirement: A frame of the cloud's that flume host does not take is left unread

A frame of the cloud's that is not text holding one JSON object with exactly `id`, `name` and `args`, that names a message other than `v2.Drives` or `v3.DriveRepositories`, or whose `args` its schema refuses, SHALL be left unread. `flume host` SHALL say one line for it naming the account and the check, and the socket SHALL stay open.

#### Scenario: Frames left unread, then one read

- **WHEN** an account's socket reads a binary frame, a frame naming `v3.Drives`, a `v2.Drives` whose drive has an empty id, and then a `v2.Drives` naming `atlas`
- **THEN** three lines name the account and the check of each, the socket stays open, and the account's `host.toml` names `atlas` alone

#### Scenario: A drive's repositories that do not read

- **WHEN** an account's `host.toml` names `atlas`, and its socket reads `v3.DriveRepositories` naming `atlas` with `flume`, and then `v3.DriveRepositories` naming `atlas` with `madswan/tools`
- **THEN** one line names the account and the check of the first, the socket stays open, and the file gives `atlas` `madswan/tools` alone
