# Tasks

Each task names the narrowest check that shows it done; `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The place seam takes the commit

- [ ] 1.1 `Place::remove_branch` in `crates/flume-seams/src/place.rs` takes `ended_at`, and its docs say what it does with it (design 2). The fake place serves it and logs its calls as today. `tidy.rs` and `settle.rs` in `crates/flume-core` give none for now, and every caller in the conformance suite and in the fakes' tests passes it. A new place scenario, named as in `seam-contracts`' "Remove-branch over each place profile", runs in `place::scenarios`. Check: `sluice exec <base> -- moon run conformance:test-files -- --test seams the_fake_place_passes_the_place_scenarios`.
- [ ] 1.2 The git worktree profile and `BoundPlace` in `crates/flume/src/profiles.rs` serve it (design 2), and each stand-in of the seam and each caller under `crates/flume/tests` passes it on. Check: `sluice exec <base> -- moon run flume:test-files -- --test profiles the_place_profile_passes_the_place_scenarios`.
- [ ] 1.3 New tests in `crates/flume/tests/profiles/place_git_worktree.rs`, `a_branch_of_ended_work_is_made_again_from_its_commit` and `a_branch_of_ended_work_checked_out_elsewhere_is_kept`, hold the two scenarios of `place-profile`'s "A branch at the commit its work ended at goes with no judgement". Check: `sluice exec <base> -- moon run flume:test-files -- --test profiles a_branch_of_ended_work`.

## 2. The end holds and names the commit

- [ ] 2.1 `EndOf::Nothing` in `crates/flume-seams/src/held.rs` gains `head`, optional and left out where none (design 1). `an_end_with_nothing_left_round_trips` in `round_trip.rs` holds both scenarios of `seam-contracts`' "The type of an end with nothing left to do". Check: `sluice exec <base> -- moon run seams:test-files -- an_end_with_nothing_left_round_trips`.
- [ ] 2.2 `nothing_left` in `crates/flume-core/src/submit.rs` gives the head that it compared, `ends_with_nothing` records it, and the words name it (designs 1 and 4). The scenarios of `end-delivery`'s "A place with nothing left to do tells every recipient" in `nothing_left.rs` read the new words, with the commit that the branch stood at before the place's end. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_launcher_reads_that_nothing_was_left_to_do`.

## 3. The tidy takes the branch

- [ ] 3.1 `tidy_place` in `crates/flume-core/src/tidy.rs` gives remove-branch the commit of the place's end `EndOf::Nothing`, and none for any other place (design 3); the docs at the head of `tidy.rs` say so. In `nothing_left.rs` the scenario of `settling`'s "Commits that add up to nothing" reads the branch removed and none named as kept, its name in the suite with it. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_landing_place_with_no_change_is_not_submitted`.
- [ ] 3.2 The scenario of `settling`'s "Two quick versions of one tool" reads the older version's branch removed, none named as kept, and the new words, its name in the suite with it. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine two_quick_versions_leave_nothing_to_submit`.
- [ ] 3.3 A new list `kept_after_the_end` in `nothing_left.rs`, listed with the engine's scenarios and run by a new test `a_branch_of_ended_work_goes_only_at_the_commit_compared` in `tests/engine.rs`, holds the three scenarios of `tidying`'s "The branch of ended work goes at the commit compared" (design 5). Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine a_branch_of_ended_work_goes_only_at_the_commit_compared`.

## 4. The guide

- [ ] 4.1 The README's "Tidied once it is done" and these pages of `site/src/content/docs` say that a branch with commits its base lacks stays, save that of a place that ended with nothing left to do, which goes where nothing was committed to it since: `index.mdx`, `architecture/overview.md` (the place seam's row and "It removes nothing it did not make"), `guides/new-to-flume.md`, `guides/places-and-herdr.mdx` ("Tidying", step 3) and `reference/commands.md` (`flume tidy`). `guides/kinds.mdx` ("Nothing left to do", and the run after a conflict that finds nothing left to do) says it too, shows the new words, and gives the `git branch` line that makes the branch again. `guides/callers-and-holds.md` says that the words name the branch's last commit, and `reference/state.md` gives `head` on the end `nothing`, left out where an older flume recorded the end. Every example is of any project that uses flume. Check: `sluice exec <base> -- moon run site:build`.
