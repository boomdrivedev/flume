# Design

## Context

weir's generator is the Rust crate `weir-schema`. flume takes it as a
dev-dependency of flume-events at the revision of its other weir crates,
so neither the gate nor CI needs a `weir` binary or Node. Its
`check(schema, outputs)` writes the Rust in memory and compares it with a
folder, writing nothing, and gives each file that differs, is missing or
names no version. The gate runs the tasks tagged `check-static` in
sluice's sandbox, whose network reaches localhost alone; until now those
were the tasks named `format`, `lint` and `typecheck`, which
`check-layers.sh` enforces by name. The cloud's `schema-generated` runs
the same check through the `weir` its devenv pins, over its TypeScript.

## Goals / Non-Goals

**Goals:**

- The gate fails where `src/generated/` is not what weir writes from
  the schema now, naming each file.
- One decision of freshness, which the task and the test share.
- No test in any gate.

**Non-Goals:**

- flume-host-socket's generated Rust, which its own test holds in the
  same way.
- The cloud's schema checks.

## Decisions

- **An example program, run by `cargo run`.** The task is
  `cargo run --quiet --offline --locked -p flume-events --example
  schema-generated`. An example takes the crate's dev-dependencies, so
  `weir-schema` stays out of the library's build. `--offline` keeps it
  off the network and `--locked` keeps it from writing `Cargo.lock`.
  An example is no `bin` target, so `root:targets` counts no new binary.
  - Not a `weir` binary in `devenv.nix`: it adds a tool to pin and
    build in every shell, and a second pin of weir beside `Cargo.lock`'s,
    so the task and the test could decide differently.
  - Not a build script: it would run the check in every build of
    flume-events and fail `lint` and every downstream build, not a task
    of its own.
  - Not the test in the gate: the gate runs no test.
- **The name `schema-generated`.** It is the cloud's name for the same
  check over its TypeScript, so one name says one check across the
  family. `check-layers.sh` admits it by name beside `format`, `lint`
  and `typecheck`, which keeps the rule mechanical.
- **The test takes the check by its path.** `tests/generated.rs`
  includes `examples/schema-generated/check.rs` with `#[path]`, keeping
  its case that a copy with one byte changed is named by that file
  alone, which proves what the task reports.

## Risks / Trade-offs

- The gate's cargo now compiles one program, flume-events and
  `weir-schema` in the dev profile, where before it compiled clippy's
  checks alone. It runs only where a candidate affects `events`, and a
  run whose inputs passed replays.
