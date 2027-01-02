# host-socket Specification

## Purpose
`flume host`'s socket to the cloud, one for each account the host is attached to: its signed open, its frames, the host's capacity it carries and when it sends it, its pings, its reconnects and its refusals, its lines, and its proof at a running cloud.

## Requirements

### Requirement: flume host holds one socket for each account the host is attached to

While an account's `host.toml` under flume's accounts folder attaches the host, `flume host` SHALL hold one socket to the cloud at that file's origin, under that account's key. Each account SHALL have a socket of its own. An account's `host.toml` written while `flume host` runs SHALL have its socket by the next settle (a-host-has-no-runner; each-account-takes-its-work-from-the-control-plane-it-names).

#### Scenario: Two accounts

- **WHEN** `flume host` runs on a scratch host whose accounts folder holds `acct-1/host.toml` and `acct-2/host.toml`, each naming a stand-in cloud of its own
- **THEN** each stand-in takes one socket, each signed by its own account's key, and each reads the same capacity

#### Scenario: An attach while flume host runs

- **WHEN** `flume host` runs with no `host.toml`, and an account's `host.toml` is then written
- **THEN** the stand-in cloud that the file names takes a socket by the end of the next settle

### Requirement: A host with no host.toml opens no socket

With no `host.toml` under flume's accounts folder, or no accounts folder, `flume host` SHALL open no socket, make no connection to any cloud, and keep watch, serve status and lead flume's store as it does without one (no-open-source-tool-needs-the-cloud).

#### Scenario: No attachment

- **WHEN** `flume host` runs on a scratch host with no accounts folder, through settles over a minute
- **THEN** no connection leaves the host, and status and the store answer as they do without the socket

### Requirement: The socket opens as a host's signed upgrade at /host/v1/connect

Each socket SHALL open as a WebSocket upgrade at `/host/v1/connect` of `host.toml`'s cloud origin, over `wss` for an `https` origin and `ws` for an `http` one, with no subprotocol. Its `Authorization` header SHALL hold the statement that weir's attachment crate gives for a connect under that `host.toml`, signed by the account's key at the time of the open, with a fresh nonce for each open (every-connection-of-a-host-dials-out).

#### Scenario: The upgrade a stand-in cloud takes

- **WHEN** `flume host` opens the socket of an account whose `host.toml` names `http://127.0.0.1:<port>`, at a stand-in cloud on that port
- **THEN** the stand-in takes `GET /host/v1/connect` as an upgrade with no `Sec-WebSocket-Protocol`, its `Authorization` is `BoomdriveHost <key>.<time>.<nonce>.<signature>` with `<key>` the account's key's public half, and each later open carries another nonce

### Requirement: Each open stops at the family's limit

Each open of a socket, its TCP connection, its TLS and its upgrade, SHALL end within the family's limit of 30 seconds. An open that is not done at the limit SHALL fail as one that did not reach the cloud, and be tried again.

#### Scenario: A cloud that never answers the upgrade

- **WHEN** a stand-in cloud takes the TCP connection and never answers the upgrade
- **THEN** the open fails 30 seconds after it began, and a later open is tried

### Requirement: Each frame is one message of a version flume host speaks

Each frame that `flume host` sends SHALL be text holding one JSON object with exactly `id`, a string of 1 to 128 characters, `name`, the full name of a message that the schema has the host send, and `args`, which that message's JSON Schema takes. The messages of version 10 that it sends SHALL be `Terminals`, `RelayOffered`, `RelayRefused`, `RelayScreen`, `RelayEnded`, `Amendments` and `AmendmentAnswered`. `flume host` SHALL send no other frame but pings, pongs and a close.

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

#### Scenario: A frame of version 9 read by its schema

- **WHEN** a stand-in cloud that sent `v4.Spoken` naming 9 reads a `v9.Kinds` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 9's `Kinds.schema.json`

#### Scenario: An answer to an amendment read by its schema

- **WHEN** the test `each_answer_to_an_amendment_goes_to_the_cloud` has a stand-in cloud that sent `v4.Spoken` naming 10 send a `v10.Amendment` and read the answer
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 10's `AmendmentAnswered.schema.json`

### Requirement: The capacity is the host's as status gives it

The capacity SHALL hold the host's agents running, its bound and its room, and each stream of the host with its name, priority, agents running, bound and room, the numbers and the order of streams that status gives at the same reading (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it). Each account's socket SHALL carry the same `v1.Capacity`, and the same host and streams in `v4.Capacity`, whose waiting stages alone are each account's own.

