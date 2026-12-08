# Proposal

## Why

A person reads the Construction lane to see what runs, in what order the rest waits for room, and what starts next. The user, 2026-12-07: "there doesn't seem to be any rhyme or reason to the order of everything in the construction column. It seems like there should be some better design for being able to look and see what's running, know what the order is, and know what's running next". They accepted `the-cloud-shows-flumes-own-start-order-of-the-waiting-stages@1c30b327f954` for it: the order is the host's fact, so flume host sends it in the host's capacity, and the cloud computes none of its own.

Today the capacity, `v1.Capacity`, gives each stream's numbers alone. The order in which flume starts the stages that wait reaches no surface but `flume status` on the host. This change is flume's part: the capacity lists, for each stream, the account's waiting stages in flume's start order, each with its place in line and the room it lacks.

## What Changes

- Version 4 of flume host's socket schema, `crates/flume-host-socket/schema/v4/`, holds two messages. `v4.Capacity`, which flume host sends under `boomdrive.host.report`, holds what `v1.Capacity` holds, and for each stream `waiting`: at most 64 stages, each with its place's id in flume's store, its stage, its place in line in its stream and the room it lacks, `host`, `stream`, `label` or `pool`. `v4.Spoken`, which the cloud sends under `boomdrive.account.write`, names the versions of the socket that the cloud speaks. Versions 1, 2 and 3 keep their trees. weir's generator writes `src/generated/v4.rs`, and the crate gives `flume_host_socket::v4`.
- The core's reading of the host's capacity gives each stream's stages that wait for room in the order that status gives them, each with its place's drive and id in flume's store, its stage and the room it lacks.
- On a connection where the cloud sent a `v4.Spoken` that names version 4, flume host sends the account's `v4.Capacity` and, from then on, `v4.Capacity` alone at each change of it. A waiting stage is the account's where its place's drive is one that the account's `host.toml` names. Every waiting stage counts in the place in line, and the capacity never names a stage of another drive.
- Each account's `v4.Capacity` goes under a new id at each change of it, and again whole after a reconnect, under the id it was last sent with where it did not change.
- On a connection where the cloud sent no such `v4.Spoken`, flume host sends `v1.Capacity` as before, and sends no frame for a change of the waiting stages alone.
- A stream's waiting stages past the first 64 of the account's are left out of `v4.Capacity`, and flume host says each stream that leaves some out in one line.
- flume host reads `v4.Spoken` beside `v2.Drives` and `v3.DriveRepositories`. Any other frame is still left unread, said in one line, and the socket stays open.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-socket-schema`: version 4 and its two messages, `v4.Capacity` and `v4.Spoken`, with their permissions, bounds, examples and generated Rust, and the socket's check and names that hold them.
- `host-socket`: the cloud's `v4.Spoken` that flume host reads; `v4.Capacity` that it sends only where the cloud spoke version 4, with the account's waiting stages in flume's start order; when each version of the capacity goes again; what each account's socket carries alike and what is its own.

## Impact

- New: `crates/flume-host-socket/schema/v4/` (`Capacity.schema.json`, `Spoken.schema.json`, `shared.schema.json`) and `crates/flume-host-socket/src/generated/v4.rs`, written by weir's generator at the workspace's revision of weir.
- Changed: `crates/flume-host-socket/src/lib.rs`, `src/generated/mod.rs` and the crate's tests; `crates/flume-core/src/room.rs`, whose `HostCapacity` gives each stream's waiting stages; `crates/flume/src/host/socket.rs`, which reads `v4.Spoken` and sends `v4.Capacity`; `crates/flume/tests/socket.rs`; the section of `flume host` in `site/src/content/docs/reference/commands.md`.
- Other tools: boomdrive-cloud pins version 4 from flume's main once this change lands there, sends `v4.Spoken` on each connection, and reads each stage's place in line from `v4.Capacity`. flume's side works alone against either: against a cloud that sends no `v4.Spoken`, flume host sends `v1.Capacity` alone, as today.
- `flume status` and flume's store are unchanged. The place in line that `v4.Capacity` gives is the stage's place in its stream's queue as status gives it.
- Nothing changes for a host with no `host.toml`.
