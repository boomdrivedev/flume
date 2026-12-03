# Proposal

## Why

The person ruled that flume's store is the truth: an append-only log, from which each place is a state machine. Each event holds only its own facts, and nothing is made by comparing copies of state. Today flume host makes every event of a place by comparing its held document with the store. The person approved four events for a place's simplest path, PlaceLaunched, StageStarted, StageEnded and PlaceEnded, in two changes. This change is the first, and covers a place's launch and its end. The second change adds StageStarted and StageEnded once this one lands.

## What Changes

- flume host's socket takes a `commit` ask. flume host commits the events that a client gives through its open store, and answers how many it took. A guard in the store's commit holds each event against the store's places: a repeat of a fact that the store holds commits nothing, and a fact that contradicts one is refused.
- The `read` ask takes a place. With a place, flume host answers that place's facts from the store's tables, and runs no lead first.
- Every process reaches flume's store through one drive. A command reaches it over flume host's socket, and flume host through its open store. The core takes that drive.
- `PlaceLaunched` holds only the launch's facts: `place`, `lease`, `name`, `kind` (the kind's identity as its source spells it), `repository`, `branch`, `base` and `at`. **BREAKING**: version 1 is not yet spoken, so its fields change in place.
- A new event, `PlaceEnded`, holds the work's end: `place`, `lease`, `word` (`landed`, `dropped`, `done` or `refused`), `commit` (the landed commit, or null) and `at`.
- `PlacePhaseChanged` and `PlaceRemoved` leave version 1, its fold and the store's tables. The store keeps a place after its document goes.
- Each act that makes one of these facts commits its event. A launch commits `PlaceLaunched` before it writes the place's first document and before it makes the worktree. A launch that cannot make its worktree, or finds the place already stands, commits `PlaceEnded` `refused`. A drop or a done commits its end before flume ends the agent. A landing, and a role's run that is done, commit their end when flume reads it. Where the store refuses the commit, flume does nothing more for that act.
- **BREAKING**: a place's held document no longer holds its name, branch, base, repository, the spelling of its kind's identity, its launch time, why its work is over, or its landed commit. flume reads those from the store's tables and joins them with the document at each read. A document whose place the store does not hold reads as no place.
- flume host's lead no longer makes `PlaceLaunched`, a phase or a removal. It brings each place's stages, questions and ends into line as now, and only for a place that the store holds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-stores`: each act commits its launch or its end; a guard keeps a repeat from committing twice; the lead makes only a place's stages, questions and ends; status and the store agree on the new facts.
- `drive-store-schema`: version 1 holds `PlaceEnded` and the reshaped `PlaceLaunched`, and no longer `PlacePhaseChanged` or `PlaceRemoved`.
- `drive-store-profile`: the tables hold a place's launch and end; the profile's commit applies the guard; a read of one place.
- `held-state`: the document keeps no launch's or end's fact, and a read joins them from the store; a launch's time is its event's.
- `command-line`: flume host answers a `commit` ask, and a `read` ask that names a place.

## Impact

- `crates/flume-events/schema/v1/`: `PlaceLaunched` reshaped, `PlaceEnded` added, `PlacePhaseChanged` and `PlaceRemoved` removed, `shared.schema.json`'s `over` replaced. The generated Rust, `event.rs`, `schema.rs` and `places.rs` with them.
- `crates/flume-seams/src/drive.rs` (a read of one place) and `crates/flume-seams/src/held.rs` (the document's form).
- `crates/flume-core/src/drive.rs`, `lib.rs`, `held.rs`, `launch.rs`, `acts.rs`, `submit.rs`, `settle.rs`, `chart.rs`, and a new `joined.rs`.
- `crates/flume/src/served.rs`, `resident.rs`, `profiles.rs`, `profiles/drive/livestore.rs` and `profiles/store/state_dir/mod.rs`.
- `crates/flume-fakes/src/drive.rs`, the conformance suite's drive store scenarios and the engine's, and every caller of `Engine::new`.
- The site's `reference/state.md` and `reference/commands.md`.
- A live place on a host needs its launch, and its end where its work is over, committed by hand once, before flume reads it again.
