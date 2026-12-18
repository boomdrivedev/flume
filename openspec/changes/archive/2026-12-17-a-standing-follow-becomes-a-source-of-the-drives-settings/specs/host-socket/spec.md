## MODIFIED Requirements

### Requirement: A frame of the cloud's that flume host does not take is left unread

A frame of the cloud's that is not text holding one JSON object with exactly `id`, `name` and `args`, that names a message other than `v2.Drives`, `v3.DriveRepositories`, `v4.Spoken` or `v7.DriveFollows`, or whose `args` its schema refuses, SHALL be left unread. `flume host` SHALL say one line for it naming the account and the check, and the socket SHALL stay open.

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
