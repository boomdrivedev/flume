# Proposal

## Why

A reader of flume's store that keeps its own position, such as Rollway on a drive with no cloud, records each unit's run from the place's `PlaceLaunched` and `PlaceEnded`, and saves the number of the event it read in the same transaction (`a-reader-keeps-its-own-position`). Each read of a tool's state goes to its resident (`reads-go-through-the-resident`). flume host gives a reader the deliveries past a number (`flume inbox --after`), and it gives no read of a drive's launches and ends past a number. So such a reader cannot follow flume's places without reading flume's store as a copy of its own.

## What Changes

- `flume launches --after <number> [--drive <drive>]`, answered through flume host, gives each `PlaceLaunched` and `PlaceEnded` that a drive's store holds past the number, in the store's settled order, every writer's. Each comes with its number, its place and its event's facts: the launch's name, kind, repository, branch, base and time, or the end's outcome, commit and time. The answer also gives `last`, the number of the store's last event that the read read, for the reader to save.
- The read records nothing: no event, no hand-over, no position, no document. It is refused naming `--drive` and each drive where it names no drive on a host that serves more than one, and refused saying why where the store cannot be read, as `flume inbox --after` is.
- The drive store seam gains `launches(after)`: the launch and end events of the store's settled order after a number, each with its number. The fake drive store, the LiveStore profile, flume host's socket (a `launches` ask) and the socket's client each give it, and each store that wraps another forwards it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-stores`: flume host gives a reader each launch and end of a drive's store past a number, and records nothing.
- `seam-contracts`: the drive store seam gives its launch and end events after a number, through flume host's socket too.
- `drive-store-profile`: the LiveStore profile reads its launch and end events in its settled order.
- `command-line`: `flume launches` takes `--after` and `--drive`, and answers in its JSON form.

## Impact

- `crates/flume-seams/src/drive.rs`: `DriveStore::launches` and the numbered event that it gives.
- `crates/flume-fakes/src/drive.rs`, `crates/flume/src/profiles/drive/livestore.rs`, `crates/flume/src/served.rs` and `crates/flume/src/resident.rs`: the read, the `launches` ask, and its forwarding.
- `crates/flume-core`: `Engine::launches` and `Answer::Launches`.
- `crates/flume/src/commands`: the `launches` command and its text form.
- `crates/flume-conformance`: a drive store scenario and the engine's scenarios of the read, which prove the fake.
- `site/src/content/docs/reference/commands.md`: `flume launches`.
- flume host's socket protocol stays at 4: an older client asks no `launches`, and reads no answer that changed (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`).