#### Scenario: A host and its streams

- **WHEN** the host is bounded at 4 with 3 agents running, `work` at priority 10 runs 2 of its bound of 2, and `default` runs 1 with no bound of its own
- **THEN** the capacity holds a bound of 4, 3 running and a room of 1, `work` with priority 10, 2 running, a bound of 2 and a room of 0, then `default` with priority 0, 1 running, and a null bound and room

### Requirement: A capacity holds only what version 1 carries

Where the host has more than 16 streams, the capacity SHALL hold the first 16 in status's order. A stream whose name is more than 64 characters SHALL be left out. `flume host` SHALL say each stream it left out, and why, in one line for each capacity that leaves one out.

#### Scenario: Seventeen streams and a long name

- **WHEN** the host declares 17 streams, one of which is named in 65 characters
- **THEN** the capacity holds the first 16 streams of status's order that have names of 64 characters or fewer, one line names each stream left out, and the frame passes version 1's schema

### Requirement: The capacity goes first on each connection

The first frame on each connection SHALL be the host's capacity as `flume host` last read it, before any other frame.

#### Scenario: A first connection

- **WHEN** a stand-in cloud takes a socket of `flume host`
- **THEN** the first frame it reads is `v1.Capacity` with the host's capacity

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

### Requirement: After a reconnect the whole capacity goes again

After a socket is opened again, its first frame SHALL be the host's whole capacity: under the id it was last sent with where it did not change while the socket was closed, and under a new id where it did. `flume host` SHALL send nothing for the cloud to compare with what it holds.

#### Scenario: A reconnect with no change

- **WHEN** the stand-in closes the socket abnormally and takes the next one, and the host's capacity did not change
- **THEN** the first frame on the new socket is the same `v1.Capacity` under the same id

#### Scenario: A reconnect after a change

- **WHEN** an agent starts while the socket is closed, and the stand-in then takes the next socket
- **THEN** the first frame on the new socket is the changed capacity under a new id, and no frame holds the earlier capacity

### Requirement: Pings keep the socket alive

`flume host` SHALL send a WebSocket ping on each open socket every 30 seconds, and SHALL send no message of its own to keep it. A socket that gives no frame within 30 seconds of a ping SHALL be taken as dropped, and opened again.

#### Scenario: An idle socket

- **WHEN** the socket is open for 95 seconds with no change of the host's capacity
- **THEN** the stand-in reads 3 pings and no text frame, and the socket stays open

#### Scenario: A cloud that falls silent

- **WHEN** the stand-in stops reading the socket and answers no ping
- **THEN** `flume host` drops the socket within 60 seconds of the stand-in's last answer, and opens it again

### Requirement: A socket that drops is opened again on a bounded backoff with jitter

A socket that drops, or an open that does not reach the cloud, SHALL be tried again after a pause. The pauses' steps SHALL begin at 1 second and double to 30 seconds at the most, each pause its step and a random part of less than its step. The steps SHALL begin again at 1 second once a socket has stayed open for 30 seconds. No open SHALL follow another with no pause (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).

#### Scenario: An unreachable cloud

- **WHEN** an account's `host.toml` names a port where nothing listens, over 10 minutes
- **THEN** each open follows the one before by at least its step, the steps being 1, 2, 4, 8, 16 and then 30 seconds, and the 10 minutes hold more opens than steps with no longest one allow

### Requirement: A refusal stops the account's socket until its host.toml is written again

An upgrade answered 401, a statement weir cannot give for the account, a close of the cloud's with `1008`, or a close with `1000`, as when a newer connection of the host replaced this one, SHALL stop that account's socket. `flume host` SHALL say it in one line naming the account and why, and open no socket for the account until its `host.toml` is written again or `flume host` starts again. Every other failure SHALL be tried again.

#### Scenario: A statement refused

- **WHEN** the stand-in answers the upgrade 401 with `{"refused":"statement"}`
- **THEN** one line names the account and the refusal, and over 10 minutes no other open of that account is tried, while each other account's socket stays open

#### Scenario: A key not kept

- **WHEN** an account's `host.toml` names a key that the host's key store does not keep
- **THEN** one line names the account and says that weir gave no statement for it, no connection is made for that account, and over 10 minutes no other open of it is tried

#### Scenario: A frame refused

- **WHEN** the stand-in closes the socket with `1008`
- **THEN** one line names the account and the close, and over 10 minutes no other open of that account is tried

#### Scenario: The host.toml written again

- **WHEN** an account's socket was stopped by a refusal, and its `host.toml` is then written again
- **THEN** its socket is opened by the end of the next settle

