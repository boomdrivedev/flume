# Tasks

Each task names the narrowest check that shows it done; `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once. The first task needs the branch of `flume-gives-a-script-the-revision-that-its-change-conflicts-with`, which lands on `<base>` before this change does.

## 1. A guard reads the exit

- [x] 1.1 The branch takes in the branch of `flume-gives-a-script-the-revision-that-its-change-conflicts-with` at `650549eb0` by a merge, which holds `SubmissionHeld::onto`. Check: `sluice exec <base> -- moon run seams:test-files -- a_conflicts_revision_is_held`.
- [x] 1.2 `atoms.rs` binds `stage.exit` in `KIND_EVIDENCE`, and `snapshot_of` in `chart.rs` serves it at the region that holds the command stage (design 1), within the bound (design 2). A tick that leaves the stage by the exit counts one failure taken and keeps its words, once. The docs of `atoms.rs`, `takes_failure` and `tick_chart` say so. A new `crates/flume-conformance/src/engine/nothing_left.rs`, in the engine's scenarios, and a new test `a_kind_reads_its_commands_exit` in `tests/engine.rs` hold the scenarios of `statechart-kinds`' "A command's exit is evidence" and `command-stages`' "A kind takes a failure on by its exit". Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_kind_reads_its_commands_exit`.

## 2. A place with no change ends

- [x] 2.1 `History` in `crates/flume-seams/src/history.rs` gains `merge_base` and `same_files` (design 4), served by the fake git, whose commits hold files of their own unless a test names another revision's (design 7), and by `crates/flume/src/git.rs` through gix. New history scenarios hold those of `seam-contracts`' "Git's history compares two revisions' files", for both. Check: `sluice exec <base> -- moon run conformance:test-files -- --test seams the_fake_history_passes_the_history_scenarios`.
- [x] 2.2 The same scenarios pass over real git. Check: `sluice exec <base> -- moon run flume:test-files -- --test host the_history_scenarios_pass_against_git`.
- [ ] 2.3 `EndOf::Nothing { words }` in `crates/flume-seams/src/held.rs`, keyed `over/nothing`, noticed and owed to every recipient, reads back from its key (design 5). A new test `an_end_with_nothing_left_round_trips` in `round_trip.rs` holds `seam-contracts`' "The type of an end with nothing left to do". Check: `sluice exec <base> -- moon run seams:test-files -- an_end_with_nothing_left_round_trips`.
- [ ] 2.4 `submit_here` in `submit.rs` ends a landing place that holds no change in place of its claim, by `over_when`, with the end's words (designs 3 to 5), and `record_ends` in `held.rs` records no `over/done` beside it. The docs of `submit_here` and `over_when` say so. Each engine scenario that submits a place with nothing committed gives it a commit. `nothing_left.rs` gains the scenarios of `settling`'s "A landing place with no change ends in place of its submission" and `statechart-kinds`' "Nothing changed", run by a new test `a_landing_place_with_no_change_is_not_submitted`. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_landing_place_with_no_change_is_not_submitted`.
- [ ] 2.5 A new test `two_quick_versions_leave_nothing_to_submit` in `tests/engine.rs` holds the two scenarios of `settling`'s "A script that merged its base and left no change ends its place" alone. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine two_quick_versions_leave_nothing_to_submit`.

## 3. The launcher reads it

- [ ] 3.1 `of_an_over` in `batch.rs` names `over/dropped` and `over/done` alone, `what_ended` in `ends.rs` gives the end's words, and `Answer::exit` in `answer.rs` gives 0 for it (design 5). `nothing_left.rs` gains the scenarios of `end-delivery`'s "A place with nothing left to do tells every recipient", run by a new test `a_launcher_reads_that_nothing_was_left_to_do`. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_launcher_reads_that_nothing_was_left_to_do`.

## 4. The guide

- [ ] 4.1 `site/src/content/docs/guides/kinds.mdx` names `stage.exit` among the evidence a kind may read, and in "Command stages" shows a script that exits with a code of its kind's for nothing left to do, how a guard reads it, what comes first and the bound; it says that a landing place with no change against its base ends with nothing submitted. `guides/callers-and-holds.md` gives `over/nothing` beside `over/dropped` and `over/done`, and that it is noticed. `reference/state.md` gives the end and when flume itself records a place `done`. Every example is of any project that uses flume. Check: `sluice exec <base> -- moon run site:build`.
