# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [x] 1.1 The engine scenario `change_6s_conflicting_submission_goes_back_to_apply` in `crates/flume-conformance/src/engine/running_through.rs` holds the `running-through` scenario "A conflicting submission goes back to apply". Before 2.1 it fails with "the submits and the goings-back once main.apply#2/1 began: (1, 0) where (1, 1) was due". Check: `sluice exec <base> -- moon run conformance:test`.
- [x] 1.2 The engine scenario `change_6s_run_over_again_holds_no_earlier_conflict` in the same file holds the `running-through` scenario "A run over again holds no earlier conflict". Before 2.2 it fails, the place's submission waiting on "the submission conflicted with its base: #1 conflicts on main". Check: as 1.1.
- [x] 1.3 The engine scenario `a_failure_taken_back_to_a_stage` in `crates/flume-conformance/src/engine/statecharts.rs` reads the submission sent back once, the `statechart-kinds` scenario "A failure taken back to a stage". Before 2.1 it fails. Check: as 1.1.

## 2. The tick

- [ ] 2.1 `tick_chart` in `crates/flume-core/src/chart.rs` counts one going-back of the submission, in the write of the tick, where the run was over, the held verdict is a failure or a conflict, and a fired transition moves a top region into a stage of the kind (design 1). Check: as 1.1.
- [ ] 2.2 `tick_chart` reads a failure as untaken only where the run was over before the tick (design 2). Check: as 1.1.
