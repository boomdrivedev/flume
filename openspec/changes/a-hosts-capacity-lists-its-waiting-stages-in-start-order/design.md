# Design

## Context

See proposal.md, "Why". The design rests on these accepted claims:

- `the-cloud-shows-flumes-own-start-order-of-the-waiting-stages@1c30b327f954`: flume host sends, in the host's capacity, the account's stages that wait for room in flume's start order, for each stream, each with its place and stage, its place in line in its stream and the room it lacks. A stage of another account counts in the place in line, and the capacity never names it. The capacity's version bounds how many it lists.
- `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it@19bd91aca075` and `a-label-is-a-share-of-its-streams-agents-and-nothing-more@0035ad45e28a`: the order and the room are the host's facts, which status gives.
- `flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once@f2b3518610fa` and `flume-host-keeps-its-socket-alive-with-websocket-pings@d9c550195b6e`: the capacity goes first on each connection, again once for each change under a new id, and whole after a reconnect, with nothing for the cloud to compare.
- `hosts-are-registered-per-account-and-a-drive-is-served-by-any-host-of-its-stream@8eafd9ec893d`: a stream is the host's and no account's, so every account's socket carries the same host and streams.
- `a-places-drive-is-the-one-its-launch-names@74e78ea32aaa` and `a-place-is-named-in-flumes-store-by-its-trace@d06bd68612ba`: a place's drive is its launch's, and flume's store names a place by the 32 hexadecimal digits of its trace.
- `flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema@682e4c3d8d14`, `flume-hosts-socket-schema-is-a-crate-of-its-own@51738a27d997`, `each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`, `each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`, `a-stores-schema-gives-only-limits-both-ends-check@13533e9c8771`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192` and `the-cloud-leads-each-stores-schema@a39b25c328db`: the socket's messages are flume's schema, one closed folder per version, one file per message with its permission, each integer with its maximum, the Rust that weir's generator writes; a spoken version keeps its tree, and the cloud never drops one.
- `each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e`, `flume-hosts-socket-version-2-carries-the-accounts-drives-and-each-drives-repositories@08b6a996d498` and `flume-hosts-socket-version-3-carries-each-drives-registered-repositories@c7ee8dab8ddf`: flume host sends a version's message only on a connection where the cloud showed that it speaks that version. The cloud closes a socket with `1008` at a frame of a version it does not speak, and that close stops the account's socket.
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`, `a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd` and `code-outside-a-profile-names-no-tool@689dfd51f07b`: the core gives the capacity from one reading, and `socket.rs`, which is no seam, holds the code that reaches the cloud.
- `each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time@54096774622d`, `no-open-source-tool-needs-the-cloud@5c59091d89e0` and `flumes-pages-and-help-speak-to-any-hosts-operator@5a7858589d34` bind the socket's lines and the operator's page.

What flume has today, on this change's base:

- `crates/flume-host-socket/schema/` holds versions 1, 2 and 3, all spoken by the cloud's pin. `v1.Capacity` gives the host's `running`, `bound` and `room` and at most 16 streams, each with its `name`, `priority`, `running`, `bound` and `room`.
- `Engine::capacity()` in `crates/flume-core/src/room.rs` reads the room queue once and gives `HostCapacity`, the streams in status's order. `Engine::host_status()` reads the same queue and gives each stream's `queue`, the stages that wait for room in the order they would start, each `Queued` with its place, stage, label, priority, since when, and `wants`, the `RoomWanted` it is short of: `host`, `stream`, `kept-free` or `pool`.
- `crates/flume/src/host/socket.rs`: `Capacities` takes each reading and, where it differs from the last, puts one `v1.Capacity` frame under a new id into a watch channel that every account's socket follows. Each connection sends the channel's frame first and at each change. `Reported` keeps what a connection has read of the cloud: `spoke` once a `v2.Drives` came, and the drives of the account's `host.toml` after it. `told_of` reads `v2.Drives` and `v3.DriveRepositories` and leaves any other frame unread.

## Goals / Non-Goals

**Goals:**

- flume's part of `the-cloud-shows-flumes-own-start-order-of-the-waiting-stages`: version 4 of the socket's schema, and each account's waiting stages in flume's start order, sent only to a cloud that speaks version 4, testable against a stand-in cloud and over the fakes.
- One owner for the order: the core gives it once, status and the capacity read the same queue, and the cloud computes none.

**Non-Goals:**

