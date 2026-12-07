# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written. No task runs the repository's whole
checks or a group's, which the verify runs once
(`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`).

## 1. The check

- [x] 1.1 `crates/flume-events/examples/schema-generated/` runs `weir_schema::check` over `schema/` and `src/generated/`, printing that the Rust is what weir writes, or naming each file that differs, is missing or names no version and exiting non-zero; `tests/generated.rs` decides through its `check.rs`. Check: `sluice exec main -- moon run events:lint`.
- [x] 1.2 `events:schema-generated`, tagged `check-fast` and `check-static`, runs the example offline and locked, and passes on the tree as it is. Check: `sluice exec main -- moon run events:schema-generated`.
- [x] 1.3 The test decides through the same check and still names a changed file alone. Check: `sluice exec main -- moon run events:test-files -- --test generated`.

## 2. The layer rule

- [x] 2.1 `check-layers.sh` holds `check-static` on each format, lint, typecheck and schema-generated task and no other, and the gate's statements in `.moon/workspace.yml`, `.config/sluice.toml`, `README.md` and `CLAUDE.md` say so. Check: `sluice exec main -- moon run root:layers`.
- [x] 2.2 The change's deltas validate and archive cleanly. Check: `sluice exec main -- moon run root:changes`.
