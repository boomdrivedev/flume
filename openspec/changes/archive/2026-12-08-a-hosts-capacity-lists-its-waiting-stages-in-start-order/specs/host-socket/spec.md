# Spec Delta

## ADDED Requirements

### Requirement: flume host takes the versions the cloud names in v4.Spoken as those it speaks

At each `v4.Spoken` on a connection, `flume host` SHALL take each version it names as one that the cloud speaks on that connection, for the rest of the connection, since the cloud drops no spoken version. It SHALL write no file for it. A connection that has read no `v4.Spoken` naming 4 SHALL take version 4 as not spoken (`flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions`).

#### Scenario: Versions spoken over a connection

- **WHEN** a stand-in cloud sends `v4.Spoken` naming 1, 2 and 3, then `v4.Spoken` naming 1, 2, 3 and 4, then `v4.Spoken` naming 1, 2 and 3, and an agent then starts on the host
- **THEN** no line names a frame left unread, no file under the scratch host's folders is written, the stand-in reads its first `v4.Capacity` after the second `v4.Spoken`, and reads a `v4.Capacity` for the start

### Requirement: A capacity of version 4 goes only where the cloud spoke version 4

`flume host` SHALL send no `v4.Capacity` on a connection until it has read there a `v4.Spoken` that names 4. At the first such `v4.Spoken` it SHALL send the account's `v4.Capacity`, and from then on it SHALL send `v4.Capacity` and no `v1.Capacity` on that connection (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A cloud that speaks version 4

- **WHEN** a stand-in cloud takes a socket, then sends `v2.Drives` and `v4.Spoken` naming 1, 2, 3 and 4, and an agent then starts on the host
- **THEN** it reads `v1.Capacity` first, then one `v4.Capacity` after its `v4.Spoken`, then one more `v4.Capacity` for the start, and no other `v1.Capacity`

#### Scenario: A cloud that sends no v4.Spoken

- **WHEN** a stand-in cloud that sends `v2.Drives` and `v3.DriveRepositories` and no `v4.Spoken` takes the socket while stages wait for room and the host's room changes once
- **THEN** it reads two `v1.Capacity` and no frame of version 4

#### Scenario: A v4.Spoken that does not name version 4

- **WHEN** a stand-in cloud sends `v4.Spoken` naming 1, 2 and 3
- **THEN** it reads no frame of version 4, and the connection goes on sending `v1.Capacity`

### Requirement: Version 4's capacity lists the account's waiting stages in flume's start order

`v4.Capacity` SHALL hold the host and the streams that `v1.Capacity` carries at the same reading. Each stream's `waiting` SHALL list the account's stages that wait for room in it, in the order of the stream's queue in status, each with its place's id in flume's store, its stage, its place in line and the room status names it short of: `host`, `stream`, `label` for the room its stream's other labels hold reserved, or `pool` (`the-cloud-shows-flumes-own-start-order-of-the-waiting-stages`).

#### Scenario: Three stages wait in one stream

- **WHEN** the host is bounded at 2 and runs 2, the account's `host.toml` names `atlas`, and three places of `atlas` come to wait in `work` in turn, launched at priorities 0, 10 and 0
- **THEN** the account's `v4.Capacity` gives `work` the place of priority 10 at line 1, then the first at line 2, then the third at line 3, each with its place's id in flume's store and its stage, each lacking `host`, in the order that status gives `work`'s queue

#### Scenario: Each room a stage lacks

- **WHEN** the account's `v4.Capacity` is formed from a reading in which four stages of the account wait in `work`, whose wants status names `host`, `stream`, `kept-free` and `pool`
- **THEN** the four stages lack `host`, `stream`, `label` and `pool`, in that order

### Requirement: A waiting stage of another drive counts in line and is never named

A waiting stage SHALL be the account's where its place's drive is one that the account's `host.toml` names. A stage's place in line SHALL be one more than the stages that wait before it in its stream's queue in status, of any drive or of none. `v4.Capacity` SHALL name no stage of a drive that the account's `host.toml` does not name, nor a stage of `local`.

#### Scenario: Two accounts and a place of local

- **WHEN** in `work` there wait, in this order, a stage of `atlas`, one of `local`, one of `boreas` and one of `atlas`, and `v4.Capacity` is formed from that reading for an account whose `host.toml` names `atlas` and for one whose `host.toml` names `boreas`
- **THEN** the first lists the two stages of `atlas` at lines 1 and 4, the second lists the stage of `boreas` at line 3, neither names the stage of `local`, and both give the same host and streams

### Requirement: A capacity of version 4 lists at most 64 waiting stages in each stream

Where the account has more than 64 stages waiting in a stream, `v4.Capacity` SHALL list the first 64 of them in start order. `flume host` SHALL say, in one line for each such capacity, the account, each stream that leaves stages out, and how many it leaves out.

#### Scenario: Sixty-six stages wait

- **WHEN** 66 stages of the account wait in `work`
- **THEN** the account's `v4.Capacity` lists `work`'s first 64 at lines 1 to 64, one line names the account, `work` and 2 stages left out, and the frame passes version 4's schema

### Requirement: The account's capacity of version 4 goes again once on each change of it

Where the cloud spoke version 4 on a connection, `flume host` SHALL send the account's `v4.Capacity` there, under a new id, at each reading of the host's capacity that gives the account a `v4.Capacity` other than the one it last sent the account. Where the reading gives the same one, it SHALL send nothing.

#### Scenario: A stage of the account starts

- **WHEN** two stages of the account wait in `work` and room frees for the first
- **THEN** the stand-in reads one more `v4.Capacity`, under an id it has not read before, whose `work` lists the second stage alone, at line 1