- The cloud's side: version 4 pinned and marked spoken, `v4.Spoken` sent, and the page's place in line. That is boomdrive-cloud's.
- The wait for room as an event of flume's store, which the page reads to know that a stage waits and since when. That is `flumes-store-records-each-wait-for-room-and-each-priority`, another change of this bolt.
- Any change to `flume status` or to the order in which stages start.
- Proof at a running cloud. `flume:cloud` gains no step until the cloud speaks version 4.
- A seam or a profile. The cloud is no seam.

## Decisions

### 1. Version 4 holds `Capacity`, the whole capacity with each stream's waiting stages

`crates/flume-host-socket/schema/v4/` holds `Capacity.schema.json` and a `shared.schema.json` of its own. `v4.Capacity` is `v1.Capacity`'s fields and forms whole, each stream with one more required field, `waiting`. Each waiting stage is a closed object:

- `place`: the place's id in flume's store, `^[0-9a-f]{32}$`, as flume's store's `place_id`, so the cloud joins it with the store's events of the place.
- `stage`: the stage's name, 1 to 300 characters, as the store's `StageStarted` gives it.
- `line`: its place in line in its stream, an integer of 1 to 9007199254740991.
- `lacks`: the room it lacks, one of `host`, `stream`, `label` and `pool`.

`waiting` holds at most 64 stages. The bound keeps a capacity of 16 streams, each full, under 400 KB, and the page has a place in line for each stage it lists (`a-line-says-only-what-its-record-holds@bae4b2998a19` leaves out the place in line of a stage that no capacity names). The schema says nothing of the stages' order or of a line given twice. The shared file copies version 1's stream's definitions, since a version's check reads its own shared definitions alone. Its examples give a capacity whose streams wait on nothing and one whose stream waits on four stages, one lacking each room.

- Not taken: `waiting` added to version 1. Version 1 is spoken, and a spoken version keeps its tree.
- Not taken: a message of its own for the waiting stages beside `v1.Capacity`. The decision puts them in the capacity, and two messages of one reading could reach the cloud apart, so its lines and its room would disagree.
- Not taken: the place by its name `<kind>--<name>`. The store names a place by its trace, and the page reads that the stage waits from the store.

### 2. The cloud names the versions it speaks in `v4.Spoken`

Version 4 also holds `Spoken.schema.json`. `v4.Spoken` is closed and requires `versions`, at most 64 integers of 1 to 9007199254740991, possibly none. It names `boomdrive.account.write`, so no host can send one that the cloud takes. The cloud sends it on each connection, naming each version that its pin marks spoken. flume host leaves a frame it does not take unread and keeps its socket, so a flume host of version 3 leaves `v4.Spoken` unread.

flume host takes each version that a `v4.Spoken` names as spoken for the rest of the connection: the cloud drops no spoken version, so a later `v4.Spoken` adds to what the connection holds and takes nothing away. It sends `v4.Capacity` only once version 4 is spoken on that connection (`each-tool-offers-only-schema-versions-the-cloud-speaks`). The rule of version 2 stands as it is: `v2.Repositories` waits for a `v2.Drives`.

- Not taken: `v4.Capacity` sent on every connection, with flume's gate reading the cloud's pin. A host can reach a cloud that lags the pin on main, which closes the socket with `1008` and stops it until its `host.toml` is written again (the reason version 2 did not take it).
- Not taken: the versions in a header of the upgrade's answer. The socket's vocabulary is the pinned schema, and weir's attachment crate forms the upgrade.
- Not taken: a `v3.DriveRepositories` read as a sign of version 4. It shows only that the cloud speaks version 3.
- Not taken: a message of the cloud's own in each later version. One list in version 4 tells a later flume host of each later version.

### 3. `v1.Capacity` still goes first, and `v4.Capacity` follows the cloud's `v4.Spoken`

The first frame on each connection stays `v1.Capacity`, as flume host last read it, under the id rule it has today. At the first `v4.Spoken` that names 4, the connection sends the account's `v4.Capacity`, and from then on sends `v4.Capacity` alone at each change of it. On a connection where version 4 is not spoken, `v1.Capacity` goes at each change of what version 1 carries, and a change of the waiting stages alone sends nothing.

- Not taken: waiting for the cloud's first frames before any capacity. The cloud knows the host is alive from its first capacity, and a cloud of version 1 sends no frame.
- Not taken: both versions at each change. The cloud would read each change twice.

### 4. The core gives each stream's waiting stages in status's order

