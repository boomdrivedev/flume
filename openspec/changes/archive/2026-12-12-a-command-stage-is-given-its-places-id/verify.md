# Verify

The verify stage's report on `change/a-command-stage-is-given-its-places-id` at `6d8bdc57d`, cut from `bolt/a-step-knows-its-piece`.

**Outcome: the whole checks pass and the work holds.** The change is archived.

## The whole checks

`sluice exec bolt/a-step-knows-its-piece`, run once, ran the gate's checks that the worktree's changes since `c7d7a0e` affect, the tasks tagged `check-static` (`.config/sluice.toml`):

| task | outcome |
|---|---|
| `conformance:format` | passed |
| `conformance:lint` | passed |
| `core:format` | passed |
| `core:lint` | passed |
| `flume:format` | passed |
| `flume:lint` | passed |
| `nix:typecheck` | passed |
| `root:format` | passed |

`passed: 8 tasks`, exit 0, results recorded under their keys for `6d8bdc5`.

## OpenSpec

- `openspec instructions apply --change a-command-stage-is-given-its-places-id --json`: state `all_done`, 4 of 4 tasks complete.
- `openspec validate a-command-stage-is-given-its-places-id --strict`: `Change 'a-command-stage-is-given-its-places-id' is valid`.

## The specs against the work

The gate runs no test, so the two tests that hold the delta's scenarios ran once through sluice, as tasks 1.1 and 2.1 name them:

- `cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`: ok.
- `cargo test -p flume --test commands the_launcher_becomes_the_command_once_its_start_matches`: ok.

### Requirement: A command's run is given its place's id

Met. `claim_run` (`crates/flume-core/src/start.rs`) reads the place's id with `crate::drive::store_id` from the held trace inside the write that claims the run, and gives `start_record` `FLUME_PLACE_ID` as the run's one resolved variable, so the record holds its digest beside those of `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`. `RunClaim` carries the id to `open_run`, which gives the run's environment `FLUME_PLACE_ID` beside the other four. `PLACE_ID_VARIABLE` is in `start_record.rs` and exported from `lib.rs`.

- **Scenario "The run's place id"**: held by the conformance scenario `the_runs_place_id` (cites 161, 223). It checks that the fake terminal's run of `main.move#1/1` has `FLUME_PLACE_ID` equal to status's `store_id`, that the stage's `StageStarted` names that id as its place, and that the record holds the variable's digest and no value. `the_runs_start` checks the four variable names the record holds.

### Requirement: The command reads its place's id

Met. The launcher (`crates/flume-core/src/command.rs`, `launched`) compares each variable the record names. A variable that is missing (`is_none_or`) or has another digest is named in `differed` by name only, and the launcher runs nothing. It removes only `FLUME_AGENT` and `FLUME_SECRET` before it becomes the command. The launcher's doc in `crates/flume/src/commands/mod.rs` names `FLUME_PLACE_ID`.

- **Scenario "The command's environment"**: held by `the_launcher_becomes_the_command_once_its_start_matches`. The program's environment file gives `FLUME_PLACE_ID=<store_id>` as `flume status --json` gives it, and has no `FLUME_AGENT` or `FLUME_SECRET`.
- **Scenario "Another place's id"**: held by the same test. Place `c`'s environment file gets the matched place's id. Then the program does not run, the kept code is non-zero, and `launched.json` reads `matched: false` and `differed: ["FLUME_PLACE_ID"]`, with neither id in it.

### Site

`site/src/content/docs/guides/kinds.mdx` ("Its run") says the command reads `FLUME_PLACE_ID` beside `FLUME_PLACE` and `FLUME_STAGE`, and that it is the place's `store_id`. It names a planning run's proposal as one output that names its run by that id, and says that a run whose id differs from its start's record began otherwise.

### Boom

As design 4 says, the decision is proposed to Boom as `a-command-stage-is-given-its-places-id` (version `e547d92f713f`, proposed, binding flume). It is still waiting for a person to accept it.

## Observations

These do not block the change:

- Two comment lines that the change added are longer than 100 columns: `start.rs`'s `claim_run` doc ("…marks the start a command's. A stream whose multiplexer…") and a comment in `crates/flume/tests/commands.rs` ("…(command-stages' "The command's environment"), and exits 3…"). rustfmt does not wrap comments, and the format and lint checks pass.
