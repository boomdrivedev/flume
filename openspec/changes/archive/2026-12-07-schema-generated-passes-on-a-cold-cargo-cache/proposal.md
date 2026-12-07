# events:schema-generated passes on a cold cargo cache

## Why

flume's checks failed on macOS at 884f9d7 (GitHub run 47837420660, job
`fast (macos-latest)`). `events:schema-generated` ran
`cargo run --quiet --offline --locked -p flume-events --example
schema-generated` before any other cargo task had fetched the crates, and
cargo refused: `failed to download codespace v0.1.1 ... attempting to make
an HTTP request, but --offline was specified`. On Ubuntu another cargo
task had fetched them first, so it passed. The task passed or failed by
the order moon picked.

## What Changes

- `events:schema-generated` runs `cargo run --quiet --locked -p
  flume-events --example schema-generated`: cargo fetches the crates
  `Cargo.lock` locks where its cache lacks them, as each other cargo task
  of flume does, and `--locked` still keeps it from writing `Cargo.lock`.
- weir's check still compares in memory: it reaches no network, runs no
  test and writes nothing in the tree, and the gate still runs it.
- No other task, tag or branch policy changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: what reaches no network is the task's check,
  where cargo fetches the locked crates its cache lacks.

## Impact

- `crates/flume-events/moon.yml`: the task `schema-generated`'s command
  and its comment.
