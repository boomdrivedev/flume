# Tasks

## 1. Version 2 of the store's schema

- [x] 1.1 `crates/flume-events/schema/v2/` holds `StageEnded.schema.json` and `shared.schema.json` (design 10). `StageEnded` names `x-permission` `boomdrive.host.report`, is closed, and requires exactly `run_id`, `lease`, `end`, `outcome` and `ended_at`, as version 1's does. Its examples include one whose outcome is `failed`. The shared file gives `run_id`, `lease`, the time and `outcome`, which is version 1's five words and `failed`. Each description says what it holds in the family's words. `schema/v1/` is unchanged. The new test `version_two_holds_a_failed_runs_end` in `crates/flume-events/tests/examples.rs` holds the scenario "A failed run's end" of `drive-store-schema`. Check: `devenv shell -- cargo test -p flume-events --test examples version_two_holds_a_failed_runs_end`.
- [x] 1.2 `crates/flume-events/src/generated/` holds `mod.rs`, `v1.rs` and `v2.rs` as `weir schema gen crates/flume-events/schema --rust crates/flume-events/src/generated` writes them. Run the `weir` that `cargo install --locked --git https://github.com/boomdrivedev/weir --rev 4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3 weir --root <a folder of the place's scratch>` builds. `src/lib.rs` gives `flume_events::v2` beside `v1`. The test `the_generated_rust_is_what_weir_writes` holds the scenario "weir reads the schema" with both versions. Check: `devenv shell -- cargo test -p flume-events --test generated the_generated_rust_is_what_weir_writes`.
- [x] 1.3 `Event` gains `V2StageEnded(v2::StageEnded)`. The test `each_event_reads_back_from_its_name_and_its_json` holds the scenario "An event round trips by its name": `v2.StageEnded` reads back, and `v1.PlaceMoved` and `v2.PlaceLaunched` are refused, each named. The test `each_example_reads_through_its_type_and_its_schema` reads every version's folder. Check: `devenv shell -- cargo test -p flume-events --test events each_event_reads_back_from_its_name_and_its_json` and `devenv shell -- cargo test -p flume-events --test examples each_example_reads_through_its_type_and_its_schema`.
- [x] 1.4 The fold of a place's events in `crates/flume-events/src/places.rs` reads a run's end of either version. `RunEndFacts.outcome` takes `failed` beside version 1's five, and `run_ended_event` builds `v2.StageEnded` for `failed` and `v1.StageEnded` for every other outcome. The new test `a_failed_runs_end_of_version_two_is_folded` in `tests/places.rs` folds a run's `v1.StageStarted` and its `v2.StageEnded` `failed` into one run with one end, `failed`. Check: `devenv shell -- cargo test -p flume-events --test places a_failed_runs_end_of_version_two_is_folded`.

## 2. The seams

- [x] 2.1 `crates/flume-seams` gains the types of design 2 to 7, each new field left out of JSON while empty:
  - `ChartStage.command`, a `StageCommand` holding a `CommandProgram` (`Repository`, `Host` or `Named`) and its arguments;
  - `ChartSession.command`, the run's words;
  - `Launch.params` and `PlaceRecord.params`;
  - `StartHeld.command`;
  - `StageEnd.ran`, a `Ran` holding the exit and the output's path;
  - `StageState::Failed`, whose word is `failed`, which `ends_a_run` takes and whose outcome is `failed`;
  - `Waits::Failed`.

  The unit test `a_held_state_with_a_command_stage` in `round_trip.rs` holds the scenario "Round trips" of `seam-contracts`'s "The types of a command stage". Check: `devenv shell -- cargo test -p flume-seams --lib round_trip::a_held_state_with_a_command_stage`.
