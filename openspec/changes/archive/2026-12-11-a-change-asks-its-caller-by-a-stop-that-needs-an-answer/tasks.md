# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [x] 1.1 The test `a_stop_short_that_found_work_for_a_role` in `crates/flume/src/commands/print.rs` holds the `place-status` scenario "A stage that found work for a role": the stage's line gives `handed to west/ops, saying: The plan misreads the queue.`, and no `asking`. `a_stop_short_with_the_role_it_named` holds "A stage that needs an answer from a role" as it stands. Before 2.1 the first fails on `asking west/ops`. Check: `sluice exec <base> -- moon run flume:test`.
- [x] 1.2 The tests `a_place_waiting_on_found_work_in_the_inbox` and `a_stall_of_found_work_for_a_role` in `print.rs`, and `a_sessions_words_hand_found_work_to_its_role` in `crates/flume-core/src/wait.rs`, hold the scenario "A place waiting on found work in the inbox and a stall". Before 2.1 each fails on `asking east/ops`. Check: `sluice exec <base> -- moon run flume:test`, then `sluice exec <base> -- moon run core:test`.

## 2. The words

- [x] 2.1 `to_role` in `crates/flume-core/src/answer.rs` gives `handed to <role>` for a stop-short that found work and `asking <role>` otherwise; `stage_lines`, `waiting_place_lines` and `stall_words` in `print.rs` and `session_words` in `wait.rs` call it (design 1). Check: as 1.1 and 1.2.
- [x] 2.2 The site's `guides/callers-and-holds.md` gives a found-work stop-short's role as handed to beside a needs-an-answer one's as asking, and a question only the caller can settle as a stop-short that needs an answer. Check: `sluice exec <base> -- moon run site:build`.
- [x] 2.3 The change's specs archive cleanly into a copy of the specs. Check: `sluice exec <base> -- moon run root:changes`.
