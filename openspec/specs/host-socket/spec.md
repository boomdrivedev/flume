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

Each frame that `flume host` sends on the socket SHALL be text holding one JSON object with exactly `id`, a string of 1 to 128 characters, `name`, the message's full name, `v1.Capacity` or `v2.Repositories`, and `args`, which that message's JSON Schema takes. `flume host` SHALL send no other frame but pings, pongs and a close.

#### Scenario: A frame read by its schema

- **WHEN** a stand-in cloud reads the first frame of a socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, `name` is `v1.Capacity`, and `args` passes version 1's `Capacity.schema.json`

#### Scenario: A frame of version 2 read by its schema

- **WHEN** a stand-in cloud that sent `v2.Drives` reads a `v2.Repositories` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 2's `Repositories.schema.json`

### Requirement: The capacity is the host's as status gives it

The capacity SHALL hold the host's agents running, its bound and its room, and each stream of the host with its name, priority, agents running, bound and room, the numbers and the order of streams that status gives at the same reading (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it). Each account's socket SHALL carry the same capacity.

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

`flume host` SHALL read the host's capacity after each settle and at each event in flume's state folder. Where it reads a capacity that differs from the one it last read, it SHALL send it once on each open socket under a new id. Where it reads the same capacity, it SHALL send nothing (flume-host-keeps-its-socket-alive-with-websocket-pings).

#### Scenario: An agent starts

- **WHEN** the socket is open and an agent starts on the host
- **THEN** the stand-in reads one more `v1.Capacity`, under an id it has not read before, whose `running` is one more and whose `room` is one less

#### Scenario: A settle that changes nothing

- **WHEN** the socket is open and `flume host` settles with no change of any agent, bound or stream
- **THEN** the stand-in reads no frame

#### Scenario: A capacity that returns to an earlier one

- **WHEN** an agent starts and then ends, so the capacity is again the one first sent
- **THEN** the stand-in reads three frames, each under an id of its own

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
- **THEN** each open follows the one before by at least its step and by less than twice its step, the steps being 1, 2, 4, 8, 16 and then 30 seconds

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

### Requirement: A message of version 2 goes only where the cloud spoke version 2

`flume host` SHALL send no frame of version 2 on a connection until it has read, on that connection, a `v2.Drives` that version 2's schema takes, so a cloud that speaks version 1 alone reads `v1.Capacity` alone (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A cloud of version 1

- **WHEN** repositories were given for a drive that the account's `host.toml` names, and a stand-in cloud that sends no frame takes the socket while the host's capacity changes once
- **THEN** the stand-in reads two `v1.Capacity` and no frame of version 2

### Requirement: A frame of the cloud's that flume host does not take is left unread

A frame of the cloud's that is not text holding one JSON object with exactly `id`, `name` and `args`, that names a message other than `v2.Drives` or `v3.DriveRepositories`, or whose `args` its schema refuses, SHALL be left unread. `flume host` SHALL say one line for it naming the account and the check, and the socket SHALL stay open.

#### Scenario: Frames left unread, then one read

- **WHEN** an account's socket reads a binary frame, a frame naming `v3.Drives`, a `v2.Drives` whose drive has an empty id, and then a `v2.Drives` naming `atlas`
- **THEN** three lines name the account and the check of each, the socket stays open, and the account's `host.toml` names `atlas` alone

#### Scenario: A drive's repositories that do not read

- **WHEN** an account's `host.toml` names `atlas`, and its socket reads `v3.DriveRepositories` naming `atlas` with `flume`, and then `v3.DriveRepositories` naming `atlas` with `madswan/tools`
- **THEN** one line names the account and the check of the first, the socket stays open, and the file gives `atlas` `madswan/tools` alone
