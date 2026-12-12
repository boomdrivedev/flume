# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [x] 1.1 The engine scenarios "An agent waiting on its own work past its limit is reported once" and "Own work that ends before the limit is not reported" in `crates/flume-conformance/src/engine/end_delivery.rs` hold the `stage-runs` scenarios. Before 3.2 the first fails on no notice to `ops`. Check: `sluice exec <base> -- moon run conformance:test`.
- [x] 1.2 The engine scenario "An agent waiting on a background task" in `crates/flume-conformance/src/engine/place_status.rs`, and the unit test `an_agent_waiting_on_its_own_work_in_the_persons_form` in `crates/flume/src/commands/print.rs`, hold the `place-status` scenarios. Before 3.3 and 4.2 they fail on no `own_tasks` and no own-work line. Check: `sluice exec <base> -- moon run conformance:test`, then `sluice exec <base> -- moon run flume:test`.

## 2. The seam

- [x] 2.1 `OwnTask` and `Agent::own_tasks`, none by default; `EndOf::OwnWork` and its key `own-work/<stage>/<start>`; `StartHeld::own_work_since` (`an_own_task_reads_back`, `an_own_work_report_reads_back`, `every_ends_key_round_trips`, `a_key_in_another_form_is_refused`, `a_start_on_its_own_work_reads_back`). Check: `sluice exec <base> -- moon run seams:test`.
- [x] 2.2 The fake agent gives the tasks a test scripts. Check: `sluice exec <base> -- moon run fakes:test`.

## 3. The core

- [x] 3.1 The reading asks for the tasks only where the profile builds own work and reads it running (design 1). Check: as 1.1.
- [x] 3.2 The settle keeps `own_work_since` and records one own-work report at or past the limit counted from the wait, with its words (design 4 to 7). Check: as 1.1.
- [x] 3.3 Status gives `own_tasks` with `running` at its read (design 3). Check: as 1.2.

## 4. The profile and the person's form

- [x] 4.1 The Claude Code profile names each background task from the transcript (`a_shell_moved_into_the_background_is_named`; design 2). Check: `sluice exec <base> -- moon run flume:test`.
- [x] 4.2 The person's form says `its own work running` and gives a line for each task. Check: as 1.2.

## 5. The site

- [x] 5.1 The held-state reference, the callers' guide and the Claude Code guide name the end `of` `own_work`, its key, and status's own-work lines. Check: `sluice exec <base> -- moon run site:build`.
