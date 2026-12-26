# Verification

**Outcome: the work holds.** The checks pass, OpenSpec's validation passes, and every requirement and scenario of the change's specs is met.

## Checks

`sluice exec bolt/flume-next`, run once at 07e9fe5d26 against bolt/flume-next at 76978fd8c0: exit 0, "passed: 45 tasks (31 replayed)", "recorded 14 results under their keys for 07e9fe5". It left out `site:release`, which runs only in the pool `forge`. In `flume:test`'s profile suite 641 tests passed and 2 are ignored.

The gate does not hold the `check-tools` layer. So task 3.1's walkthrough, `a_bare_change_runs_propose_apply_and_verify`, was read here and not run; its tick is apply's word that it passed.

## OpenSpec

- `openspec instructions apply --change agents-make-one-commit-for-each-task --json`: 13 of 13 tasks done, state `all_done`.
- `openspec validate agents-make-one-commit-for-each-task --strict`: valid.

## Specs against the work

| spec | requirement or scenario | what meets it |
|---|---|---|
| kinds-profile | change@14 read | `own/change@14/`; `flumes_own_kinds_are_built_in`, `each_versions_prompts_are_its_own` |
| kinds-profile | propose makes one commit | `change_14s_propose_prompt_asks_for_one_commit` |
| kinds-profile | apply makes one commit for each task | `change_14s_apply_prompt_asks_for_one_commit_for_each_task` |
| kinds-profile | apply sent back commits its fix whole | `change_14s_apply_prompt_sent_back_commits_its_fix_whole` |
| kinds-profile | verify makes one commit | `change_14s_verify_prompt_asks_for_one_commit` |
| kinds-profile | each stage hands on what it wrote | `change_14s_prompts_each_say_a_stage_hands_on_what_it_wrote` |
| kinds-profile | a bare change runs change@14 | `flumes_newest_own_kinds_give_full_from_the_kind`; the hash in `OWN_HASHES` |
| kinds-profile | the type in the declaration | `flumes_own_change_lands_as_feat` |
| kinds-profile | the kinds built in, their prompts, none asks to submit | `flumes_own_kinds_are_built_in`, `each_versions_prompts_are_its_own`, `no_prompt_of_flumes_own_asks_to_submit` |
| kinds-profile | change@9 to change@13 where a lock records them | the `a_bare_change_runs_change_*_where_its_lock_records_it` tests, 12 and 13 in a new one; every earlier hash unchanged |
| launching | no version named, change@13 named, change@15 refused | `no_version_named`, `change_13_named`, `a_version_flume_does_not_hold` |
| running-through | change@13 through by its lock, change@14 through | `a_bare_change_runs_change_13_through`, `a_bare_change_runs_change_14_through` |
| kind-sources | a file taking flume's own source's name | `a_file_taking_flumes_name`, with change@15 |
| statechart-kinds | a stage's end carries the place on in one settle | the three one-settle scenarios, over change@10 to change@14 |

A diff of change@14 against change@13 shows the words that design.md gives and no other change of a prompt; `kind.toml` differs in its header comment, its version and `lands_as`. The site's two guides name change@14, its commits, its `feat` landing and the lock that keeps change@13.

Each of the 13 tasks is one commit with its tick.

## Known, and no fault of this work

As design.md says, a landing of change@14 takes the type `feat` only once flume reads `lands_as`, which another change brings. The site's guide already states it.
