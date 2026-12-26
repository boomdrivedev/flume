# Tasks

Each task names the narrowest check that shows it done; `<base>` is the branch that the place running it was cut from and lands on. No task touches a file under `crates/flume/src/profiles/kinds/weir/own/`. The verify stage runs the repository's whole checks once.

## 1. What a launch and a kind give

- [x] 1.1 `Launch`, `PlaceRecord` and the core's `SettingsFile` hold `title` (design 1), written by `machine/turn.rs`, read back by `machine/state.rs`, with its row in `crates/flume-seams/src/homes.rs`. `round_trip.rs` holds a launch and a place with a title, and with none. Check: `sluice exec <base> -- moon run seams:test`.
- [x] 1.2 `Engine::resolve_launch` refuses a title that is no line (design 2). A new file `titles.rs` of `crates/flume-conformance/src/engine/`, listed with the engine's scenarios, holds the two scenarios of `launching`'s "A launch may carry a title". A new test `titles_are_kept_and_submitted` in `tests/conformance/engine.rs` runs that file's scenarios alone. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance titles_are_kept_and_submitted`.
- [x] 1.3 `Kind` holds `lands_as`, and the kinds profile gives it for both formats (design 3). `a_kind_kept_with_no_type_reads` is in `crates/flume-seams/src/round_trip.rs`. Check: `sluice exec <base> -- moon run seams:test-files -- a_kind_kept_with_no_type_reads`.
- [x] 1.4 `a_kind_gives_what_it_lands_as` in the kinds profile's `mod.rs` holds the scenario "Both formats, given and left out". Check: `sluice exec <base> -- moon run flume:test-files -- a_kind_gives_what_it_lands_as`.
- [x] 1.5 The branch holds `bolt/flume-next` at `eb641c6`, whose change@14 gives `lands_as`: the spec of `kinds-profile` keeps the base's requirements on change@14, this change's requirement archives after them, and `flumes_own_change_lands_as_feat` in `crates/flume/tests/profiles/built_in.rs` holds that the kinds profile gives `feat` for change@14 and nothing for flume's other kinds. Check: `sluice exec <base> -- moon run flume:test-files -- flumes_own_change_lands_as_feat`.

## 2. The subject and the submit

- [x] 2.1 `crates/flume-core/src/subject.rs` makes the subject (design 4), and `a_title_with_a_type_of_its_own_is_the_whole_subject` holds its scenario. Check: `sluice exec <base> -- moon run core:test-files -- a_title_with_a_type_of_its_own_is_the_whole_subject`.
- [x] 2.2 `SubmissionOf` holds `subject`; `submit_here` gives it for every place but a base place (designs 5 and 6), and the docs at the head of `submit.rs` say so. The fake merge queue keeps the subject it was given and tells submissions apart without it. `titles.rs` gains the five scenarios of `place-submitter` that are named "titles: …". Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance titles_are_kept_and_submitted`.
- [x] 2.3 The sluice profile's `submit` ask carries `subject` and the docs at the head of `ask.rs` say so; `a_submit_names_its_subject_and_a_take_none` holds the scenario. Check: `sluice exec <base> -- moon run flume:test-files -- a_submit_names_its_subject_and_a_take_none`.
- [x] 2.4 `a_landing_names_its_places_subject` in `crates/flume/tests/profiles/tools/merge_queue_sluice.rs` lands a place through the pinned sluice. Check: `sluice exec <base> -- cargo test -p flume --features tools --test tools a_landing_names_its_places_subject`.

## 3. The words of a launch

- [x] 3.1 `flume launch` takes `--title`, with the help that `command-line` asks for, and `launch_passes_its_title_to_the_core` holds the scenario. Check: `sluice exec <base> -- moon run flume:test-files -- launch_passes_its_title_to_the_core`.
- [x] 3.2 The `launch` tool of `flume mcp` takes `title`, and `the_launch_tools_input_takes_a_title` holds the scenario. Check: `sluice exec <base> -- moon run flume:test-files -- the_launch_tools_input_takes_a_title`.
- [x] 3.3 `plugins/claude/commands/launch.md` has the agent choose a title with the operator, one line that a reader of the release notes understands, and pass it as `--title`. Check: `sluice exec <base> -- moon run plugin-claude:validate`.
- [x] 3.4 The site says it: `reference/commands.md` gives `--title` and what refuses it; `guides/kinds.mdx` gives `lands_as` in the table of a kind's fields; `guides/merge-queue.md` says under which line a place, a fix of a bolt and a bolt land, with an example of each; `guides/walkthrough.md` shows the new line where it shows a landing's. Every example is of any project that uses flume. Check: `sluice exec <base> -- moon run site:build`.

## 4. What the verify stage found

- [x] 4.1 `a_launcher_that_finds_its_start_otherwise_runs_nothing` in `crates/flume/tests/end_to_end/commands.rs` waits, at most 20 seconds, until the start of its third place is made before it reads the start's identity, and where none comes it prints the place's whole state and what flume host said. Every assertion of the test stays, and nothing of flume changes. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end commands::a_launcher_that_finds_its_start_otherwise_runs_nothing`.
- [x] 4.2 `made_start` in `crates/flume/tests/end_to_end/commands.rs`, which `a_launcher_that_finds_its_start_otherwise_runs_nothing` waits by, returns only once the start's record stands at its `record_path` too, within the same 20 seconds. Every assertion of the test stays, and nothing of flume changes. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end commands::a_launcher_that_finds_its_start_otherwise_runs_nothing`.
