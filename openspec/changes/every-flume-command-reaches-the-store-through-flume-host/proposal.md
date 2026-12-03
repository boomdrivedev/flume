# Proposal

## Why

The person ruled that flume's store is the truth, and that a new pattern starts small. The next change, `a-place-launches-runs-and-ends-from-its-own-events`, has each act commit its own event through flume host, since weir-resident gives a store one leader. That change needs two things first: flume host's store and tasks on weir-resident, and every command that acts reaching flume host before it acts. This change builds those two things and changes nothing that the store holds.

## What Changes

- flume host opens flume's store through weir-resident's skeleton, at weir's revision `4ab932db`, with LiveStore's Rust crates at weir's source and revision. flume's own opening of the store, its leader lock, its client id, its task that owns the store, its wait on a commit and its end all leave flume. The race between the store's lock and LiveStore's databases leaves with them. The store's tables and reads stay.
- flume host builds its runtime and tracks its tasks through weir-resident: one `Tasks`, its core's calls on the bounded blocking pool. A panic in a core call is said, and the task that asked it goes on.
- flume host's lead of the store stays as it is: at its start, after each settle, at each event in flume's state folder, and before it answers a read. No command commits to the store.
- Each command that builds flume's core reaches flume host on its socket first. **BREAKING**: a command that finds no flume host refuses before it acts, naming the socket and the host's service manager, as `flume status` does. A hook refuses the same way, acts on nothing, and still exits 0.
- flume host's socket takes `read`, the one ask that reads flume's store, in place of `store`. `flume store` asks `read`. A client that says its hello and closes is a reach, which flume host says nothing of.
- The events stay the 11 of version 1 on main.
- The tests: units through weir-resident's kit, and end-to-end tests that each serve flume host through the kit, which starts it as one of its children and ends it as that child. The tests' own start of flume host, and their own wait on its socket, leave flume. The plugin's hook script starts flume host before its first command that acts.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-line`: every command that builds the core reaches flume host first, and a hook that finds none acts on nothing; flume host answers `read` in place of `store`, and takes a reach.
- `drive-stores`: flume host opens the store through weir-resident, and reads it for `read`; its lead stays at each change it learns of.
- `drive-store-profile`: the store opens through weir-resident, which keeps its folder, lock, client id and end; the profile's tests run through the kit.

## Impact

- `Cargo.toml`, `Cargo.lock`, `crates/flume/Cargo.toml` and `nix/packages/git-crates.nix`: weir's crates at `4ab932db`, `weir-resident` new, with its `kit` feature for the tests alone, and LiveStore's crates at `afterthought/livestore-contrib` `fc59ceea`. The crates only flume's own opening used leave: `futures`, `getrandom` and `livestore-sync`.
- `crates/flume/src/profiles/drive/livestore.rs` over weir-resident's open store, and `profiles::drive_store`.
- `crates/flume/src/resident.rs`, `crates/flume/src/served.rs` and `crates/flume/src/commands/mod.rs`.
- The tests under `crates/flume/tests/`, and `crates/flume/tests/common/resident.rs`, which keeps only the merge queue's resident; `plugins/claude/tests/hooks.sh`.
- The site's `reference/commands.md` and `reference/state.md`.
- A host whose service manager does not run flume host can no longer act.
