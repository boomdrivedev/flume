## MODIFIED Requirements

### Requirement: Three layers, the gate and CI

The checks SHALL be tagged `check-fast`, `check-tools` or `check-live`,
and each format, lint, typecheck and schema-generated task
`check-static` beside its layer's tag. `.config/sluice.toml` SHALL
require `#check-static` alone of every branch, under the sandboxed
executor, so no test and no nix or site build runs in a gate, and cargo
builds no program there but the one `events:schema-generated` runs. CI
SHALL run `:#check-fast` on Linux and macOS in the devenv shell
(core.21, core.22).

#### Scenario: The layers each task is in

- **WHEN** `root:layers` reads every project's tasks
- **THEN** every task carries exactly one of the three layer tags, or none with a comment saying why the gate cannot run it
- **AND** each task named `format`, `lint`, `typecheck` or `schema-generated` carries `check-static` beside a layer tag, and no other task carries it

#### Scenario: flume's policy

- **WHEN** `root:layers` reads `.config/sluice.toml`
- **THEN** `[branches."bolt/*"]` and `[branches.main]` each require `#check-static` and nothing else
