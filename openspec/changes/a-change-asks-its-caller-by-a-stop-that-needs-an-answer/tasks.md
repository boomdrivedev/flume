# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [x] 1.1 The test `a_stop_short_that_found_work_for_a_role` in `crates/flume/src/commands/print.rs` holds the `place-status` scenario "A stage that found work for a role": the stage's line gives `handed to west/ops, saying: The plan misreads the queue.`, and no `asking`. `a_stop_short_with_the_role_it_named` holds "A stage that needs an answer from a role" as it stands. Before 2.2 the first fails on `asking west/ops`. Check: `sluice exec <base> -- moon run flume:test`.
- [x] 1.2 The tests `a_place_waiting_on_found_work_in_the_inbox` and `a_stall_of_found_work_for_a_role` in `print.rs`, and `a_sessions_words_hand_found_work_to_its_role` in `crates/flume-core/src/wait.rs`, hold the scenario "A place waiting on found work in the inbox and a stall". Before 2.2 each fails on `asking east/ops`. Check: `sluice exec <base> -- moon run flume:test`, then `sluice exec <base> -- moon run core:test`.
- [ ] 1.3 The tests `change_6s_apply_prompt_asks_its_caller_by_a_stop_that_needs_an_answer` and `change_6s_verify_prompt_asks_its_caller_by_a_stop_that_needs_an_answer` in `crates/flume/tests/profiles/kinds_weir.rs` hold the `kinds-profile` scenarios "apply asks its caller" and "verify asks its caller", each paragraph after `flume needs`. Before 2.1 each fails on the paragraph missing. Check: `sluice exec <base> -- moon run flume:test`.

## 2. The words

- [ ] 2.1 change@6's `prompts/apply.md` and `prompts/verify.md` each give, after the way to stop short, that a design choice, a ruling or a fact outside the repository is a question only the caller can settle, a stop-short that needs an answer and never found work, the place waiting with the agent kept open; and found work only for what propose, for apply, or apply, for verify, settles itself (design 1). `kind.toml` is unchanged. Check: as 1.3.
- [x] 2.2 `to_role` in `crates/flume-core/src/answer.rs` gives `handed to <role>` for a stop-short that found work and `asking <role>` otherwise; `stage_lines`, `waiting_place_lines` and `stall_words` in `print.rs` and `session_words` in `wait.rs` call it (design 2). Check: as 1.1 and 1.2.
- [x] 2.3 The site's `guides/callers-and-holds.md` gives a found-work stop-short's role as handed to beside a needs-an-answer one's as asking, and a question only the caller can settle as a stop-short that needs an answer. Check: `sluice exec <base> -- moon run site:build`.
- [ ] 2.4 The site's `guides/kinds.mdx` says change@6's apply and verify ask their caller by a stop that needs an answer and keep found work for the stage before. Check: `sluice exec <base> -- moon run site:build`.
- [ ] 2.5 The change's specs archive cleanly into a copy of the specs. Check: `sluice exec <base> -- moon run root:changes`.
