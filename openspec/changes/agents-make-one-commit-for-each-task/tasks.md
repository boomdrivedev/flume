# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on. "The words" are those that design.md gives byte for byte. Each task is one commit, with its code, its test and its tick.

## 1. change@14

- [x] 1.1 `crates/flume/src/profiles/kinds/weir/own/change@14/` holds `kind.toml`, change@13's at `version = 14` with `lands_as = "feat"` directly after `lands = true` and a header comment of its own, and the three prompts, change@13's with the words. `mod.rs` builds it in after change@13, its comments and `no_own_kind_tells_an_agent_to_call_a_remote` naming change@14, and `OWN_HASHES` in `crates/flume/tests/profiles/built_in.rs` records its hash. Check: `sluice exec <base> -- moon run flume:test-files -- the_hashes_recorded`.
- [x] 1.2 A new test in `built_in.rs`, `flumes_own_change_lands_as_feat`, reads each `kind.toml` under `own/` as TOML: change@14's gives `lands_as` as `feat` beside `lands = true`, and no other gives the key. Check: `sluice exec <base> -- moon run flume:test-files -- flumes_own_change_lands_as_feat`.
- [x] 1.3 In `crates/flume/tests/profiles/kinds_weir.rs`, `flumes_own_kinds_are_built_in` and `flumes_own_as_packages` hold change@14, a statechart kind with change@13's windows. Check: `sluice exec <base> -- moon run flume:test-files -- flumes_own_`.
- [x] 1.4 `each_versions_prompts_are_its_own` holds that change@14's stages are change@13's, each prompt change@13's once the words are put back and the paragraph on handing on is cut. Check: `sluice exec <base> -- moon run flume:test-files -- each_versions_prompts_are_its_own`.
- [x] 1.5 New tests named `change_14s_` hold kinds-profile's scenarios of change@14's rendered prompts: propose's one commit, apply's one commit for each task and no "Commit as you go", apply sent back with a conflict's words, verify's one commit and its report alone where the work goes back, and the paragraph on handing on once in each prompt and in none of change@13's. Check: `sluice exec <base> -- moon run flume:test-files -- change_14s_`.
- [x] 1.6 `flumes_newest_own_kinds_give_full_from_the_kind` has a bare change run `flume/change@14`. Check: `sluice exec <base> -- moon run flume:test-files -- flumes_newest_own_kinds_give_full_from_the_kind`.
- [x] 1.7 `the_newest_own_prompts_say_their_one_way_to_ask` names change@14's three prompts as those a bare name runs. Check: `sluice exec <base> -- moon run flume:test-files -- the_newest_own_prompts_say_their_one_way_to_ask`.
- [x] 1.8 `no_prompt_of_flumes_own_asks_to_submit` renders change@1 to change@14. Check: `sluice exec <base> -- moon run flume:test-files -- no_prompt_of_flumes_own_asks_to_submit`.
- [ ] 1.9 A new test, `a_bare_change_runs_change_12_or_13_where_its_lock_records_it`, sets the lock to each version at the profile's hash, and a bare change runs that version. Check: `sluice exec <base> -- moon run flume:test-files -- a_bare_change_runs_change_12_or_13_where_its_lock_records_it`.

## 2. The fake's change@14 and the scenarios

- [ ] 2.1 `flumes_own` in `crates/flume-conformance/src/fake_harness.rs` pushes change@14, the fake's change@13 at version 14 whose apply adds one line, that each task is one commit with its tick, naming no tool. `seams/kinds.rs` and `engine/world.rs` name change@14 beside change@13. Check: `sluice exec <base> -- moon run conformance:test-files -- the_fake_kinds_pass_the_kinds_scenarios`.
- [ ] 2.2 The engine's scenarios hold the deltas of `launching`, `running-through`, `kind-sources` and `statechart-kinds`: a bare change runs change@14 and through, change@13 runs where it is named or a lock records it, change@15 is refused naming the versions 1 to 14, and the one settle that enters the next stage runs for change@10 to change@14. Check: `sluice exec <base> -- moon run conformance:test-files -- the_engine_passes_its_scenarios`.

## 3. The walkthrough and the site

- [ ] 3.1 `a_bare_change_runs_propose_apply_and_verify` in `crates/flume/tests/profiles/tools/walkthroughs.rs` has a bare change run `flume/change@14`, version 14. Check: `sluice exec <base> -- env CARGO_TARGET_DIR=target/tools cargo test -p flume --features tools --test tools a_bare_change_runs_propose_apply_and_verify`.
- [ ] 3.2 The site's kinds guide names change@14 as the newest `change`, says which commits its agents make and that its landing is a `feat`, and gives a lock on `flume/change@13` as the way to stay; its agent settings guide names change@4 to change@14. Check: `sluice exec <base> -- moon run site:build`.
