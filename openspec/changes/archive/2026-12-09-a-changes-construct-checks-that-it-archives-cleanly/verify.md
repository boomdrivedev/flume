# Verify: a-changes-construct-checks-that-it-archives-cleanly

Verified on `change/a-changes-construct-checks-that-it-archives-cleanly`
at `fba98a57b`, cut from `bolt/a-change-is-checked-as-it-will-archive`
at `d4c6f0d37`, on 2026-12-09.

## The whole checks

`devenv shell -- sluice exec bolt/a-change-is-checked-as-it-will-archive`,
run once: **passed**, 6 tasks, the checks the branch's changes affect
since `d4c6f0d`: `nix:typecheck`, `conformance:format`,
`conformance:lint`, `root:format`, `flume:format` and `flume:lint`.
sluice recorded the 6 results for `fba98a5`.

## OpenSpec

- `openspec instructions apply --change a-changes-construct-checks-that-it-archives-cleanly --json`:
  state `all_done`, the 14 tasks of groups 1 to 3 each done.
- `openspec validate a-changes-construct-checks-that-it-archives-cleanly --strict`:
  valid.
- The archive in a scratch copy of `openspec/`, as change@6's propose
  asks: `openspec archive a-changes-construct-checks-that-it-archives-cleanly --yes`
  applied +5 and ~4 to `kind-sources`, `kinds-profile`, `launching` and
  `running-through`, and `openspec validate <spec> --type spec --strict`
  passed for each of the four. The archive warned, without blocking,
  that the proposal's Why section is over 1000 characters.

## The tasks' own checks

Each run as its task names it:

| Tasks | Check | Outcome |
|---|---|---|
| 1.1 to 1.6, 2.2 | `cargo test -p flume --test profiles` filtered to `kinds_weir::`, `the_hashes_recorded` and `the_kinds_profile_passes_the_kinds_scenarios` | 65 passed |
| 2.1 | `cargo test -p flume-conformance --test seams the_fake_kinds_pass_the_kinds_scenarios` | passed |
| 2.3 to 2.5 | `cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios` | passed |
| 3.2 | `env CARGO_TARGET_DIR=target/tools cargo test -p flume --features tools --test tools a_bare_change_runs_propose_apply_and_verify` | passed |
| 3.1 | `env CARGO_TARGET_DIR=target/tools cargo test -p flume --features tools --test tools a_change_runs_construct_code_and_verify` | failed at its midway check, as at `d4c6f0d` |

3.1's walkthrough launches `change@5` by name and asserts
`flume/change@5` and version 5, which pass. It then fails at
`walkthroughs.rs:245`, `midway`: after 60 seconds the code stage stands
`starting` and status gives the tasks `[false, false]`, not
`[true, false]`. The same walkthrough run at `d4c6f0d`, the commit the
branch was cut from, where a bare `change` runs change@5, fails at the
same assertion with the same status. This change alters nothing that
the walkthrough's change@5 place runs: change@5's declaration and
prompts are unchanged, as `the_hashes_recorded` shows. The failure is
the base's, and task 3.1's own edit holds. It is a tools-layer check,
which no gate runs.

## Requirements and scenarios

**kinds-profile.**
- *flume's own three kinds and their prompts* (modified): "The kinds
  built in", "Each version's prompts are its own" and "No prompt asks to
  submit" are held by `flumes_own_kinds_are_built_in`,
  `each_versions_prompts_are_its_own` and
  `no_prompt_of_flumes_own_asks_to_submit`, each reading change@6 from
  its statechart. The change@1, change@2 and change@3 scenarios keep
  their tests.
- *change@6 is change@5 as a statechart kind*: "change@6 read" is held
  by `change_6_is_read_as_a_statechart_kind`. `own/change@6/kind.toml`
  is design 2's statechart, its region `main` at `propose`, each of its
  three stages one agent in `full` with `max_send_backs = 3`,
  delivering `change`, `tasks` and `archived`. "A place launched at
  change@5 keeps it" is held by `a_place_launched_at_change_5_keeps_it`.
- *change@6's propose commits a change only once it archives cleanly*:
  `prompts/propose.md` runs the strict check, then copies the place's
  `openspec` folder to a scratch folder outside the place, runs
  `openspec archive {{name}} --yes` and `openspec validate <spec> --type
  spec --strict` for each spec under the change's `specs`, fixes faults
  in the change alone, and commits only once both pass. Its scenarios
  are held by `change_6s_propose_prompt_checks_the_archive_in_a_scratch_copy`,
  `change_6s_propose_prompt_is_the_agents_alone` and
  `change_6s_apply_prompt_checks_the_archive_where_it_writes_specs`. No
  part is a profile's, and the prompt names no `moon`, `sluice` or
  `{{check}}`.
- *change@6's apply and verify ask what change@5's code and verify
  ask*: held by `a_code_prompt_sent_back_with_a_conflict_merges_the_base_never_rebasing`,
  `change_6s_apply_prompt_undoes_an_archive_whole` and
  `change_6s_verify_prompt_archives_or_stops_short`.

**kind-sources.** *flume's own kinds are packages whose content never
changes*: `OWN_HASHES` records `flume/change@6`, every earlier version
at its earlier value, and `the_hashes_recorded` passes.

**launching.** *A launch may name its kind's version*: the conformance
launching scenarios hold "No version named" (change@6, `main` at
`propose`, `flume/change@6`), "change@5 named", the identity status
names and "A version flume does not hold" (`change@7` refused naming 1
to 6). The engine's scenarios pass.

**running-through.**
- *change@5 codes its change with one agent*: "A bare change runs
  change@5 through" is held by a repository whose lock records
  `flume/change@5`.
- *change@6 runs its change through propose, apply and verify*: held
  by the scenario of a bare change in a repository that locks nothing,
  each of `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1`
  started once and the place submitted once, after verify. The
  walkthrough of 3.2 holds it under the stand-in.
- *change@6 goes back to apply within one bound*: each of its six
  scenarios is a fix-round scenario of the engine's suite, which
  passes.

The site's `kinds.mdx` and `agent-settings.md` name change@6 as the
newest change, as task 3.3 gives.

## Outcome

The whole checks pass, OpenSpec's checks pass, the change archives
cleanly into a copy of the specs, and every requirement and scenario of
its specs is met by the work. The change is archived.
