# Tasks

Each task names the narrowest check that shows it done; `<base>` is the branch that the place running it was cut from and lands on. "The scenarios" are those of `crates/flume-conformance/src/engine/stage_context.rs`, each named as the specs name it, which `each_stage_starts_with_its_context` runs alone. The verify stage runs the repository's whole checks once.

## 1. The parts that a start needs

- [x] 1.1 The place seam runs a command of the repository in a place, by `Place::answer`. Check: `sluice exec <base> -- moon run flume:test-files -- a_command_of_the_repository_answers_in_its_place`.
- [x] 1.2 The agent seam's `command` takes the standing prompt, and the seam's scenario "agent: the command carries the standing prompt whole" passes over the fake. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_fake_agent_passes_the_agent_scenarios`.
- [x] 1.3 The Claude Code profile writes the standing prompt to the start's own file, and no argument holds a newline. Check: `sluice exec <base> -- moon run flume:test-files -- the_standing_prompt_goes_whole_by_the_starts_file`.
- [x] 1.4 The weir profile reads a repository's sources of context at the default branch, and refuses one of another form (design 1). Check: `sluice exec <base> -- moon run flume:test-files -- a_repositorys_sources_of_context_are_read`.
- [x] 1.5 A stage of either format gives its `context` as an ordered list. Check: `sluice exec <base> -- moon run flume:test-files -- a_stage_lists_its_context`.
- [x] 1.6 `prompt::LAYERS_APART` stands between two texts of a standing prompt and nowhere else. Check: `sluice exec <base> -- moon run core:test-files -- the_layers_stand_in_their_order`.

## 2. The rules at a start

- [x] 2.1 `ContextsUnread` keeps each source that could not be asked, and when it is due again (design 4). Check: `sluice exec <base> -- moon run core:test-files -- a_wait_on_a_source_is_due_a_minute_after_its_read`.
- [x] 2.2 A fresh start of a stage that lists a source asks it under no lock and puts the text whole in the standing prompt, or at the head of the first prompt of a program that takes none; a stage that lists none runs nothing (designs 2, 3 and 5). The scenarios hold it. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance each_stage_starts_with_its_context`.
- [x] 2.3 A stage whose source cannot be asked waits with no room and no account, holds no other stage back, and starts by itself once it is answered (design 4). The scenarios hold it, with "stage context: an unasked source comes before room" of `host-queue`. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance each_stage_starts_with_its_context`.
- [x] 2.4 The person's form words the queue's reason on one line. Check: `sluice exec <base> -- moon run flume:test-files -- an_unasked_source_in_the_persons_form`.
- [x] 2.5 The prompts of propose and verify of `change@14` say that a subagent holds no rule (design 6), under the hash of the whole kind. Check: `sluice exec <base> -- moon run flume:test-files -- the_hashes_recorded`.

## 3. Who sees them, and who asks

- [x] 3.1 Each start has a setting `context.<n>` for each entry of its list, with the size and the digest of its text. The scenario "stage context: status gives each entry's size" holds it. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance each_stage_starts_with_its_context`.
- [x] 3.2 The person's form of status gives that setting on a line of its own. Check: `sluice exec <base> -- moon run flume:test-files -- a_starts_context_line`.
- [x] 3.3 `flume prompt` gives the standing prompt apart from the prompt, and is refused where a source cannot be asked. The scenario "stage context: flume prompt shows it" holds it. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance each_stage_starts_with_its_context`.
- [x] 3.4 The person's form of `flume prompt` gives the standing prompt ahead of the prompt. Check: `sluice exec <base> -- moon run flume:test-files -- the_standing_prompt_in_the_persons_form`.
- [x] 3.5 Propose and verify of `change@14` list the repository's rules, and no other stage of flume's own does. Check: `sluice exec <base> -- moon run flume:test-files -- flumes_own_stages_list_their_context`.
- [x] 3.6 This repository's `.config/flume.toml` gives `[context.boom]` with `run = ["boom", "rules"]`. Check: `sluice exec <base> -- moon run flume:test-files -- this_repository_names_the_source_of_its_rules`.
- [x] 3.7 The site says how a repository names a source, how a stage lists it, how a stage waits on it, and what status and `flume prompt` give. Check: `sluice exec <base> -- moon run site:build`.
- [x] 3.8 Each crate that the change touched passes its lint. Check: `sluice exec <base> -- cargo clippy -p flume-seams -p flume-fakes -p flume-core -p flume-conformance -p flume --all-targets -- -D warnings`.
- [x] 3.9 Status gives a start that carries its conversation the same entry of its context as the start before it (design 5). The scenario "stage context: a program with no standing prompt" asserts it. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance each_stage_starts_with_its_context`.