- [x] 2.2 The terminal seam gains `run(place, folder, command, identity, at, session) -> Opened`. Its default answers refused, with words saying that the terminal runs no command. Its doc says that `state`, `screen`, `close` and `tidy` reach a run by its identity as they reach an agent (design 9). The unit test `a_terminal_that_keeps_the_seams_default_runs_no_command` holds "A terminal that keeps the seam's default". Check: `devenv shell -- cargo test -p flume-seams --lib a_terminal_that_keeps_the_seams_default_runs_no_command`.
- [x] 2.3 The store seam gains `read_file(place, path) -> Option<String>`, and the host seam gains `launcher() -> String` (design 9). The fake store gives each file that `write_file` wrote or a test put, and logs `read_file <place> <path>`. The fake host names `/host/bin/flume`. The store scenario "a file of a place's folder is read back as written" in `crates/flume-conformance/src/seams/store.rs` holds "A file of the folder read back". The new test `the_fake_store_reads_back_a_file_put_under_a_folder` in `crates/flume-fakes/tests/fakes.rs` holds "A file put by a scenario". Check: `devenv shell -- cargo test -p flume-conformance --test seams the_fake_store_passes_the_store_scenarios` and `devenv shell -- cargo test -p flume-fakes --test fakes the_fake_store_reads_back_a_file_put_under_a_folder`.
- [x] 2.4 The state directory's store profile, `crates/flume/src/profiles/store/state_dir/mod.rs`, implements `read_file` over the place's folder, and gives none for a path outside it. Check: `devenv shell -- cargo test -p flume --test profiles the_store_profile_passes_the_store_scenarios`.
- [x] 2.5 The real host in `crates/flume/src/host/mod.rs` names its launcher, `std::env::current_exe` made absolute. The unit test `the_real_host_names_its_own_executable` holds "The launcher by its path". Check: `devenv shell -- cargo test -p flume --lib the_real_host_names_its_own_executable`.
- [x] 2.6 The fake terminal takes a run as it takes an open, and logs `run <identity> <location>` with no `open`. It keeps the run's command for `ran(identity)`, reads the run's state from the states a test scripts, and refuses a second run under a live identity. The new test `the_fake_terminal_keeps_a_run_and_scripts_its_state` in `crates/flume-fakes/tests/fakes.rs` holds "A run kept and scripted". Check: `devenv shell -- cargo test -p flume-fakes --test fakes the_fake_terminal_keeps_a_run_and_scripts_its_state`.

## 3. A failed end in flume's store

- [x] 3.1 `drive::stage_ended_of` in `crates/flume-core/src/drive.rs` builds `v2.StageEnded` for a `StageState::Failed` end, and `v1.StageEnded` for every other. `record_ends` and `commit_run_ends` take `Failed` as an end of a run (design 10). The fake drive store holds a `v2.StageEnded` to version 2's schema. The new unit test `a_failed_end_is_committed_as_version_two` in `drive::tests` holds that a failed end's event is `v2.StageEnded` with the outcome `failed`, end 1 of its run, and that a delivered end's is `v1.StageEnded`. Check: `devenv shell -- cargo test -p flume-core --lib drive::tests::a_failed_end_is_committed_as_version_two`.
- [x] 3.2 The join in `crates/flume-core/src/joined.rs` reads a store's end `failed` back as `StageState::Failed`. The new unit test `a_failed_end_joins_as_failed` in `joined::tests` holds it. Check: `devenv shell -- cargo test -p flume-core --lib joined::tests::a_failed_end_joins_as_failed`.
- [x] 3.3 The LiveStore profile, `crates/flume/src/profiles/drive/`, commits and reads `v2.StageEnded`, its `stage_ends` table keeping `failed`. The new test `a_failed_runs_end_of_version_two_is_kept` in `crates/flume/tests/profiles/drive_livestore.rs` commits a run, then its `v2.StageEnded` `failed`, and reads the place back with that end, and a repeat commits nothing. Check: `devenv shell -- cargo test -p flume --test profiles a_failed_runs_end_of_version_two_is_kept`.
- [x] 3.4 flume host's commit ask in `crates/flume/src/served.rs` takes events named `v<N>.<Name>` of every version that `Event` holds, and its doc says so. The unit test `a_commit_ask_takes_a_failed_end_of_version_two` holds "A failed run's end of version 2" of `command-line`. Check: `devenv shell -- cargo test -p flume --lib served::tests::a_commit_ask_takes_a_failed_end_of_version_two`.

## 4. The terminals run a command