#### Scenario: A replaced socket

- **WHEN** the stand-in closes the socket with `1000` and the words `a newer connection of this host replaced this one`
- **THEN** one line names the account and says that a newer connection of the host replaced its socket, and no other open of that account is tried

#### Scenario: A failure tried again

- **WHEN** the stand-in answers the upgrade 503
- **THEN** the open is tried again after the backoff's pause

### Requirement: flume host says one line when the cloud goes and one when it returns

`flume host` SHALL say one line when an account's socket drops or its first open does not reach the cloud, and one line when it opens again, and none for each try between. Each line about the cloud SHALL start with its time, RFC 3339 in UTC to the second (a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns; each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).

#### Scenario: Five failed tries and a return

- **WHEN** an account's socket drops, five opens fail, and the sixth opens
- **THEN** `flume host` says two lines about that account, one that the socket dropped and one that it opened again, each starting with its UTC time

### Requirement: A stopping flume host closes each socket

When `flume host` stops, it SHALL close each open socket with `1001` before it ends, and SHALL wait for no close past the family's limit.

#### Scenario: flume host stops

- **WHEN** `flume host` holds a socket and stops, as on SIGTERM
- **THEN** the stand-in reads a close with `1001`, and the socket's task ends

### Requirement: The capacity is proven at a running cloud

`flume:cloud` SHALL attach a scratch host to the running cloud that `FLUME_CLOUD_ORIGIN` names, hold its socket as `flume host` holds it with the host's key kept in memory, and read the account's view as the cloud's stand-in member until the view names the host alive with its capacity, or fail after 60 seconds.

#### Scenario: The host alive with its streams

- **WHEN** `flume:cloud` runs against a running cloud, and the scratch host's socket sends a capacity whose stream `default` has a room of 3
- **THEN** the account's view names the host `alive`, and its capacity names the stream `default` with a room of 3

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

### Requirement: A message of version 2 goes only where the cloud spoke version 2

`flume host` SHALL send no frame of version 2 on a connection until it has read, on that connection, a `v2.Drives` that version 2's schema takes, so a cloud that speaks version 1 alone reads `v1.Capacity` alone (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A cloud of version 1

- **WHEN** repositories were given for a drive that the account's `host.toml` names, and a stand-in cloud that sends no frame takes the socket while the host's capacity changes once
- **THEN** the stand-in reads two `v1.Capacity` and no frame of version 2

### Requirement: A frame of the cloud's that flume host does not take is left unread

`flume host` SHALL leave unread a frame of the cloud's that is not text holding one JSON object with exactly `id`, `name` and `args`, whose `args` its schema refuses, or that names a message other than `v2.Drives`, `v3.DriveRepositories`, `v4.Spoken`, `v7.DriveFollows`, `v8.Drives`, `v10.RelayAsked`, `v10.RelayKeys`, `v10.RelayLeft` and `v10.Amendment`. It SHALL say one line naming the account and the check, once on a connection for each name it does not take. The socket SHALL stay open.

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

### Requirement: flume host passes over a drive's phases

`flume host` SHALL pass over a `v8.DrivePhases` with no line, since the cloud sends it at each connection and `flume host` has no use for it. The socket SHALL stay open.

#### Scenario: Drives with stores that do not read, and a drive's phases

- **WHEN** an account's `host.toml` gives `atlas` stores, and its socket reads `v8.Drives` naming `atlas` with a store `No Store`, then `v8.DrivePhases` naming `atlas` three times, then `v8.Drives` naming `atlas` with `flume` and `timber`
- **THEN** one line names the account and the check of the first frame, no line names `v8.DrivePhases`, the socket stays open, and the file gives `atlas` `flume` and `timber`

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

### Requirement: A stage waiting its turn or on its conversation lacks the host's room

In `v4.Capacity`, a waiting stage that status gives waiting its turn,
or waiting on a process of its conversation, SHALL lack `host`, as
version 4 names no other room for either. A stage that status gives
short of the host's room SHALL lack `host` whatever bound it names
(`the-cloud-shows-flumes-own-start-order-of-the-waiting-stages`). A stage
that waits on a source of its context waits on no room, and SHALL not be
listed.

#### Scenario: A turn and a conversation

- **WHEN** the test `a_turn_and_a_conversation_lack_the_host` forms the account's `v4.Capacity` from a reading in which three stages of the account wait in `work`, whose wants status names `turn`, `conversation` and `host` at its bound of 2
- **THEN** each of the three lacks `host`