`StreamCapacity` gains `waiting`, each stage that waits for room in the stream in the order of `Engine::host_status()`'s queue, read from the same `Queue` in the same reading. Each entry gives the place's id in flume's store (`drive::store_id`, none for a place whose document names no trace), its drive (`drive::drive_of`), its stage and its `RoomWanted`, as status gives it. Its place in line is its position in the list, from 1. The core names no account and no version: it gives every waiting stage, and `socket.rs` chooses and shapes. So the place in line on the page is the place in line that `flume status` gives on the host.

`HostCapacity` is still compared whole to find a change, and `Capacities` now also gives each reading to the sockets. Two readings that differ in their waiting stages alone give the same `v1.Capacity`, which keeps its id, and the connections that send version 1 send nothing for it.

- Not taken: the order computed again in `socket.rs`. Two orders of one queue can disagree.

### 5. A waiting stage is the account's by its place's drive

An account's waiting stages are those whose place's drive is one that the account's `host.toml` names. Each connection reads the file's drives through weir's attachment crate when it opens, in a call of the core, and takes those that each `v2.Drives` leaves the file naming. A stage of `local`, of a drive that no `host.toml` names, of another account's drive, or of a place with no id in the store, counts in the line of the stages behind it and is never named. Each entry keeps the line that the core gave it, so an account's lines can skip a number.

`lacks` reads status's want in the decision's words: `host` for `host`, `stream` for `stream`, `label` for `kept-free`, the room its stream's other labels hold reserved past its label's share, and `pool` for `pool`.

- Not taken: every waiting stage sent, for the cloud to filter. The decision names no other account's stage in the capacity, and a place's facts reach only its drive's account.

### 6. Each account's `v4.Capacity` has ids of its own

`hold` keeps, across the connections of its account, the last `v4.Capacity` it sent and its id. At each reading on a connection where version 4 is spoken, the connection forms the account's `v4.Capacity` and sends it under a new id, a random UUID of version 4, where it differs from the last sent, and sends nothing where it is the same. At the `v4.Spoken` of a connection opened again, it sends the account's `v4.Capacity` under the last id where it is the same, and under a new id where it changed while the socket was closed. `v1.Capacity`'s ids stay the channel's, the same for every account.

- Not taken: one id for each reading, shared by every account. Each account's `v4.Capacity` differs in its waiting stages, and a change that moves no line of one account's stages would send that account the same capacity under a new id.

### 7. What version 4 leaves out is said

`v4.Capacity` carries the same streams that `v1.Capacity` carries, each stream left out said as today. Where the account has more than 64 stages waiting in a stream, the capacity lists the first 64 of them in start order, and the connection says one line through its `Say`, starting with its UTC time, naming the account, each such stream and how many stages it left out, once for each `v4.Capacity` that leaves some out.

### 8. `v4.Spoken` is read as the cloud's other frames are

`told_of` reads a frame whose name is `v2.Drives`, `v3.DriveRepositories` or `v4.Spoken` and whose `args` pass `flume_host_socket::check`. Any other frame is left unread and said in one line, and the socket stays open. `v4.Spoken` writes no file.

### 9. The decision is proposed to Boom

Decisions 1, 2 and 3 bind what the cloud sends and reads, so they are proposed to Boom as one decision that binds boomdrive-cloud and flume, `flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions`, with this design as its origin.

## Risks / Trade-offs

- [The cloud sends no `v4.Spoken` until boomdrive-cloud pins version 4 and marks it spoken] → flume host sends `v1.Capacity` alone, as today, and the page shows each waiting stage with no place in line.
- [Each start moves the line of every stage behind it, so a busy host sends each account a `v4.Capacity` as often as once for each settle] → A frame goes only where the account's capacity changed, and flume host reads the capacity only after a settle or an event of its state folder.
- [A cloud that speaks version 4 reads `v1.Capacity` and then `v4.Capacity` on each connection] → Each goes under its own id, and the later one holds every field of the earlier.
- [More than 64 stages of one account wait in one stream] → The first 64 have their place in line, a line says how many are left out, and the page shows the rest waiting with no place in line.
- [A drive's place waits on a host whose `host.toml` for that account lags the cloud's drives] → The next `v2.Drives` on the connection keeps the file and the connection's drives, and the next reading names the stage.

## Migration Plan

Nothing to migrate. A flume host of this change speaks version 1 to a cloud that sends no `v4.Spoken`, so either release can go first. To roll back, an earlier flume host leaves `v4.Spoken` unread and sends `v1.Capacity` alone.
