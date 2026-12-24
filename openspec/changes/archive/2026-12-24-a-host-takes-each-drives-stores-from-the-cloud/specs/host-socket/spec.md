# Spec Delta

## ADDED Requirements

### Requirement: Each drive takes its stores from v8.Drives

At each `v8.Drives` on an account's socket, `flume host` SHALL keep in that account's `host.toml` the message's drives in its order, each with the stores that the message gives it in its order, as it keeps the drives of a `v2.Drives`. It SHALL write nothing where the file already holds them so (`flume-host-keeps-each-attachments-drives-the-same-as-its-accounts`; `a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: An empty list fills at the next connection

- **WHEN** the account's `host.toml` names `atlas` and `boreas` with no stores and holds a tool's own key, and its socket opens and reads `v2.Drives` naming both, and then `v8.Drives` naming both, each with `flume` and `timber`
- **THEN** the file gives each drive `flume` and `timber`, its host, account, origin and the tool's key are as they were, and no other file under the scratch host's folders is written

#### Scenario: A new tool's store for a drive the host has

- **WHEN** the file gives `atlas` `flume` and `timber`, and the open socket reads `v8.Drives` alone, naming `atlas` with `flume`, `boom` and `timber`
- **THEN** the file is written once and gives `atlas` `flume`, `boom` and `timber`, in that order, with no new attach

#### Scenario: Drives and stores alike

- **WHEN** the socket opens twice, and each time reads `v2.Drives` and `v8.Drives` naming the drives of the account's `host.toml`, with their names and their stores, in its order
- **THEN** the file is not written, and its modification time is unchanged

#### Scenario: A store the cloud no longer keeps

- **WHEN** the file gives `atlas` `flume` and `timber`, and the socket reads `v8.Drives` naming `atlas` with `flume` alone
- **THEN** the file gives `atlas` `flume` alone

#### Scenario: A drive left out

- **WHEN** the file names `atlas` and `boreas` and gives each registered repositories, and the socket reads `v8.Drives` naming `atlas` alone
- **THEN** the file names `atlas` alone, with its registered repositories as before and no key for `boreas`

### Requirement: A v2.Drives and the v8.Drives after it are kept as one

Where the next frame within 1 second of a `v2.Drives` is a `v8.Drives` that its schema takes, `flume host` SHALL keep the `v8.Drives` alone, so that the two make at most one write and no drive stands in the file before its stores. Else it SHALL keep the `v2.Drives`, before it reads on, closes or stops.

#### Scenario: A drive made after the host joined

- **WHEN** the file gives `atlas` stores, and the open socket reads `v2.Drives` naming `atlas` and `boreas`, and at once `v8.Drives` naming both with their stores
- **THEN** the file is written once, and names both drives with the stores of the message

#### Scenario: A drive assigned again

- **WHEN** the file gives `atlas` and `boreas` stores, and the socket reads `v2.Drives` and `v8.Drives` naming `atlas` alone, and later `v2.Drives` and `v8.Drives` naming both with their stores
- **THEN** the file names `atlas` alone after the first two, and both, `boreas` with the stores of the message, after the last two

#### Scenario: Another frame comes next

- **WHEN** the file names `atlas` alone, and the socket reads `v2.Drives` naming `atlas` and `boreas`, and then `v3.DriveRepositories` naming `boreas` with `madswan/tools`
- **THEN** the file names both drives and gives `boreas` `madswan/tools`

#### Scenario: Nothing comes next

- **WHEN** the file names `atlas` alone, and the socket reads `v2.Drives` naming `atlas` and `boreas`, and then no frame, or then the connection's end
- **THEN** in each case the file names both drives, `atlas` with its stores as before

#### Scenario: The v8.Drives after it does not read

- **WHEN** the file gives `atlas` stores, and the socket reads `v2.Drives` naming `atlas` and `boreas`, and then `v8.Drives` naming `boreas` with a store `No Store`
- **THEN** the file names both, `atlas` with its stores as before and `boreas` with none, and one line names the account and the check of the `v8.Drives`

## MODIFIED Requirements

### Requirement: The account's drives that the cloud sends are kept in its host.toml

At each `v2.Drives` on an account's socket that it keeps, `flume host` SHALL write that account's `host.toml` where its drives differ from the message's, in id, name or order, or its registered repositories name a drive the message leaves out: the message's drives, those registered repositories dropped, each other key as written. Else it SHALL write nothing, and no other file (`flume-host-keeps-each-attachments-drives-the-same-as-its-accounts`; `flume-host-attach-writes-only-host-toml`).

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

### Requirement: Each drive keeps its stores at a v2.Drives