#### Scenario: A stage of another drive comes to wait behind

- **WHEN** a stage of the account waits in `work`, and a stage of a drive the account's `host.toml` does not name comes to wait behind it
- **THEN** the stand-in reads no frame

### Requirement: After a reconnect the account's capacity of version 4 goes again whole

On a connection opened again where the cloud spoke version 4, the `v4.Capacity` that `flume host` sends at the `v4.Spoken` SHALL be the account's whole capacity: under the id it was last sent with where it did not change while the socket was closed, and under a new id where it did.

#### Scenario: A reconnect with no change

- **WHEN** the stand-in that spoke version 4 closes the socket abnormally and takes the next one, sends `v4.Spoken` naming 4 on it, and the account's waiting stages did not change
- **THEN** the new socket's `v4.Capacity` is the one last sent, under the same id

#### Scenario: A reconnect after a change

- **WHEN** a stage of the account comes to wait while the socket is closed, and the stand-in then takes the next socket and sends `v4.Spoken` naming 4 on it
- **THEN** the new socket's `v4.Capacity` lists the stage, under a new id

## MODIFIED Requirements

### Requirement: Each frame is one message of a version flume host speaks

Each frame that `flume host` sends on the socket SHALL be text holding one JSON object with exactly `id`, a string of 1 to 128 characters, `name`, the message's full name, `v1.Capacity`, `v2.Repositories` or `v4.Capacity`, and `args`, which that message's JSON Schema takes. `flume host` SHALL send no other frame but pings, pongs and a close.

#### Scenario: A frame read by its schema

- **WHEN** a stand-in cloud reads the first frame of a socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, `name` is `v1.Capacity`, and `args` passes version 1's `Capacity.schema.json`

#### Scenario: A frame of version 2 read by its schema

- **WHEN** a stand-in cloud that sent `v2.Drives` reads a `v2.Repositories` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 2's `Repositories.schema.json`

#### Scenario: A frame of version 4 read by its schema

- **WHEN** a stand-in cloud that sent `v4.Spoken` naming 4 reads a `v4.Capacity` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 4's `Capacity.schema.json`

### Requirement: The capacity is the host's as status gives it

The capacity SHALL hold the host's agents running, its bound and its room, and each stream of the host with its name, priority, agents running, bound and room, the numbers and the order of streams that status gives at the same reading (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it). Each account's socket SHALL carry the same `v1.Capacity`, and the same host and streams in `v4.Capacity`, whose waiting stages alone are each account's own.

#### Scenario: A host and its streams

- **WHEN** the host is bounded at 4 with 3 agents running, `work` at priority 10 runs 2 of its bound of 2, and `default` runs 1 with no bound of its own
- **THEN** the capacity holds a bound of 4, 3 running and a room of 1, `work` with priority 10, 2 running, a bound of 2 and a room of 0, then `default` with priority 0, 1 running, and a null bound and room

### Requirement: The capacity goes again once on each change of the host's room

`flume host` SHALL read the host's capacity after each settle and at each event in flume's state folder. Where it reads a capacity that differs from the one it last read in what `v1.Capacity` carries, it SHALL send `v1.Capacity` once on each open socket that sends it, under a new id. Where it reads the same, or one that differs only in its waiting stages, it SHALL send no `v1.Capacity` (flume-host-keeps-its-socket-alive-with-websocket-pings).

#### Scenario: An agent starts

- **WHEN** the socket is open and an agent starts on the host
- **THEN** the stand-in reads one more `v1.Capacity`, under an id it has not read before, whose `running` is one more and whose `room` is one less

#### Scenario: A settle that changes nothing

- **WHEN** the socket is open and `flume host` settles with no change of any agent, bound or stream
- **THEN** the stand-in reads no frame

#### Scenario: A capacity that returns to an earlier one

- **WHEN** an agent starts and then ends, so the capacity is again the one first sent
- **THEN** the stand-in reads three frames, each under an id of its own

#### Scenario: A stage comes to wait on a cloud of version 1

- **WHEN** the socket of a stand-in that sends no `v4.Spoken` is open, the host is full, and a stage of the account comes to wait for room
- **THEN** the stand-in reads no frame

### Requirement: A frame of the cloud's that flume host does not take is left unread

A frame of the cloud's that is not text holding one JSON object with exactly `id`, `name` and `args`, that names a message other than `v2.Drives`, `v3.DriveRepositories` or `v4.Spoken`, or whose `args` its schema refuses, SHALL be left unread. `flume host` SHALL say one line for it naming the account and the check, and the socket SHALL stay open.

#### Scenario: Frames left unread, then one read

- **WHEN** an account's socket reads a binary frame, a frame naming `v3.Drives`, a `v2.Drives` whose drive has an empty id, and then a `v2.Drives` naming `atlas`
- **THEN** three lines name the account and the check of each, the socket stays open, and the account's `host.toml` names `atlas` alone

#### Scenario: A drive's repositories that do not read

- **WHEN** an account's `host.toml` names `atlas`, and its socket reads `v3.DriveRepositories` naming `atlas` with `flume`, and then `v3.DriveRepositories` naming `atlas` with `madswan/tools`
- **THEN** one line names the account and the check of the first, the socket stays open, and the file gives `atlas` `madswan/tools` alone

#### Scenario: Spoken versions that do not read

- **WHEN** an account's socket reads `v4.Spoken` naming a version of 0, and then `v4.Spoken` naming 1, 2, 3 and 4
- **THEN** one line names the account and the check of the first, the socket stays open, and after the second the connection sends `v4.Capacity`
