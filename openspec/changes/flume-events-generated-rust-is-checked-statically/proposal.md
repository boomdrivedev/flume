# flume-events' generated Rust is checked statically

## Why

flume's gate does not check that flume-events' generated Rust,
`crates/flume-events/src/generated/`, is what weir's generator writes
from the schema. The one check of it is the test
`the_generated_rust_is_what_weir_writes`, under `events:test`, which
carries `check-fast` alone. Every branch requires `#check-static` alone
and runs no test (the user, 2026-12-03), so an edit by hand to a
generated file, or a schema changed without its Rust, can land. The
claim `each-stores-events-have-one-schema-and-one-generator` says the
gate fails where what is generated differs. This is flume's part of
finding 13 of the design review
`boomdrivedev/boomdrive-cloud:design/research/2026-12-07-flume-store-pattern-review.html`;
the cloud's `schema-generated` and `schema-policy` are its other part.

## What Changes

- **A static task.** `events:schema-generated` builds and runs the
  example `crates/flume-events/examples/schema-generated/`, which runs
  `weir_schema::check` over the schema and `src/generated/` and fails
  naming each file that differs, is missing or names no version. weir
  writes the Rust in memory and compares, so the task runs no test,
  writes nothing in the tree and needs no network. It carries
  `check-static` beside `check-fast`.
- **One check.** The example's `check.rs` is the one decision of
  freshness. `tests/generated.rs` takes it by its path and decides
  through it, so the task and the test cannot disagree.
- **The layer rule admits it.** `root:layers` holds `check-static` on
  each format, lint, typecheck and schema-generated task and no other.
  Each runs no test, so the rule that a gate runs no test stands. The
  gate's cargo builds no program but the one `events:schema-generated`
  runs.
- No branch's policy changes: each still requires `#check-static`
  alone.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: the tasks that carry `check-static`, and what cargo builds
  in a gate.
- `drive-store-schema`: the generated Rust is held by the static task,
  through the check the test also runs.

## Impact

- `crates/flume-events`: the example `schema-generated`, the task
  `schema-generated` in `moon.yml`, and `tests/generated.rs` calling
  the example's check.
- `check-layers.sh` and `root:layers`' comment; the statements of the
  gate in `.moon/workspace.yml`, `.config/sluice.toml`, `README.md` and
  `CLAUDE.md`.
- No dependency changes: `weir-schema` stays a dev-dependency of
  flume-events at the revision of flume's other weir crates.