- [x] 4.1 The printed command's profile implements `run`. It prints `/bin/sh` and the run's script, each word quoted, with the run's environment in its file beside the mark, as for an agent's command, and reads the run's state as unknown. The new test `the_printed_command_prints_a_run` in `crates/flume/tests/profiles/terminal_printed.rs` holds "A run printed". Check: `devenv shell -- cargo test -p flume --test profiles the_printed_command_prints_a_run`.
- [x] 4.2 The herdr profile implements `run`, as design 9 says:
  - It makes the pane as `open` makes it: the place as cwd, the run's environment by `--env`, and the pane shell that sets flume's `PATH`.
  - It waits for the shell's first output as for an agent's start, then runs `herdr pane run <id> <line>`, the line `/bin/sh` and the script's path, each quoted whole.
  - It never calls `agent start`, checks no kind, and records the pane under the run's identity.
  - It reads the run stopped once the pane is gone or its shell is foreground again.

  The unit test `a_runs_line_quotes_each_word` holds "A line the shell reads none of". Check: `devenv shell -- cargo test -p flume --lib a_runs_line_quotes_each_word`.
- [x] 4.3 The tools test `a_command_runs_in_a_herdr_pane` in `crates/flume/tests/profiles/tools/terminal_herdr.rs` holds "A command in a pane" on a herdr server that it starts. Check: `devenv shell -- cargo test -p flume --features tools --test tools a_command_runs_in_a_herdr_pane`.
- [x] 4.4 The Rex profile implements `run`. Its start script runs the run's program and arguments in the place under the run's environment, checking no agent kind, and it reads the block's state as an agent's. The tools test `a_command_runs_in_a_rex_block` in `crates/flume/tests/profiles/tools/terminal_rex.rs` holds "A command in a block". Check: `devenv shell -- cargo test -p flume --features tools --test tools a_command_runs_in_a_rex_block`.
- [x] 4.5 The terminal scenario "a run is read and closed as an agent is" in `crates/flume-conformance/src/seams/terminal.rs` holds "A run read and closed" of `seam-contracts`. It runs a short script under an identity, then runs again under that identity while the first is live, reads the state, and closes the run. A close that the terminal refuses reports no end. Check: `devenv shell -- cargo test -p flume-conformance --test seams the_fake_terminal_passes_the_terminal_scenarios` and `devenv shell -- cargo test -p flume --test profiles the_printed_command_passes_the_terminal_scenarios`.

## 5. The command template and the launch

- [x] 5.1 `crates/flume-core/src/command@1.toml` is the command template of design 1. `atoms.rs` gains `COMMAND`, `FAILED` and `TEMPLATES`, the stage template's text and then the command template's, and its doc names both templates.
  - A launch passes `TEMPLATES` to `read_statechart`, and holds it as `ChartHeld.template`.
  - `chart_runs` takes the `machine` `stage` and the `machine` `command`, and `stage_paths` finds the states of either.
  - The weir kinds profile and the fake kinds read every statechart kind of the templates' text into `Charts.templates`, by its name.

  The profile test `a_held_statechart_reads_back_the_same` holds `kinds-profile`'s "Read back twice" and "The stage template's text alone". Check: `devenv shell -- cargo test -p flume --test profiles a_held_statechart_reads_back_the_same`.
- [x] 5.2 The new file `crates/flume-conformance/src/engine/command_stages.rs`, named in `engine/mod.rs`'s scenarios, holds update@1. update@1 is a kind whose `main.move` runs `bin/move --level {{params}}` by `command`, takes `{ final = "passed" }` to `passed` and `{ final = "failed" }` to `main.fix`, and whose `main.fix` is a stage of one agent delivering commits. The file's scenarios cite 223, 224 and S130 where they build them. The statechart scenarios gain these:
  - "Both templates taken";
  - "A statechart kind launched", whose held state holds both templates;
  - "A place held with the stage template alone".

  Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 5.3 The weir kinds profile reads `params.command` raw, as a list of strings, into `ChartStage.command` (design 2). A word with `/` is found beside the declaration as a prompt's path is: in the base's revision as the repository's path, or beside a launch's file or in a package as the host's absolute path. A word with no `/` is `Named`. A command that is no list of strings, or whose program file is absent, answers could not be read, naming `<path>.params.command`. The module's doc names `command` beside `prompt` as the keys of `params` that weir does not name and the profile reads. The new profile test `a_command_stages_program_is_read_beside_its_declaration` in `crates/flume/tests/profiles/kinds_weir.rs` holds the three scenarios of "A command stage's command read through weir's crate". Check: `devenv shell -- cargo test -p flume --test profiles a_command_stages_program_is_read_beside_its_declaration`.
