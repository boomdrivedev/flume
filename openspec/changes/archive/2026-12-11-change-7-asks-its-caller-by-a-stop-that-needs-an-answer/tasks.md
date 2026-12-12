# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [x] 1.1 The tests `change_7s_apply_prompt_asks_its_caller_by_a_stop_that_needs_an_answer` and `change_7s_verify_prompt_asks_its_caller_by_a_stop_that_needs_an_answer` in `crates/flume/tests/profiles/kinds_weir.rs` hold the `kinds-profile` scenarios "apply asks its caller" and "verify asks its caller", each paragraph after `flume needs`. Before 2.1 each fails on the paragraph missing. Check: `devenv shell -- cargo test -p flume --test profiles asks_its_caller_by_a_stop_that_needs_an_answer`.

## 2. The words

- [x] 2.1 change@7's `prompts/apply.md` and `prompts/verify.md` each give, after the way to stop short, that a design choice, a ruling or a fact outside the repository is a question only the caller can settle, a stop-short that needs an answer and never found work, the place waiting with the agent kept open; and found work only for what propose, for apply, or apply, for verify, settles itself (design 1). `kind.toml` and `prompts/propose.md` are unchanged. Check: as 1.1.
- [x] 2.2 The site's `guides/kinds.mdx` says change@7's apply and verify ask their caller by a stop that needs an answer and keep found work for the stage before. Check: `sluice exec <base> -- moon run site:build`.
- [x] 2.3 The change's specs archive cleanly into a copy of the specs. Check: `sluice exec <base> -- moon run root:changes`.
