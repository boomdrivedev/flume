# Proposal

## Why

A planning run's proposal opens to the planning run that made it (`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources`). The planning run is a flume place, and its code stage is a command stage, which writes the proposal. A command's words hold only the path of the launch's parameters, and the launcher cannot know the place's id before the launch, so today the proposal names no planning run (`a-planning-run-takes-booms-part-of-its-brief-from-its-launch`). flume knows the place's id when the run starts: it is the id of the place's trace, the id that flume's store and status give the place (`a-place-is-named-in-flumes-store-by-its-trace`).

## What Changes

- **A command's run is given its place's id.** flume gives each command stage's run `FLUME_PLACE_ID`, the place's id in flume's store, in the run's environment, beside `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`.
- **The run's record holds the id's digest.** The start's record of a command's run holds the digest of `FLUME_PLACE_ID`, so flume's launcher compares it as it compares the others, and a run that began with another id, or with none, began otherwise and runs nothing.
- **The command reads it.** flume's launcher keeps `FLUME_PLACE_ID` in the environment of the command it becomes, as it keeps `FLUME_PLACE` and `FLUME_STAGE`, and removes only `FLUME_AGENT` and `FLUME_SECRET`.
- A command's words, its parameters and an agent's start are unchanged: `{{params}}` stays the one part a command's words take.

## Capabilities

### New Capabilities

### Modified Capabilities

- `command-stages`: a requirement that a command's run is given its place's id in `FLUME_PLACE_ID`, its start's record holds the id's digest, and the command it runs reads it.

## Impact

- `crates/flume-core/src/start.rs` (`claim_run`, `open_run`) and `crates/flume-core/src/start_record.rs`: the variable and its digest.
- `crates/flume/src/commands/mod.rs`: the launcher's doc names the variable it keeps.
- `crates/flume-conformance/src/engine/command_stages.rs`: the run's start and its environment.
- `crates/flume/tests/commands.rs`: the command reads its place's id through the binary.
- `site/src/content/docs/guides/kinds.mdx`: the command stage's section names the variable.
- No seam, no profile, no event, no held field and no JSON form changes.
