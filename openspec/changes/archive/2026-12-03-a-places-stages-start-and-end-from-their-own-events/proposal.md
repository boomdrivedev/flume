# Proposal

## Why

The person ruled that flume's store is the truth, and that each event holds only its own facts. They approved four events for a place's simplest path, in two changes. The first change landed: a place's launch and its end are facts of the store alone, each committed by the act that makes it. A stage's starts and ends are still copied into the store by flume host's lead, which compares the held document with the store. This change makes them facts of the store, committed by the acts that make them, as the person chose on 2026-12-03.

## What Changes

- A new event, `StageStarted`, holds a stage's run: `run_id`, `place`, `lease`, `stage`, `run` and `started_at`. `run_id` is a UUID version 7, which the start makes before flume opens the run's agent. `run` is the run's number within its stage, as `flume status` shows it.
- A new event, `StageEnded`, holds an end of a run: `run_id`, `lease`, `end`, `outcome` and `ended_at`. `end` is the end's number within its run, since a run ends more than once where its agent stops short and is answered. `outcome` is `delivered`, `ended-short`, `finished`, `lost` or `never-begun`.
- **BREAKING**: `PlaceLaunched`'s `at` becomes `launched_at`. `PlaceEnded`'s `word` becomes `outcome`, and its `at` becomes `ended_at`. Version 1 changes in place, since nothing reads it yet. The store's facts of a place take the same names.
- **BREAKING**: `StageChanged` and `EndRecorded` leave version 1, with their tables and their arms of the fold. The store holds each stage's runs and each run's ends, and no stage's state.
- A start commits `StageStarted` before flume opens its agent. Where the store refuses, flume opens nothing and writes nothing.
- The write that records a run's end commits `StageEnded` first. Where the store refuses, flume writes nothing, and the next settle reads the end again.
- The store's guard holds each run and each end to its turn. A repeat of a run or of an end commits nothing, whatever its `run_id`. A run or an end that is not one past the last is refused, and so is an end of a run that the store does not hold. So two processes that read one end at once commit it once.
- **BREAKING**: a place's held document no longer holds a stage's count of starts, or the outcome and time of a run's end. Each read joins them from the store.
- flume host's lead makes only a place's questions and their answers.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: version 1 holds `StageStarted` and `StageEnded`, and no longer `StageChanged` or `EndRecorded`; `PlaceLaunched` and `PlaceEnded` take the new names.
- `drive-stores`: a start commits its run, and the write of an end commits it; the guard holds each run and each end to its turn; the lead makes only questions; status and the store agree on each stage's runs and ends.
- `drive-store-profile`: the tables hold each stage's runs and each run's ends; the profile's commit finds the place of each run it ends.
- `held-state`: the document keeps no stage's count of starts and no outcome or time of a run's end, and a read joins them from the store; a launch's time is its event's `launched_at`.
- `seam-contracts`: the drive store's types and its scenarios hold a place's runs and their ends.
- `seam-fakes`: the fake drive store's schema check is shown on `StageStarted`.

## Impact

- `crates/flume-events/schema/v1/`: `StageStarted` and `StageEnded` added; `StageChanged` and `EndRecorded` removed; `PlaceLaunched` and `PlaceEnded` renamed; `shared.schema.json` gains `run_id` and `outcome` and loses `stage_state`. The generated Rust, `event.rs`, `schema.rs`, `places.rs` and the crate's tests with them.
- `crates/flume-core/`: `drive.rs`, `held.rs`, `start.rs`, `joined.rs`, and its tests. A new dependency on `uuid` for the run's id.
- `crates/flume-seams/src/held.rs` (the document's form) and `src/drive.rs` (the re-exported facts).
- `crates/flume-fakes/src/drive.rs`, `crates/flume-conformance/` (the drive store scenarios, `World::seed`, `facts_of_status`), and `crates/flume/` (`profiles/drive/livestore.rs`, `resident.rs`, `served.rs`, the tests that put a document).
- The site's `reference/state.md`.
- Each live place on a host needs its runs and their ends committed once, by hand, before flume reads it again.
