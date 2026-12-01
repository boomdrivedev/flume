# Proposal

## Why

Each tool keeps its own store for each drive (`each-tool-keeps-its-own-store-for-each-drive`), and the cloud learns flume's status from flume's store (`the-cloud-learns-flumes-status-from-flumes-store`). flume keeps no store yet. Its places live only in its held state, so nothing can sync them, and the cloud's pin of flume's schema (C3) and flume's lease (F4) have nothing to rest on. This is F1 of boomdrive-cloud's wave 1, the cloud's walking skeleton. weir's generator (W1) has landed, so flume can now write its schema and the Rust that weir generates from it.

## What Changes

- flume gains its store's schema: closed JSON Schema in weir's form, one folder for each version, in a new crate `flume-events`. Version 1 holds a place, its stages, its questions and their answers, a place's end, a launch's offer and lease, and a live control. Each event names the one permission that it needs.
- `weir schema gen`, from weir's main, writes the Rust of each event. The crate commits the schema and the Rust, and a test of its own holds them alike through `weir_schema::check`.
- A new seam, the drive store, holds flume's store for a drive: it commits events and gives back the places that they make. Its profile is LiveStore's Rust client, with no sync backend. Its fake holds each event to its version's JSON Schema.
- flume host leads the store of each drive that its host serves. A host that is not attached serves one drive, its own, named `local`, as sluice's S1 has it, so flume's store is `flume_local` beside sluice's `sluice_local`. After each change that it learns of, flume host commits the events that bring the store into line with the held state. The held state stays as it is, and flume reads its places from it as it does today.
- Status gives each place's id in flume's store. `flume store` asks flume host for the store's places, so a person and a test can hold the store against `flume status`.
- flume moves to Rust 1.99.1, which LiveStore's Rust client needs, and takes weir's crates at a revision of weir's main that holds `weir-schema`.
- Nothing syncs. The store has no backend until W3 and F3 give it one, and no release of flume offers its schema to the cloud until then.

## Capabilities

### New Capabilities

- `drive-store-schema`: flume's store's schema: its folder, the events of each version with their fields and permissions, and the Rust that weir writes from it, held alike by a test.
- `drive-stores`: flume host leads flume's store for each drive that its host serves: which drive a place goes to, what the store holds of each place, when flume host brings it into line with the held state, and how it agrees with status.
- `drive-store-profile`: the drive store seam through LiveStore's Rust client: the store's folder, its tables, its one leader, and no backend.

### Modified Capabilities

- `seam-contracts`: a ninth seam, the drive store, with its operations and the types it passes.
- `seam-fakes`: a fake drive store, which holds each event to its version's JSON Schema.
- `place-status`: status gives each place's id in flume's store.
- `command-line`: `flume store` asks flume host for the places of flume's store.

## Impact

- New crate `crates/flume-events` (the moon project `events`), with the schema under `schema/` and the generated Rust under `src/generated/`.
- `crates/flume-seams`: the drive store seam and its types. `crates/flume-core`: what a place gives the store, the events between two readings, and the reading of status for the store. `crates/flume-fakes`: the fake drive store. `crates/flume-conformance`: the drive store's scenarios.
- `crates/flume`: the LiveStore profile, flume host's lead of the store, the socket's `store` ask, and the `store` command.
- Dependencies: LiveStore's Rust crates (`livestore`, `livestore-sync`, `livestore-schema`) from livestore-contrib at revision `a5346d4a`, the one that weir's tests build against. `weir-schema` and the four weir crates at one revision of weir's main. `jsonschema` for the fake's check.
- `.prototools` and `rust-toolchain.toml` move to Rust 1.99.1. `nix/packages/git-crates.nix` gains each new git crate. `treefmt.nix` leaves the generated Rust to no formatter.
- The cloud's C3 pins this schema, and C3 adds the permissions that it names to the cloud's definition. F4 takes the lease through these events.