- [x] 5.4 `chart_stage_runs` in `crates/flume-core/src/launch.rs` judges a command stage as design 2 says, refusing it by name. The command stages' engine scenarios hold "A program outside the declaration's folder", "A part or a parameter a command does not take" and "No command". For `bin/gone`, the fake kinds are scripted to answer could not be read, naming `params.command`. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 5.5 A launch keeps its parameters (design 3):
  - `make_place` writes `Launch.params` to `<folder>/params` through the store's `write_file`, once the place is made and before the held state's first write, and records `PlaceRecord.params`.
  - A launch whose command stage names `{{params}}` and that gives no parameters is refused, naming the stage and the parameters.
  - A refusal after the write leaves no folder.

  The engine scenarios hold `launching`'s "Parameters kept whole", "A kind with no command stage", "A launch refused after its parameters were read" and "No parameters for a command that asks for them". Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 5.6 `flume launch --params-file <file>`, in `LaunchArgs` and `launch_at`, reads the file whole into `Launch.params`. A file that cannot be read, or that is not UTF-8, refuses the launch naming the file, before anything is made. Its help says that flume reads no word of the file. The end-to-end test `a_launch_keeps_its_params_file_whole` in `crates/flume/tests/commands.rs` holds "A parameters file kept whole". Check: `devenv shell -- cargo test -p flume --test commands a_launch_keeps_its_params_file_whole`.
- [x] 5.7 The fake kinds' test `the_fake_kinds_reads_a_held_statechart` in `crates/flume-fakes/tests/fakes.rs` expects the fake's refusal of a templates' text it cannot read in the words that 5.1 gave it, naming "the templates' text" as the weir profile's refusal does. Check: `sluice exec <base> -- cargo test -p flume-fakes --test fakes the_fake_kinds_reads_a_held_statechart`.

## 6. A command's run

- [x] 6.1 A command stage's session is recorded with `ChartSession.command` (design 4):
  - its program made absolute, a repository's joined to the place's location;
  - each `{{params}}` filled with `PlaceRecord.params`;
  - its declared stage delivering `commits`, with no prompt and no agents.

  The engine scenarios hold "A program beside the repository's declaration" and "The run's words": no word, prompt, held document or event committed holds the parameters' text. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 6.2 `claim` in `crates/flume-core/src/start.rs` takes a session with a command on its own path (design 4):
  - no settings resolution, no account and no `must_wait`, and no prompt;
  - the next identity and a fresh secret;
  - a `StartRecord` naming the program, no account and the digests of `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`;
  - `StartHeld.command` set, and `StageStarted` committed before the write.

  The room's `queue` in `room.rs` counts no start marked `command`, and `start_waiting` holds none. The engine scenarios hold "A host whose bound is spent" and "The run's start". Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 6.3 The new `crates/flume-core/src/command.rs`, named in `lib.rs`, holds `run_script`, the pure function of design 5 that writes the script's text from the launcher's path, the run's folder and the words, each single-quoted. Its unit test `the_run_script_quotes_each_word` runs the script's words through `/bin/sh` with a stand-in launcher that prints its arguments. The words hold a space, `'`, `$HOME`, a backtick and `;`, and come back as given. Check: `devenv shell -- cargo test -p flume-core --lib command::tests::the_run_script_quotes_each_word`.
- [x] 6.4 `open` in `start.rs` takes a start marked `command` as design 4 says:
  - it writes the script as the command's one file through `write_files`;
  - it asks the stream's terminal to `run` `/bin/sh` and the script, with the run's environment and no prompt, building nothing through the agent seam;
  - it reads a refused run, or one that never came up, as `Failed`, with the terminal's words.

  The engine scenario holds "One run, no agent". Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 6.5 `Engine::launched(identity, secret, env)` compares the start's record with `env`, as `ack started` compares an agent's, and writes `ran/<identity>/launched.json` through `write_file`. The word holds the time, whether the start matched, and each variable that differed by name alone. `flume ack launched -- <program> [<argument>...]` asks it once it has reached flume host. Where the start matched, it removes `FLUME_AGENT` and `FLUME_SECRET` and becomes the program by `exec`; otherwise it runs nothing and exits 125 (design 5). The end-to-end test `the_launcher_becomes_the_command_once_its_start_matches` holds "The launcher becomes the command" and "A start that differs". Check: `devenv shell -- cargo test -p flume --test commands the_launcher_becomes_the_command_once_its_start_matches`.
