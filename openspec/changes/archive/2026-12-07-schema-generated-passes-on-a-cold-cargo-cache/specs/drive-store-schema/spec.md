## MODIFIED Requirements

### Requirement: The Rust is what weir's generator writes from the schema

`crates/flume-events/src/generated/` SHALL hold the Rust that `weir schema gen` writes from the schema, byte for byte, at the revision of weir that flume's other weir crates take. The task `events:schema-generated`, tagged `check-static`, SHALL fail, naming each file, where a file differs, is missing, or names no version, its check reaching no network, running no test and writing nothing; the test SHALL decide through its check (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: Alike

- **WHEN** `events:schema-generated` runs `weir_schema::check` with the schema and the Rust folder, and the test `the_generated_rust_is_what_weir_writes` runs the same check
- **THEN** each finds no difference, and the task passes

#### Scenario: A file changed by hand

- **WHEN** one byte of `src/generated/v1.rs` differs from what weir writes
- **THEN** the check names `v1.rs` alone, so `events:schema-generated` fails naming it, and the test fails

#### Scenario: The check in the gate's sandbox

- **WHEN** `events:schema-generated` runs under `sluice exec`, in the gate's sandbox, whose network reaches localhost alone
- **THEN** it reports that `src/generated/` is what weir writes from the schema, runs no test, and leaves the tree as it was