### Requirement: The host's versions are the set's and each tool's, flume's its own

`v5.Versions` SHALL give `set`, the managed layer's `[set] version`, or null where the configuration gives no `[set]`, and `tools`: each tool that `[set.tools]` names with its version, but `flume`, and `flume` at the version that the running flume reads beside its executable, where it reads one; each tool once, sorted by name. Each account's socket SHALL carry the same `v5.Versions` under the same id (`flume-reads-the-sets-versions-from-its-managed-layers-set-table`).

#### Scenario: A host of a set

- **WHEN** the managed layer gives `[set] version = "0.55.4"` and `[set.tools]` naming `weir` at `0.125.0` and `boom` at `0.38.0`, flume's own version is `0.51.4`, and the host's versions are read
- **THEN** `v5.Versions` gives `set` `0.55.4` and the tools `boom` at `0.38.0`, `flume` at `0.51.4` and `weir` at `0.125.0`, in that order, and passes version 5's schema

#### Scenario: A flume installed alone

- **WHEN** the host's configuration gives no `[set]`, flume's own version is `0.51.4`, and the host's versions are read
- **THEN** `v5.Versions` gives `set` null and the one tool `flume` at `0.51.4`

#### Scenario: A set that names flume

- **WHEN** the managed layer gives `[set] version = "0.55.4"` and `[set.tools]` naming `flume` at `0.1.0`, and flume's own version is `0.51.4`
- **THEN** `v5.Versions` names `flume` once, at `0.51.4`

#### Scenario: A flume with no version of its own

- **WHEN** flume reads no version beside its executable, and the managed layer gives `[set] version = "0.55.4"` and `[set.tools]` naming `flume` at `0.51.4` and `weir` at `0.125.0`
- **THEN** `v5.Versions` gives `set` `0.55.4` and the one tool `weir` at `0.125.0`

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

### Requirement: The host's kinds are its own lock's

`v9.Kinds` SHALL give each entry of the host's own lock of kinds, in the lock's order: its identity and its hash as they stand there, and the label its package declares, or null where it declares none or the host holds no package at the lock's hash. It SHALL name no kind that only a repository declares or locks. A lock that holds no entry, or no lock, SHALL give an empty list (`nothing-starts-on-a-kind-no-host-holds`).

#### Scenario: The host's lock whole

- **WHEN** the host's lock records `acme/review@1`, whose package at the lock's hash declares the label `a review`
- **THEN** the kinds are `acme/review@1` alone, with the lock's hash and the label `a review`

#### Scenario: A kind that only a repository declares

- **WHEN** a repository declares the kind `secret` and its lock records `acme/sweep@1`, and the host's lock records neither
- **THEN** the host's kinds name neither

#### Scenario: A package that is not the lock's

- **WHEN** the host's lock records `acme/review@1` at a hash that its package does not have, and `other/gone@4`, whose source the host does not declare
- **THEN** the kinds hold both, each with the lock's hash and a null label

#### Scenario: An empty lock

- **WHEN** the host's lock holds no entry
- **THEN** the kinds are an empty list

### Requirement: The host's kinds go whole where the cloud spoke version 9

`flume host` SHALL send no `v9.Kinds` on a connection until it has read there a `v4.Spoken` that names 9. At the first such `v4.Spoken` it SHALL send the host's kinds whole, after the `v5.Versions` due there, and it SHALL send them whole again at each change of the host's lock, which it reads at each reading of the host's capacity, each time under a new id (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A cloud that speaks version 9

- **WHEN** a stand-in cloud sends `v4.Spoken` naming 1 to 9
- **THEN** it reads `v1.Capacity`, one `v4.Capacity`, one `v5.Versions` and one `v9.Kinds`, in that order

#### Scenario: A cloud that does not name version 9

- **WHEN** a stand-in cloud sends `v4.Spoken` naming 1 to 8, and the host's lock then changes
- **THEN** it reads no frame of version 9

#### Scenario: Version 9 named later on the connection

- **WHEN** the same stand-in later sends `v4.Spoken` naming 1 to 9, twice
- **THEN** it reads one `v9.Kinds`, of the lock as it stands then

#### Scenario: The lock changes

- **WHEN** the host's lock gains `acme/sweep@1` before a settle
- **THEN** the stand-in that spoke version 9 reads one more `v9.Kinds`, holding both kinds, under an id it has not read before

#### Scenario: A settle that changes no kind

- **WHEN** a settle ends and the host's lock is as it was
- **THEN** no `v9.Kinds` goes

#### Scenario: A lock that empties