At each `v2.Drives`, which names no drive's stores, each drive of the message that the account's `host.toml` named, by its id, SHALL keep the stores that the file gave it, in the file's order, and a drive new to the file SHALL have none. `flume host` SHALL write nothing at a `v2.Drives` for stores alone (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: A socket opened again leaves each drive's stores

- **WHEN** an attach wrote `atlas` and `boreas` with stores in the account's `host.toml`, and the account's socket opens twice, reading `v2.Drives` that names both each time
- **THEN** the file is not written, and each drive has the stores that the attach wrote

#### Scenario: Drives changed keep their stores

- **WHEN** the account's `host.toml` gives `atlas` and `boreas` stores, and the socket reads `v2.Drives` naming a third drive `corus`, then `boreas`, then `atlas` as `Atlas`
- **THEN** the file is written once and names the three in that order, `boreas` and `Atlas` each with its own stores as before and `corus` with none

#### Scenario: A drive left out leaves the others their stores

- **WHEN** the account's `host.toml` gives `atlas` and `boreas` stores, and the socket reads `v2.Drives` naming `boreas` alone
- **THEN** the file names `boreas` alone, with its stores as before

#### Scenario: A cloud that sends no v8.Drives

- **WHEN** the account's `host.toml` gives `atlas` stores and `boreas` none, and its socket opens twice on a cloud that sends `v2.Drives` naming both, `v3.DriveRepositories` naming each as the file gives it, and `v4.Spoken` naming 1 to 7
- **THEN** the file is not written, `atlas` has its stores as before, and `boreas` has none

### Requirement: A host.toml that a person wrote stays as the person wrote it

Where an account's `host.toml` does not begin with the attach's line, `flume host` SHALL leave it as it is at each `v2.Drives`, each `v8.Drives` and each `v3.DriveRepositories`, and SHALL say one line for each connection naming the file and that a person wrote it (`flume-host-attach-writes-only-host-toml`).

#### Scenario: A file a person wrote

- **WHEN** an account's `host.toml` that does not begin with the attach's line names `atlas`, and its socket reads two `v2.Drives`, each naming `atlas` and `boreas`, then `v8.Drives` naming both with stores, and then `v3.DriveRepositories` naming `atlas` with `madswan/tools`
- **THEN** the file is unchanged, and one line names the file and says that a person wrote it

### Requirement: A frame of the cloud's that flume host does not take is left unread

A frame of the cloud's that is not text holding one JSON object with exactly `id`, `name` and `args`, that names a message other than `v2.Drives`, `v3.DriveRepositories`, `v4.Spoken`, `v7.DriveFollows` or `v8.Drives`, or whose `args` its schema refuses, SHALL be left unread. `flume host` SHALL say one line for it naming the account and the check, and the socket SHALL stay open.

#### Scenario: Frames left unread, then one read

- **WHEN** an account's socket reads a binary frame, a frame naming `v3.Drives`, a `v2.Drives` whose drive has an empty id, and then a `v2.Drives` naming `atlas`
- **THEN** three lines name the account and the check of each, the socket stays open, and the account's `host.toml` names `atlas` alone

#### Scenario: A drive's repositories that do not read

- **WHEN** an account's `host.toml` names `atlas`, and its socket reads `v3.DriveRepositories` naming `atlas` with `flume`, and then `v3.DriveRepositories` naming `atlas` with `madswan/tools`
- **THEN** one line names the account and the check of the first, the socket stays open, and the file gives `atlas` `madswan/tools` alone

#### Scenario: Spoken versions that do not read

- **WHEN** an account's socket reads `v4.Spoken` naming a version of 0, and then `v4.Spoken` naming 1, 2, 3 and 4
- **THEN** one line names the account and the check of the first, the socket stays open, and after the second the connection sends `v4.Capacity`

#### Scenario: Follows that do not read, and follows of version 6

- **WHEN** the test `follows_that_do_not_read_are_left_unread` has an account's socket, on a host whose `[host] sources` names `atlas`, read `v7.DriveFollows` naming `atlas` with a follow whose id is `FOLLOW-1`, then `v6.DriveFollows` naming `atlas`, then `v7.DriveFollows` naming `atlas` with one follow that reads
- **THEN** two lines name the account and the check of the first two frames, the socket stays open, and the fake inbox logs one ask, naming the third frame's follow

#### Scenario: Drives with stores that do not read, and a drive's phases

- **WHEN** an account's `host.toml` gives `atlas` stores, and its socket reads `v8.Drives` naming `atlas` with a store `No Store`, then `v8.DrivePhases` naming `atlas`, then `v8.Drives` naming `atlas` with `flume` and `timber`
- **THEN** two lines name the account and the check of the first two frames, the socket stays open, and the file gives `atlas` `flume` and `timber`
