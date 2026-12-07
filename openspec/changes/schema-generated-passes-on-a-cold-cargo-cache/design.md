# Design

## Context

`events:schema-generated` builds and runs the example
`crates/flume-events/examples/schema-generated/`, whose check
(`weir_schema::check`) writes weir's Rust in memory and compares it with
`src/generated/` (`each-stores-events-have-one-schema-and-one-generator`).
It ran with `--offline`, so cargo could only build from crates another
task had already fetched into its cache. On a cold cache, CI's first run
on a runner or a host's first build, it failed whenever moon ran it
before every other cargo task. flume's other cargo tasks, `lint` and
`test` among them, run with no `--offline`, and so do weir's, sluice's,
boom's, timber's and boomdrive's: none of the family's tasks runs cargo
offline or fetches the crates in a task of its own.

## Goals / Non-Goals

**Goals:**

- The task passes on a fresh checkout and a cold cargo cache, on both of
  CI's machines and in a place, whatever order moon runs the tasks in.
- It still runs no test, writes nothing in the tree, and carries
  `check-static`.

**Non-Goals:**

- Fetching the crates inside the gate's sandbox, whose network reaches
  localhost alone: the gate builds from the host's cache as each cargo
  task in it does.

## Decisions

- **No `--offline`, `--locked` kept.** cargo fetches the locked crates
  its cache lacks and builds from its cache with no network otherwise,
  so a warm cache in the gate's sandbox runs as before. `--locked` still
  refuses a build that would write `Cargo.lock`. Each cargo task of flume
  and the family fetches the same way, so the task holds to one rule with
  them.
  - Not a task that runs `cargo fetch --locked`, which `schema-generated`
    would name in `deps`: it adds a task that is no check to the gate and
    to `root:layers`' count, and moon would replay it from its cache by
    `Cargo.lock` alone, fetching nothing where the host's cargo cache is
    cold, unless it ran uncached.

## Risks / Trade-offs

- [A cold cache now reaches crates.io and GitHub] → as each other cargo
  task does; CI's run is wrapped in `try-again.sh`, which retries a
  download GitHub turned away for a moment.