- **WHEN** the last entry of the host's lock is removed
- **THEN** the stand-in reads a `v9.Kinds` whose list is empty

#### Scenario: A reconnect

- **WHEN** the socket drops and the stand-in sends `v4.Spoken` naming 9 on the next one
- **THEN** it reads the kinds whole again, under a new id

### Requirement: Kinds that flume host cannot read or carry are said

Where the host's lock cannot be read, `flume host` SHALL send no `v9.Kinds` for it, and SHALL say so in one line while its words stand. `v9.Kinds` SHALL hold only what version 9 takes, its first 256 kinds, each source and name of at most 64 characters and each label of at most 64, a longer label going as null, and `flume host` SHALL name in one line each kind and each label that it leaves out.

#### Scenario: A lock that cannot be read

- **WHEN** the host's lock becomes no TOML, and two settles end
- **THEN** no `v9.Kinds` goes, and one line names the lock and why

#### Scenario: More than version 9 carries

- **WHEN** the lock records a kind whose label has 65 characters, one whose name has 65 characters, and 256 more
- **THEN** the message holds 256 kinds and passes version 9's schema, the first kind's label is null, and the words name the label, the long name and the last kind

### Requirement: The computer says that it relays terminals

`flume host` SHALL send `v10.Terminals` once on each connection, at the first `v4.Spoken` there that names 10, after the `v9.Kinds` due there. Its `relays` SHALL be true, since the key that signs an offer was read to sign that connection's own upgrade; a computer whose key cannot be read opens no socket and so says nothing (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A cloud that speaks version 10

- **WHEN** a stand-in cloud sends `v4.Spoken` naming 1 to 10, twice
- **THEN** it reads one `v10.Terminals`, whose `relays` is true

#### Scenario: A cloud that does not name version 10

- **WHEN** a stand-in cloud sends `v4.Spoken` naming 1 to 9
- **THEN** it reads no frame of version 10

### Requirement: weir signs each offer with the host's key

`flume host` SHALL have weir sign each offer by the host's key, read anew for each, and SHALL salt the relay's keys by the same bytes. Where the key store is locked or gives no key, it SHALL refuse the ask as `terminal`, wake no agent, and say the store's words once on the connection, with no key in them. An ask after the store opens SHALL be offered (`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach`).

#### Scenario: The example's offer

- **WHEN** the offer of version 10's worked example is signed through weir by the example's made-up key
- **THEN** the signature and the bytes that flume takes the salt from are the example's

#### Scenario: A key store that is locked, and opens later

- **WHEN** two asks come while the key store is locked, and one after it opens
- **THEN** the first two are refused for `terminal`, one line names the account and the store's failure, and the third is offered

#### Scenario: A sleeping agent under a locked store

- **WHEN** an ask with `wake` comes for a sleeping agent while the key store is locked
- **THEN** it is refused for `terminal`, and the agent sleeps on

### Requirement: The computer checks the member of each ask itself

Before any word of the place, `flume host` SHALL check that the touch was made less than 8 hours ago and no more than 5 minutes ahead, by a key that stands for the member in its own copy of the account's ledger, over that ask, its person present, and SHALL else refuse as `touch`, or as `ledger` where it cannot read the copy. It SHALL believe no key that the cloud alone names. The cloud alone SHALL check the member's role until weir's reader of the ledger answers a member's role.

#### Scenario: Asks of a member who does not stand

- **WHEN** asks come whose touch is 8 hours old, whose touch is more than 5 minutes ahead, of a member no key stands for, and with a ledger that cannot be read
- **THEN** they are refused for `touch`, `touch`, `touch` and `ledger`, and one line names the account and why its ledger is not read

### Requirement: The ledger is read in its one form

