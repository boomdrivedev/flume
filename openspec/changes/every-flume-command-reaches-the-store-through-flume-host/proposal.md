# Proposal

## Why

The person ruled that flume's store is the truth, and that a new pattern starts small. The next change, `a-place-launches-runs-and-ends-from-its-own-events`, has each act commit its own event. Only flume host may write the store, since weir-resident gives a store one leader. But `flume launch`, `flume settle`, the hooks' acts, `flume drop` and `flume done` each act in a process of their own, and each reads a place. So each process must first commit and read through flume host. This change builds that path and changes nothing that the store holds.

## What Changes

- flume host opens flume's store through weir-resident's skeleton, at weir's revision `434304cb`, with LiveStore's Rust crates at weir's source and revision. flume's own opening of the store, its leader lock, its client id, its task that owns the store, its wait on a commit and its end all leave flume. The race between the store's lock and LiveStore's databases leaves with them. The store's tables and reads stay.
- flume host builds its runtime and tracks its tasks through weir-resident: one `Tasks`, its core's calls on the bounded blocking pool.
- The drive store seam reads one place, and commits a place's events at the base that its caller read. flume host commits only where the store still holds that base, so two processes never commit one fact twice.
- flume host's socket takes two new asks: `read`, which gives the store or one place of it, and `commit`, which commits a place's events at a base. The `store` ask goes, and `flume store` asks `read`.
- Each command that builds flume's core reaches flume host first, through the drive store seam's new profile over flume host's socket. **BREAKING**: a command that finds no flume host refuses before it acts, naming the socket and the host's service manager, as `flume status` does. A hook refuses the same way, acts on nothing, and still exits 0.
- Each write of a place's held state commits the events of what differs for that place, made as today by the events between what the store holds and what the held state holds. The command commits them through flume host. flume host commits its own acts' events in its own process. flume host no longer brings the store into line with the held state on its own: not at its start, not after a settle and not at a file event.
- A commit that flume host refuses after a write is said, naming the place, and the place's next write commits what differs.
- The events stay the 11 of version 1 on main.
- The tests: units through weir-resident's kit, and end-to-end tests that each serve flume host through the kit. The tests' own start of flume host, and their own wait on its socket, leave flume.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-stores`: each command reaches the store through flume host's socket, and refuses where no flume host answers; each write commits its place's events at the base it read; flume host no longer brings the store into line on its own.
- `drive-store-profile`: the store opens through weir-resident, which keeps its folder, lock, client id and end; the profile reads one place and commits at a base; its tests run through the kit.
- `seam-contracts`: the drive store reads one place and commits a place's events at a base, answering moved where the store no longer holds it.
- `command-line`: every command that builds the core reaches flume host first; `flume store` asks `read`; flume host answers `read` and `commit`, opens its store before its socket, and is refused where the store does not open.
- `place-status`: a launched place is in the fake drive store as its launch's writes committed it.

## Impact

- `Cargo.toml`, `Cargo.lock`, the crates' manifests and `nix/packages/git-crates.nix`: weir's crates at `434304cb`, `weir-resident` new, with its `kit` feature for the tests alone, and LiveStore's crates at `afterthought/livestore-contrib` `fc59ceea`.
- `crates/flume-seams/src/drive.rs`, `crates/flume-fakes/src/drive.rs` and `crates/flume-conformance/src/seams/drive.rs`: the seam's read of one place, and its commit at a base.
- `crates/flume-core`: the engine holds a drive store and commits each write's events; `keep_drive` and `Kept` leave.
- `crates/flume/src/profiles/drive/livestore.rs` over weir-resident's open store; a new `crates/flume/src/profiles/drive/host.rs`, the profile over flume host's socket; `crates/flume/src/served.rs`, `crates/flume/src/resident.rs`, `crates/flume/src/profiles.rs` and `crates/flume/src/commands/mod.rs`.
- The tests under `crates/flume/tests/`, and `crates/flume/tests/common/resident.rs`, which keeps only the merge queue's resident.
- The site's `reference/commands.md` and `reference/state.md`.
- A host whose service manager does not run flume host can no longer act.
