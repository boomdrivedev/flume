# Proposal

## Why

On a host with no runner, such as a member's Mac, nothing writes a stream for each drive. So every place of every attached drive runs in flume's `default` stream, in one session and one room, and a person cannot tell one drive's agents from another's. On 2026-12-11 Amy's places of `vpp` ran in `default` on her Mac. The accepted decision `an-attached-drives-places-run-in-a-stream-of-the-drives-own` gives each attached drive a stream of its own, with no step in the host's setup.

## What Changes

- **Each attached drive has a stream of its own.** While an attachment of the host names a drive, the host's streams hold a stream for it, named by the drive's name. Where the drive has no name, or two attached drives have one name, the drive's id names it.
- **The drive's stream has no settings of its own.** It takes the host's bound, pool, multiplexer, view and terminal app, priority zero and its name as its title, and opens in its own session named by the stream. Where the host's configuration declares a stream of that name, the drive's stream is that stream, with its settings.
- **A place of an attached drive runs in the drive's stream** where its launch, its intent's affinity and the host's configuration name no stream for it. The order is the launch's, the intent's, the host's word for the repository and kind, for the repository and for the kind, then the drive's, then `default`. A place of `local` still runs in `default`.
- **Status gives the place's stream from `drive`,** and status, the list, the capacity sent to the cloud and an open by session name each read the drive's stream as one of the host's streams.
- **The host's facts give each attached drive's name** beside its id, as the attachment's `host.toml` gives it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `streams`: a place of an attached drive runs in the drive's own stream after the host's words and before `default`, and each attached drive's stream stands among the host's streams.
- `the-list`: the list gives a line for each attached drive's stream, as it does for each stream the host declares.
- `seam-contracts`: the host's facts give each attached drive's name beside its id.

## Impact

- `crates/flume-seams/src/host.rs`: `StreamFrom::Drive`, and `Host::attached_drives` gives each drive's id and name.
- `crates/flume-core/src/drive.rs`, `launch.rs`, `room.rs`, `list.rs`, `open.rs`, `standing.rs`, `terminals.rs`, `notes.rs`: one reading of the host's streams with each drive's stream, and the launch's choice of the drive's stream.
- `crates/flume/src/host/attach.rs`, `crates/flume/src/host/mod.rs`: the real host reads each drive's name from the accounts' `host.toml` files.
- `crates/flume-fakes/src/host.rs`: the fake host scripts a drive's name.
- `crates/flume-conformance/src/engine/streams.rs`, `list.rs`: engine scenarios of the drive's stream.
- `site/src/content/docs/`: the stream's sources name `drive`.
- No event schema changes: `PlaceLaunched` carries the stream's name alone, and `v1.Capacity` carries each stream by its name.