- [x] 6.6 `read_run` in `command.rs` steps each session whose start is marked `command`, in place of `deliver` and `read_end` (design 6). It reads `launched.json` and `exit.json` through `read_file`, and the run's state through the terminal that ran it. It reads the run begun, delivered or failed in design 6's order. At an end, it records `StageEnd.ran` and the words, and closes the run. The engine scenarios hold:
  - "A move that commits";
  - "A move that commits nothing";
  - "A run that began otherwise, and one that stopped with no exit";
  - "A terminal that reads nothing";
  - `drive-stores`' "A failed run".

  Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 6.7 `Engine::exited(identity, secret, code)` takes the secret against the start and writes `ran/<identity>/exit.json`, `{"exit": <code>}`. `flume ack exited <code>` asks it, then asks flume host to settle the place, as the plugin's hooks do. One whose secret is not its start's is refused, writing nothing. The end-to-end test `an_exit_is_recorded_and_the_place_settled` holds "An exit recorded". Check: `devenv shell -- cargo test -p flume --test commands an_exit_is_recorded_and_the_place_settled`.
- [x] 6.8 The end-to-end test `the_launcher_becomes_the_command_once_its_start_matches` runs no `ps`, a setuid program that the sandbox of the suites sluice runs refuses. Its program writes its environment, its process id and its parent's, and waits while the test reads the file its parent runs from the process table through `flume::host::process::executable`, as flume reads a process. Through sluice, the test holds "The launcher becomes the command" and "A start that differs". Check: `sluice exec <base> -- cargo test -p flume --test commands the_launcher_becomes_the_command_once_its_start_matches`.

## 7. A command stage's end, its failure and its caller

- [x] 7.1 The tick reads `failed` from a command stage as design 7 says:
  - `stage_ends` reads `passed` from a delivered session.
  - It reads `failed` from a failed session only where the stage's state has a transition reading `{ final = "failed" }` in the statechart read back at that tick, and its `send_backs` are fewer than its bound.
  - A tick that fires `failed` counts it and keeps the failure's words in `ChartHeld.words`.
  - A recorded entry takes the words only where its sessions run agents.

  The engine scenarios hold "The command template's ends" and "The fix starts with the failure", which cites S130. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 7.2 Where a command stage's session is `Failed` and its template region is still `working`, status's `chart_waiting_on` gives `Waits::Failed` on the caller, with the failure's words, from the end's time. The place stalls after five minutes as for any wait. Status gives each command session's `ran`, and its stage's failures taken as `send_backs`. The engine scenarios hold "A move that exits 2", "Past its bound" and "A kind that takes no failure". Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 7.3 A retry and a stop act on a command as design 8 says:
  - A retry naming a command stage's session, or its path through `retry_chart_stage`, ends a run that works with no force, then starts the session's next start.
  - A retry with words is refused, naming the session as a command stage's.
  - `stop` ends a working command's run with no force.

  The engine scenarios hold "A retry with words, then without" and "A stop and a retry". Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 7.4 The drive store's agreement scenarios in `engine::drive_store` gain one place whose command stage fails, and then one whose retried run delivers. In each, status and the store give the same runs and ends. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_drive_store_agrees_with_status`.

## 8. The clause list and the site

- [x] 8.1 `crates/flume-conformance/src/clauses.rs` lists 223, 224 and S130 as built. `COMMAND_STAGES` and its entries leave `unbuilt`, and the test `the_clauses_listed` holds the counts. This holds `clause-coverage`'s "The clauses listed" and "The suite as this change leaves it". Check: `devenv shell -- cargo test -p flume-conformance --lib clauses::tests::the_clauses_listed` and `sluice exec <base> -- moon run conformance:coverage`.
- [x] 8.2 The kinds guide, `site/src/content/docs/guides/kinds.mdx`, gains a section on command stages, with update@1's declaration:
  - the template `command` and its `params`;
  - `{{params}}` and `--params-file`;
  - how a run starts with no room and no account, in the stream's terminal, under flume's launcher;
  - `output.log` and `exit.json`;
  - delivered and failed, a failure taken on or waited on, a retry and a stop.

  Its "What a statechart kind may name" names both templates. The commands reference, `site/src/content/docs/reference/commands.md`, gains `--params-file`, `flume ack launched` and `flume ack exited`. Check: `sluice exec <base> -- moon run site:build`.