`flume host` SHALL read its copy of the account's ledger in the ledger's one form, the newest, and SHALL refuse an ask as `ledger` where the copy holds an entry of an older one (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: An ask over a ledger of the one form

- **WHEN** the account's ledger holds a member's first key and role, a machine's key and a team, and asks come with a touch by the member's key and with one by another key
- **THEN** the first is offered, and the second is refused for `touch`

#### Scenario: An ask over a ledger of an older form

- **WHEN** the account's ledger holds a member's first key in the form before, and an ask comes with a touch by that key
- **THEN** it is refused for `ledger`, and one line names the account and the entry that is not read

### Requirement: The place and its terminal are checked in the form's words

`flume host` SHALL refuse an ask with a `v10.RelayRefused` as `place` where the account's `host.toml` does not name its drive or the drive has no such place, as `ended` where the agent's terminal goes before its first screen, and as `terminal` where the agent's terminal offers no relay.

#### Scenario: A place or a terminal that is not there

- **WHEN** asks come of a drive the file does not name, of a place the drive does not have, and of a terminal that offers no relay
- **THEN** they are refused for `place`, `place` and `terminal`

### Requirement: A sleeping agent wakes only where the ask says so

`flume host` SHALL refuse an ask of a sleeping agent as `asleep`, and where the ask says to wake it, SHALL resume its session with none of the member's words and then relay it. A question that the agent waits on SHALL stay open under its key. It SHALL refuse as `wake` where the agent does not live after that (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: A sleeping agent

- **WHEN** an ask comes for a talk that hibernates, and then the same with `wake`
- **THEN** the first is refused for `asleep`, and the second wakes the agent and is offered

#### Scenario: An agent asleep on its question

- **WHEN** an ask with `wake` comes for a code stage that hibernated waiting on its answer, and the member types to it and its agent records those words as the answer
- **THEN** it is offered, the question stands open under its key until then, and the answer is taken in the same start

### Requirement: A computer carries eight relays at once

`flume host` SHALL carry at most 8 relays at once, over every account, and SHALL refuse an ask past them as `busy`.

#### Scenario: A ninth relay

- **WHEN** a computer carries eight relays over two connections and a ninth is asked
- **THEN** it is refused for `busy`, and once one of the eight ends another is offered

### Requirement: A relay is sealed between the page and the computer

`flume host` SHALL answer an ask that stands with a `v10.RelayOffered` of a P-256 key made for that relay alone, signed with the ask by the host's Ed25519 key. It SHALL seal each line to the page, and open each of the page's, as version 10 names it, so that nobody between the two reads one (`a-launchs-terminal-is-relayed-encrypted-end-to-end`).

#### Scenario: The cloud's own vector

- **WHEN** the vector that the cloud made of one whole relay is read
- **THEN** the offer's signed bytes, the touch's message and each sealed line of the computer's are the vector's, and each of the page's lines opens to the vector's

#### Scenario: A line that is no UTF-8

- **WHEN** a line of the page's opens to bytes that are no UTF-8
- **THEN** the page is told that it was not typed, the agent gets nothing of it, and the relay goes on

#### Scenario: The spelling of a key

- **WHEN** 64 keys are made for relays
- **THEN** version 10's schema takes each

### Requirement: A page that may open a terminal reads what its place's starts were given

On a relay that it was offered, a page SHALL ask for one start by the line `{"given":{"stage":…,"start":…}}`, and `flume host` SHALL answer with one `given` line at once. The line is of the sealed talk alone, and no published schema holds it. An answer over 262,144 bytes SHALL be refused on that line with its size and the command that gives it whole. A member whose ask for the terminal is refused SHALL get no such line (`a-launchs-terminal-is-relayed-encrypted-end-to-end`).

#### Scenario: Who may open the terminal, and who may not

- **WHEN** a member whom the computer refuses a terminal sends the ask, and then one whom it offers the terminal asks for the start 1 and for one that the stage has not had
- **THEN** the first gets nothing beside the refusal, the other gets the start's prompt and then why the other start is not given, and the agent is typed nothing

#### Scenario: Texts past a line's limit

- **WHEN** the unit test `a_start_goes_to_the_page_that_asked_for_it` has a page ask for a start and gives it texts within the limit and past it
- **THEN** the first go at once, whatever the page has drawn, and the second are refused naming `flume prompt` and the start

### Requirement: A page reads the starts of a place whose agent has ended

`flume host` SHALL offer a member who stands a relay of a place whose agent has ended, as for one that lives. Its first line SHALL be `unread` with `"ended": true` beside it, and it SHALL answer each `given` line from the place's files with no terminal asked. Such a relay is one of the eight. An ask of a sleeping agent SHALL stay refused as `asleep` unless it says to wake it.

#### Scenario: An ended place's start

- **WHEN** a fix's agent has ended, and an ask comes of a member who does not stand and then of one who does, who asks for the start 1
- **THEN** the first is refused for `touch`, and the second gets the line with `ended` and then the start's prompt, with no terminal asked

### Requirement: The computer says which asks it takes

The first line of each relay that `flume host` carries SHALL have `takes` beside what it holds: the names of the asks that the computer answers there, `given` and `size`, or `given` alone for a place whose agent has ended. No later line SHALL have it. A page asks only what it names, and a first line without it is an older computer's, which takes neither.

#### Scenario: The first line of a relay

- **WHEN** the unit test `the_first_line_says_what_the_computer_takes` opens a relay with a screen, with a screen past a line's limit and with an ended place's line, and then gives each another line
- **THEN** the first two say `given` and `size`, the third `given`, and no second line has `takes`

#### Scenario: A page that knows both asks, and an older computer

- **WHEN** such a page reads the first line of an older computer, and then that of this one
- **THEN** it asks the first for nothing, and gets its answer from the second for each ask

### Requirement: Neither side ends a relay at the other's newer line

`flume host` SHALL answer a page's line that it does not know with `untyped`, and the relay SHALL go on. It SHALL send a `given` line to a page that asked for it alone, since an older page leaves the relay at a line with none of `screen`, `unread` and `untyped`.

#### Scenario: An older computer

- **WHEN** the unit test `an_older_flume_takes_neither_ask_for_input` has an older flume's reader read both asks, and a page sends a line of an unknown name and then the text `yes`
- **THEN** each ask reads as no input, and the page gets `untyped` and then a screen with `yes`

#### Scenario: An older page

- **WHEN** a page that knows neither ask opens the terminal of a live agent and then of an ended one, types, and names a key that is none
- **THEN** each line that it gets has one of the three

### Requirement: A page asks for its terminal's size

On a relay that it was offered, a page SHALL ask for a size by the line `{"size":{"columns":…,"rows":…}}`, whole numbers from 20 to 500 and from 5 to 300, and the next `screen` line SHALL say the size that holds. Any other numbers SHALL get an `untyped` line with those bounds, and ask the terminal for nothing. The line is of the sealed talk alone.

#### Scenario: A size taken, and one that is none

- **WHEN** a page on an open relay asks for 2 columns and 1 row, and then for 120 columns and 40 rows
- **THEN** the first gets an `untyped` line naming the bounds, and after the second the next screen has 120 columns and 40 rows

### Requirement: A relay to a page keeps nothing it carried

No screen, no key pressed and no typed word of a relay to a page SHALL stand in a store, a line of flume host's, a trace or an error (`a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing`).

#### Scenario: A page that types

- **WHEN** a page asks for a live fix whose screen is `secret-screen`, is offered, and types `secret-typed` and then `enter`
- **THEN** it opens the screen, then a screen that holds what it typed, the agent took `secret-typed`, and no line of flume host's and no held state holds either

### Requirement: A page gets the newest screen as fast as it draws

`flume host` SHALL send the next screen only once the page has said that it saw the last, and then the newest alone. The first screen that changes after the page's keys SHALL go at once, and any other no sooner than 100 milliseconds after the one before. A line over 262,144 bytes SHALL go as `unread`.

#### Scenario: A page that has not drawn the last screen

- **WHEN** three screens come before the page has said that it saw the first
- **THEN** the page gets the first alone, and once it has seen it the newest alone

### Requirement: A relay to a page says why it ended

A relay to a page SHALL end with a `v10.RelayEnded`: `gone` where the agent's terminal goes or the page sends lines faster than the terminal takes them, `time` 8 hours after the touch, `permission` where the member's key stands no more in the computer's copy of the ledger, read again each minute, `ledger` where the computer cannot read that copy then, `seal` where a line does not open or its number is not the next, and `stopped`, before the close, as `flume host` stops.

#### Scenario: Each end

- **WHEN** a relay's agent is killed, its time comes, its member's key stands no more, the ledger cannot be read any more, a line comes out of its turn, and `flume host` stops
- **THEN** it ends for `gone`, `time`, `permission`, `ledger`, `seal` and `stopped`

### Requirement: A relay ends soon after its page or its connection goes

A relay SHALL end, with nothing sent, within a second after its page leaves it or its connection drops. A connection lost unseen drops within the bound of the socket's pings.

#### Scenario: A connection that drops

- **WHEN** the connection of four of eight relays drops
- **THEN** four end, and the computer has room for four more

### Requirement: flume host keeps each amendment that the cloud sends

`flume host` SHALL take each `v10.Amendment` for a place that it holds, by its id in the store of the drive that the message names, where the account's attachment names that drive, and SHALL keep it as `flume amend` does, whole. It SHALL take the amendments of one connection in the order that they came.

#### Scenario: Two amendments from the cloud

- **WHEN** the test `amendments_from_the_cloud_are_kept_in_order` has a stand-in cloud send two amendments of a place that waits for room
- **THEN** the place holds both in that order, each equal to what was sent, and each is answered `kept`

#### Scenario: A drive of another account

- **WHEN** the test `an_amendment_of_a_drive_not_attached_is_left` has the cloud of one account send an amendment that names a drive of another account
- **THEN** nothing is kept, one line names the account and the place, and no answer is sent

### Requirement: flume host answers each amendment by its id

`flume host` SHALL answer an amendment by its id with `v10.AmendmentAnswered`, on the connection that it came by, as `flume amend` answers it. It SHALL send `kept` only once the store holds the amendment, and SHALL answer one sent again in the same way. The amendments after one that is not kept SHALL be taken. For a place that it holds no more it SHALL answer what the drive's store says of the place, and SHALL say `landed` or `ended` only where the store shows that end.

#### Scenario: Each answer

- **WHEN** the test `each_answer_to_an_amendment_goes_to_the_cloud` sends an amendment of a running place, of a submitted place, of a landed place and of a dropped place
- **THEN** the answers are `kept` not queued, `kept` queued, `refused` `landed` and `refused` `ended`, each with the amendment's id

#### Scenario: Sent again on the next connection

- **WHEN** the test `an_amendment_sent_again_is_answered_again` drops the connection before the answer is read, and the cloud sends the amendment again on the next one, and once more after the place landed and the host let go of it
- **THEN** each is answered `kept`, and the place holds it once

#### Scenario: One that is not kept, and the next

- **WHEN** the test `an_amendment_not_kept_is_answered_and_the_next_is_kept` has the cloud send an amendment with a token in its words, one that follows it, and one that follows none
- **THEN** the answers are `not_kept` for `secret_in_words`, `not_kept` for `follows`, and `kept`, and no frame and no line holds the token

### Requirement: A fault of the computer gets no answer

Where a fault of the computer keeps flume host from taking an amendment, it SHALL send no answer and SHALL say one line with the place, the id and why, and no words of the amendment. Such a fault is a store that refuses the commit, a place that this host does not hold and whose work goes on, one that its copy of the store does not know, since the copy can be behind, or a cloud that did not name version 10 in `v4.Spoken`. The socket SHALL stay open, and one sent again later SHALL be taken anew.

#### Scenario: A store that refuses the commit

- **WHEN** the test `an_amendment_the_store_refuses_gets_no_answer` has the drive's store refuse the commit, and later take it when the amendment is sent again
- **THEN** no answer is sent the first time and one line names the place and the id, and the second time the answer is `kept`

#### Scenario: A place on another computer

- **WHEN** the test `an_amendment_of_a_place_elsewhere_gets_no_answer` has the cloud send an amendment of a place that the drive's store holds, whose work goes on and which another host made
- **THEN** no answer is sent, and one line names the place and says that this computer does not hold it

#### Scenario: A place that the store does not know

- **WHEN** the test `an_amendment_of_a_place_the_store_does_not_know_gets_no_answer` has the cloud send an amendment of a place that this computer's copy of the drive's store does not know, and send it again once the copy shows that the place was dropped
- **THEN** no answer is sent the first time and one line names the place and the id and says that the copy does not know the place, and the second time the answer is `refused` `ended`

### Requirement: The host says that it takes amendments

`flume host` SHALL send `v10.Amendments` with `takes` true once on each connection, under a new id, at the first `v4.Spoken` there that names 10, after the `v10.Terminals` due there and before it answers any amendment. To a cloud that does not name 10 it SHALL send none (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: An amendment right after the spoken versions

- **WHEN** the test `a_host_that_answers_an_amendment_has_said_that_it_takes_them` has a stand-in cloud send `v4.Spoken` naming 1 to 10 two times and, with no wait, a `v10.Amendment`
- **THEN** it reads one `v10.Amendments`, whose `takes` is true, before it reads `v10.AmendmentAnswered`, and reads one more under another id on the next connection

#### Scenario: A cloud that does not name version 10

- **WHEN** the same test's cloud sends `v4.Spoken` naming 1 to 9
- **THEN** it reads no `v10.Amendments`

### Requirement: A cloud that does not know the message closes the socket until a restart

Where a cloud names version 10 and closes the socket with `1008` at `v10.Amendments`, `flume host` SHALL do as at each such close: say one line with the account and why, and open no socket for the account until its `host.toml` is written again or `flume host` starts again. The places on the computer SHALL go on.

#### Scenario: An older cloud, then a newer one

- **WHEN** the test `an_older_cloud_closes_at_the_message_and_a_restart_mends_it` has a stand-in cloud close with `1008` at `v10.Amendments`, and later has flume host start again with a cloud that reads it
- **THEN** one line names the account and the close, no connection comes until the restart, and after it the socket stays open
