## MODIFIED Requirements

### Requirement: Three layers, the gate and CI

The checks SHALL be tagged `check-fast`, `check-tools` or `check-live`,
and each format, lint, typecheck, schema-generated and calls task
`check-static` beside its layer's tag. `.config/sluice.toml` SHALL
require `#check-static` alone of every branch, under the sandboxed
executor, so the one test a gate runs is the count of the calls to a
remote. CI SHALL run `:#check-fast` on Linux and macOS in the devenv
shell (`a-host-fetches-only-for-an-act-even-under-load`; core.21,
core.22).

#### Scenario: The layers each task is in

- **WHEN** `root:layers` reads every project's tasks
- **THEN** every task carries exactly one of the three layer tags, or none with a comment saying why the gate cannot run it
- **AND** each task named `format`, `lint`, `typecheck`, `schema-generated` or `calls` carries `check-static` beside a layer tag, and no other task carries it

#### Scenario: flume's policy

- **WHEN** `root:layers` reads `.config/sluice.toml`
- **THEN** `[branches."bolt/*"]` and `[branches.main]` each require `#check-static` and nothing else

## ADDED Requirements

### Requirement: The gate counts the calls to a remote

The tasks `conformance:calls` and `flume:calls` SHALL run the count of
the calls to a remote under load, over the fakes on the fake host's
clock and over real git with an `origin` that counts each
`upload-pack`, each in `target/calls`, each tagged `check-static`
beside `check-fast` (`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The counts in the gate

- **WHEN** `moon run :#check-static` runs
- **THEN** it runs `conformance:calls` and `flume:calls`, and each passes with a count of 0
