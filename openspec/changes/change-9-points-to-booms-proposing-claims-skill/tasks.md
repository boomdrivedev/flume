# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once. "The paragraph" is the paragraph that design.md gives word for word under "The paragraph".

## 1. The spec

- [x] 1.1 The delta of `kinds-profile` renames change@9's requirement, holds each requirement within OpenSpec's bound as the archive writes it, and archives cleanly into a scratch copy of the specs. Check: `sluice exec <base> -- moon run root:changes`.

## 2. change@9's paragraph

- [x] 2.1 In `crates/flume/src/profiles/kinds/weir/own/change@9/prompts/propose.md` and `prompts/apply.md`, the paragraph that starts "Before you propose a claim to Boom" is the paragraph, at the same place, directly before the paragraph that holds `{{needs}}`. `prompts/verify.md` is change@8's byte for byte. In `crates/flume/tests/profiles/kinds_weir.rs`, the constant that holds change@9's paragraph is `PROPOSING_CLAIMS_SKILL`, holding the paragraph, and `each_versions_prompts_are_its_own` cuts it out of change@9's propose and apply and finds change@8's. This holds `kinds-profile`'s "change@9 read". Check: `devenv shell -- cargo test -p flume --test profiles each_versions_prompts_are_its_own`.
- [x] 2.2 The header comment of `crates/flume/src/profiles/kinds/weir/own/change@9/kind.toml` and the doc comment on `OWN` in `crates/flume/src/profiles/kinds/weir/mod.rs` say that change@9's propose and apply point to Boom's proposing-claims skill, naming `a-rule-two-tools-apply-has-one-owner` and `booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`. The declaration's fields are unchanged. Check: `devenv shell -- cargo test -p flume --lib no_own_kind_tells_an_agent_to_call_a_remote`.
- [x] 2.3 `OWN_HASHES` in `crates/flume/tests/profiles/built_in.rs` records change@9's new content hash, and every other version's hash is unchanged. Check: `devenv shell -- cargo test -p flume --test profiles the_hashes_recorded`.
- [x] 2.4 The tests `change_9s_propose_prompt_points_to_booms_proposing_claims_skill`, `change_9s_apply_prompt_points_to_booms_proposing_claims_skill` and `change_9s_verify_prompt_is_change_8s` in `crates/flume/tests/profiles/kinds_weir.rs` hold, through the helper `points_to_booms_proposing_claims_skill`, that change@9's rendered propose and apply each hold the paragraph once, as a paragraph of its own, directly before the way to stop short, that apply keeps change@8's question for its caller, and that verify and change@8's propose and apply hold no "Before you propose a claim". This holds `kinds-profile`'s "propose proposes only a claim that guides other work", "apply proposes only a claim that guides other work" and "verify is change@8's". Check: `devenv shell -- cargo test -p flume --test profiles change_9s_`.
- [x] 2.5 `the_newest_own_prompts_say_their_one_way_to_ask` holds that change@9's propose and apply hold the paragraph, which names no `merge`, `submit` or `push`, and `a_bare_change_runs_change_8_where_its_lock_records_it` holds that change@8's propose and apply hold no "Before you propose a claim to Boom". The module's comment says change@9 points to Boom's proposing-claims skill. This holds `kinds-profile`'s "A bare change runs change@8, and change@7 is as released". Check: `devenv shell -- cargo test -p flume --test profiles -- the_newest_own_prompts_say_their_one_way_to_ask a_bare_change_runs_change_8_where_its_lock_records_it`.

## 3. The fake's change@9

- [x] 3.1 `flumes_own` in `crates/flume-conformance/src/fake_harness.rs` appends to its change@9's propose and apply prompts, after a blank line, "Before you propose a claim, load the skill that says which claims the store holds, and follow it.", and its doc comment says change@9's propose and apply point to the skill that says which claims the store holds. The fake still names no tool. Check: `devenv shell -- cargo test -p flume-conformance --test seams the_fake_kinds_pass_the_kinds_scenarios`, and `devenv shell -- cargo test -p flume-conformance --test no_tool`.

## 4. The design of change@9

- [ ] 4.1 The archived design of `flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work`, `openspec/changes/archive/2026-12-16-flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work/design.md`, quotes the paragraph and the fake's line of 3.1 as change@9's, and its context, goals and risks that rest on them give change@9 as it is. Check: `sluice exec <base> -- moon run root:format`.
