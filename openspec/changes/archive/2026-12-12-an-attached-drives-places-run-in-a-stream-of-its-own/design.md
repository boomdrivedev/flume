# Design

## Context

A place's stream is chosen once, in `Engine::stream_of` (`crates/flume-core/src/launch.rs`): the launch's, else the intent's affinity's, else `Host::stream_for`, else `default`. A stream that `Host::streams` does not hold refuses the launch. `Host::streams` gives the streams that the host's configuration declares, `default` always among them. The queue, status, the capacity sent to the cloud, the list, an open by a session's name, the standing roles' reach and the host's terminals each read `Host::streams` directly.

A stream that the host does not declare already reads as one with no settings wherever a place holds it: `Host::pool_for` and `Host::display_for` fall back to the host's own, the queue gives a held place's stream a room with no bound (`streams.entry(..).or_default()`), and `StreamRoom::own_session` names the session by the stream. So the runtime needs nothing new for a stream with no table. What it needs is for the drive's stream to be chosen, to stand among the host's streams, and to carry its source.

A place's drive is the one its launch names, where an attachment of the host names it, else `local` (`a-places-drive-is-the-one-its-launch-names`, `Engine::drive_named`). `Host::attached_drives` gives each attached drive's id. The attachment's `host.toml` also holds each drive's name, as `weir_attach::Drive::name`, which flume host keeps as the account's socket gives it (`flume-host-keeps-each-attachments-drives-the-same-as-its-accounts`, `a-hosts-attachment-lies-in-flumes-configuration-folder`).

Claims this design rests on:

- `an-attached-drives-places-run-in-a-stream-of-the-drives-own@a90a6a265f0c`: the rule this change builds.
- `each-place-runs-in-one-stream-that-the-host-declares@6833f74e0ffd`: its body ends the order at the host's default stream. The decision above puts the drive's stream before it, so this change proposes `each-place-runs-in-one-stream-that-the-host-declares@a0ec7d350c44`, which adds that step with the same statement and names the decision as its cause.
- `an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place@c459df1810b1`: the drive's stream opens in the session named by the stream.
- `a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons@1a81caf57d97`: an open by the drive's stream's name finds its session.
- `status-gives-each-fact-of-each-place-with-where-it-came-from@39ebafbd8f5f`: the place's stream carries `drive` as its source.
- `hosts-are-registered-per-account-and-a-drive-is-served-by-any-host-of-its-stream@8eafd9ec893d`: the host reports each stream's room, the drive's among them.
- `code-outside-a-profile-names-no-tool`: the core reads the drive's name through the host seam and names no tool.

## Goals / Non-Goals

**Goals:**

- One reading of the host's streams in the core, which every reader takes, so that status, the list, an open, the queue and the capacity agree on which streams stand.
- The naming rule for a drive's stream in one place in the core.

**Non-Goals:**

- No event schema changes. `PlaceLaunched` (version 3) carries the stream's name alone, and `v1.Capacity` carries each stream by its name.
- No change to how flume host writes `host.toml`, and no write to the host's configuration.
- No change to a place's drive. A place of `local` still runs in `default`.

## Decisions

### 1. The host seam gives each attached drive with its name

`Host::attached_drives` gives `Vec<AttachedDrive>`, each `{ id, name: Option<String> }`, in order of the id, where it gave ids alone. `AttachedDrive` lives in `crates/flume-seams/src/host.rs`. The core's two readers, `Engine::drive_named` and `served_drives` in `notes.rs`, read each drive's `id`.

flume host's `attach::attached_drives(accounts)` reads each account's `host.toml` in order of the account's id, as it does now, and keeps for each drive the name that the first file to name it gives. `Accounts::drives`, which the resident reads, keeps giving the ids. The fake host keeps `set_attached_drives(&[..])`, each drive with no name, and gains `name_drive(id, name)`.

Path not taken: a second seam method for the names beside `attached_drives`. It reads the same files twice and lets the two answers disagree between reads.

### 2. The core names each drive's stream, and holds the host's streams in one reading

`crates/flume-core/src/drive.rs` gains the naming rule: a drive's stream is its name, else its id where it has no name or another attached drive has the same name. `Engine::host_streams()` gives `Host::streams()` and, for each attached drive whose stream the configuration does not declare, a `Stream` with no settings under the drive's stream's name. `Engine::drive_stream(drive)` gives the stream of one attached drive.

