# Tasks

Each task names the narrowest check that shows it done; `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The revision is held

- [x] 1.1 `SubmissionHeld` in `crates/flume-seams/src/held.rs` has `onto: Option<Revision>`, left out where none and defaulted where absent, and `conflict_revision()`, which gives it only while the verdict is a conflict and no submission is due (design 1). In `round_trip.rs`, `held()` gives `onto`, and a new test `a_conflicts_revision_is_held` shows that it round-trips, that a submission written before reads none, and that `conflict_revision()` gives none for a failed verdict, for no verdict and for a submission due. Check: `sluice exec <base> -- moon run seams:test-files -- a_conflicts_revision_is_held`.

## 2. The script is given it

- [x] 2.1 `verdict_at` in `crates/flume-core/src/submit.rs` writes its `onto` in the write that holds the verdict, the submit that clears the verdict clears it, and the docs of both say so (design 1). `start_record.rs` names `CONFLICT_REVISION_VARIABLE`, `FLUME_CONFLICT_REVISION`, which `lib.rs` gives beside `PLACE_ID_VARIABLE`. `claim_run` in `start.rs` reads `conflict_revision()` in its write and gives it to `start_record`, `RunClaim` carries it, and `open_run` adds the variable only where there is one (design 2). The docs of the three name it. A new `crates/flume-conformance/src/engine/conflict_commands.rs`, in the engine's scenarios, and a new test `a_script_makes_its_change_again_after_a_conflict` in `tests/engine.rs`, which runs that module alone (design 5), hold `command-stages`' scenarios "A conflict runs the move again", "The move made again is submitted again", "A failed submission gives no revision", "A retry after a conflict" and "A run that lost its revision". Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_script_makes_its_change_again_after_a_conflict`.

## 3. The agent takes over, and the limits hold

- [x] 3.1 `tick_chart` in `crates/flume-core/src/chart.rs` appends a command stage's failure to the conflict's words still held, and clears them once a command stage passes, each only while `conflict_revision()` gives one, and in the tick's own write before a stage it enters takes words (design 3). The docs of `tick_chart` and of `ChartHeld.words` say so. `conflict_commands.rs` gains the scenarios "The move fails after a conflict", "A move that fails before any conflict" and "A stage of agents after the move". Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_script_makes_its_change_again_after_a_conflict`.
- [x] 3.2 `conflict_commands.rs` gains the scenarios "Conflicts past the kind's limit" and "A kind that sends a conflict to its agent" (design 4). Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_script_makes_its_change_again_after_a_conflict`.

## 4. The guide

- [x] 4.1 "Command stages" in `site/src/content/docs/guides/kinds.mdx` gains a part, "After a conflict". It shows update's `passed` state with a transition that sends a conflict to `move` within a limit on `place.submissions`, and a script that merges `FLUME_CONFLICT_REVISION` where it is set and then makes its change. It says when the variable is given, that the script merges and never rebases, that a script that fails hands the place over as it left it to the kind's agent with both words, that a passing command settles the conflict for later stages, and that past the limit the place waits on you. "Its run" names the variable beside the others. Check: `sluice exec <base> -- moon run site:build`.
