# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The run is given its place's id

- [x] 1.1 `crates/flume-core/src/start_record.rs` names `PLACE_ID_VARIABLE`, `FLUME_PLACE_ID`, beside `PLACE_VARIABLE`, and `lib.rs` gives it with the others. `claim_run` in `start.rs` reads the place's id with `crate::drive::store_id` from the held trace, inside the write that claims the run. It gives `start_record` that variable as the run's one resolved variable, so the record holds its digest beside those of `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE` (design 1, 2). `RunClaim` carries the id to `open_run`, which gives the run's environment `FLUME_PLACE_ID` beside the other four. The docs of `claim_run`, `open_run` and `RunClaim` name it. In `crates/flume-conformance/src/engine/command_stages.rs`, `the_runs_start` expects the record's variables `FLUME_AGENT`, `FLUME_PLACE`, `FLUME_PLACE_ID` and `FLUME_STAGE`, and `one_run_no_agent` expects the run's environment to hold `FLUME_PLACE_ID` among its five. A new scenario, "command stages: the run of main.move#1/1 is given FLUME_PLACE_ID, the place's store_id as status gives it and its StageStarted names as its place, and its start's record holds the variable's digest", cites 161 and 223. It holds `command-stages`' scenario "The run's place id". Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 2. The command reads it

- [x] 2.1 The end-to-end test `the_launcher_becomes_the_command_once_its_start_matches` in `crates/flume/tests/commands.rs` holds `command-stages`' "The command's environment" and "Another place's id" (design 3):
  - In its matched place, the program's environment gives `FLUME_PLACE_ID` the place's `store_id` as `flume status --json` gives it.
  - A further place's run has its environment file give `FLUME_PLACE_ID` another id. Its printed line runs no program, and its launcher exits non-zero. Its word in `launched.json` reads not matched, `differed` is `["FLUME_PLACE_ID"]`, and the word holds neither id.

  The launcher's doc in `crates/flume/src/commands/mod.rs` says the command keeps `FLUME_PLACE_ID` with `FLUME_PLACE` and `FLUME_STAGE`. Check: `devenv shell -- cargo test -p flume --test commands the_launcher_becomes_the_command_once_its_start_matches`.
- [x] 2.2 The kinds guide's "Its run", in `site/src/content/docs/guides/kinds.mdx`, says the command reads `FLUME_PLACE_ID`, the place's id as status gives it as `store_id`, beside `FLUME_PLACE` and `FLUME_STAGE`. It says a planning run's proposal is one output that names its run by that id, and that a run whose id differs from its start's record began otherwise. Check: `sluice exec <base> -- moon run site:build`.
- [x] 2.3 The change's delta archives cleanly into the specs as the place's head holds them. Check: `sluice exec <base> -- moon run root:changes`.