Each reader of `self.host.streams()` in the core takes `self.host_streams()` instead: the launch's check in `launch.rs`, the queue and host status in `room.rs`, `list.rs`, `open.rs`, `standing.rs` and `terminals.rs`. A drive's stream with no table then takes the host's bound, pool, multiplexer, view and terminal app, priority zero and its name as its title, by the fallbacks that already hold for a stream with no table. Where the configuration declares a stream of the drive's stream's name, `host_streams` gives the declared stream, so its settings hold (`an-attached-drives-places-run-in-a-stream-of-the-drives-own`, outcome 4).

A drive named `default`, or named as another declared stream, runs in that stream, as the decision's outcome 4 reads: a stream that the configuration declares comes first.

Path not taken: flume host's `Host::streams` adding the drives' streams. The naming rule is flume's, and the core holds flume's rules. The fake host would then need the rule too, and two copies could drift.

### 3. The launch takes the drive's stream after the host's words

`Engine::stream_of` takes the place's drive, which `launch` reads with `drive_named` before it chooses the stream. After `Host::stream_for` gives none, a drive other than `local` gives `StreamHeld { name: drive_stream(drive), from: StreamFrom::Drive }`. Else the place takes `default`. `StreamFrom::Drive` is spelled `drive` in JSON, and the person's form reads `stream vpp (from drive)`. The refusal's words for a stream that is none of the host's name `the place's drive names` for this source, which only a read of the attachments between two calls reaches.

The stream is fixed at the launch, as every stream is. A place whose drive's attachment goes, or whose drive is renamed, keeps its stream, and the queue gives that stream a room with no settings while the place holds it.

### 4. Status, the list and the capacity read the drive's stream as any other

The host's part of status, the capacity that flume host sends to the cloud and the list each come from `host_streams`, so a drive's stream stands in them before any place runs in it. `StreamStatus` gains no field: the place's stream carries `drive` as its source, and the stream's own title is its name, from `stream-name`.

### 5. The site names the new source

`site/src/content/docs/guides/agent-settings.md` adds the drive's stream to the table of a place's stream's sources, `site/src/content/docs/reference/state.md` adds `drive` to the stream's `from` values, and `site/src/content/docs/reference/commands.md` adds the drive's stream to `--stream`'s order.

### 6. The checks

New engine scenarios in `crates/flume-conformance/src/engine/streams.rs` hold the `streams` delta's scenarios, and one in `crates/flume-conformance/src/engine/list.rs` holds the `the-list` delta's. `the_attached_drives_are_each_drive_an_accounts_host_toml_names` in `crates/flume/src/host/attach.rs` and `the_fake_host_scripts_its_attached_drives` in `crates/flume-fakes/tests/fakes.rs` hold the `seam-contracts` delta's. `streams_and_pools_as_the_configuration_names_them` in `crates/flume-seams/src/round_trip.rs` round-trips `StreamFrom::Drive`.

Existing scenarios that attach the fake host to a drive and launch a place of it with no stream now see that place in the drive's stream, named by its id. Where such a scenario reads the stream's settings, it declares the stream or names `default` in the launch.

## Risks / Trade-offs

- [A drive's stream has no bound of its own] → The host's bound caps it with every other stream, as the decision accepts. The host's configuration can declare `[streams.<name>]` to give it one.
- [A drive's name holds characters that a terminal refuses in a session's name] → The same holds for any stream the configuration declares. The terminal profile refuses the start in its own words, and the place shows the refusal.
- [A stream named by a drive's id longer than 64 characters] → The socket's schema allows ids of 128 characters, and `PlaceLaunched` and `v1.Capacity` carry stream names of 64 or fewer. Drive ids are far shorter today. The capacity already leaves out a stream whose name is too long, with words naming it.
- [Each reading of the host's streams reads the accounts' `host.toml` files] → `served_drives` already reads them at each watch. The files are small, and flume host answers status from the status it keeps (`flume-host-answers-status-from-the-status-it-keeps`).
- [On a host that runs crew, a drive whose crew stream has another name] → Its places run in crew's stream, from the host's word for the repository. The drive's own stream also stands, with no place, and status and the list show it.
