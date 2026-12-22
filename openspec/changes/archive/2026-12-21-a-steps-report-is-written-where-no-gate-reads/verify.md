# Verify

The change at `14ddcc48f`, on
`change/a-steps-report-is-written-where-no-gate-reads`, against its base
`bolt/flume-follows-each-agent-by-one-observation` at `b396278`.

**Outcome: the checks pass and the work holds. The change is archived.**

## The gate's checks

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once
with no command after it: 59 tasks completed (27 cached), then
`site:build` again, which sluice had replayed with no result of its own,
2 tasks completed. sluice's exit was 0: "passed: 58 tasks (26 replayed)",
"recorded 32 results under their keys for 14ddcc4". The place held
exactly its head throughout the run, and this report was written after
it ended.

The tasks run: the format and lint of `events`, `host-socket`, `seams`,
`core`, `fakes`, `conformance` and `flume`, and their tests;
`events:schema-generated`, `host-socket:schema-generated`,
`conformance:coverage`, `conformance:calls` and `flume:calls`;
`models:typecheck`; `nix:format`, `nix:lint`, `nix:typecheck` and
`nix:test`; `plugin-claude`'s format, typecheck, engine types, test and
validate; `plugin-herdr`'s lint, manifest and test; `site:install` and
`site:build`; and `root`'s format, lint, fence, hooks, layers, targets,
versions, release, marketplace, specs, changes, commits and toolchain,
with the cases of lint, targets, versions, release and changes.

Among the tests the run passed are those the tasks name:

- `launch::tests::a_report_lies_in_the_places_own_folder` (`core:test`).
- `the_engine_passes_its_scenarios` and
  `the_fake_kinds_pass_the_kinds_scenarios` (`conformance:test`).
- `built_in::the_hashes_recorded`, and in `kinds_weir`:
  `flumes_own_kinds_are_built_in`, `flumes_own_as_packages`,
  `each_versions_prompts_are_its_own`,
  `change_12s_verify_writes_nothing_inside_the_place_while_the_checks_run`,
  `change_12s_propose_and_apply_are_change_11s`,
  `a_bare_change_runs_change_11_where_its_lock_records_it`,
  `the_newest_own_prompts_say_their_one_way_to_ask`,
  `flumes_newest_own_kinds_give_full_from_the_kind` and
  `no_prompt_of_flumes_own_asks_to_submit`; and
  `profiles::kinds::weir::tests::no_own_kind_tells_an_agent_to_call_a_remote`
  (`flume:test`).
- `root:changes`: "2 open, each valid under openspec validate --strict".
- `site:build`: 18 pages built, every internal link valid.

`plugin-claude:validate` printed the plugin directory's checks, a missing
README and a missing icon, which it says "do not change the result
below". This change touches nothing under `plugins/`.

Task 5.1's walkthrough, `a_bare_change_runs_propose_apply_and_verify`
under `--features tools`, is in the `check-tools` layer, which no gate
runs, and this stage ran no wider layer. Its diff (`9c9171fee`) asserts
`flume/change@12` and version 12, and the module's comment names
change@12.

## OpenSpec

- `openspec validate a-steps-report-is-written-where-no-gate-reads --strict`:
  "Change 'a-steps-report-is-written-where-no-gate-reads' is valid".
- `openspec instructions apply --change a-steps-report-is-written-where-no-gate-reads --json`:
  state `all_done`, 15 of 15 tasks complete, none remaining.

## The specs against the work

### launching

- **A report that lies outside the place's own folder is refused.**
  `reports_lie_in_the_own_folder` (`crates/flume-core/src/launch.rs`)
  passes a `report:<path>` only where it starts `{{state}}/` and its rest
  is not empty, does not start `/` and holds no `..` part, and passes
  every other form. `Engine::runs` calls it for each stage of a simple
  kind, naming the kind and the stage, and the base place's fix kind is
  judged by `Engine::runs` too. `chart_stage_runs` calls it for each
  stage-template state, naming the state. The refusal names the path,
  `report:{{state}}/<path>` and "no gate reads it". Scenarios: "A report
  inside the place" (`a_report_inside_the_place`), "A statechart stage's
  report inside the place" (`a_statechart_stages_report_inside_the_place`),
  "A report that leaves the place's own folder"
  (`a_report_that_leaves_the_places_own_folder`, `{{state}}/../notes.md`
  and `{{state}}`) and "A committed report inside the place"
  (`a_committed_report_inside_the_place`). The scenarios that refuse a launch check
  that no place is made and no held state written (`nothing_made`,
  `refused_whole`).
- **A launch may name its kind's version.** `no_version_named` runs
  change@12, `change_11_named` runs change@11, the scenarios of change@10
  to change@1 are kept, and `a_version_flume_does_not_hold` refuses
  `change@13` naming the versions 1 to 12.

### stage-runs

- **A report is read in the place's own folder.**
  `a_report_in_the_places_own_folder` reads the path from the prompt's
  `{{report}}`, finds it under the place's own folder and outside the
  place, and the stage delivers with it.
  `a_place_launched_before_its_report_inside_it` rewrites a held state to
  `report:notes.md` and the stage delivers with the report inside the
  place. `Engine::report_path` (`start.rs`) keeps that branch, and its
  comment cites `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`.
- **A stage ends at its deliverable, read at one head.**
  `a_report_written_before_an_answer` delivers `report:{{state}}/notes.md`
  and writes it under the place's own folder.

### kinds-profile

- **change@12.** `own/change@12/` holds `kind.toml` at `version = 12`
  with a header of its own naming
  `a-steps-report-is-written-where-no-gate-reads`. Its propose and apply
  prompts are change@11's byte for byte (`cmp`). Its verify is
  change@11's with the paragraph and a blank line directly after the
  paragraph that runs `{{checks}}`, word for word as design decision 3
  gives it. `OWN_HASHES` holds 16 entries, change@12 among them.
- **flume's own three kinds and their prompts**, **change@9**,
  **change@10** and **change@11**: the kinds read are change@1 to
  change@12, change@6 to change@12 the statechart kinds, and each
  scenario that names "a flume that holds change@1 to change@12" runs
  over `world_with_every_own_version`.

### running-through

- `a_bare_change_runs_change_12_through` runs change@12 for a bare change
  in a repository that locks nothing, and
  `a_bare_change_runs_change_11_through` runs change@11 where the lock
  records it.

### kind-sources

- `a_file_taking_flumes_name` has the host's `flume.toml` hold
  `change@13`, runs flume's own change@2, and refuses
  `flume/change@13` naming the versions flume holds.

### The site

The kinds guide names `flume/change@1` to `flume/change@12`, a bare name
taking `change@12`, and what change@12 adds. Its deliverables table gives
`report:{{state}}/<path>` and the refusal. `reference/configuration.md`
and `reference/prompt-parts.md` give `report:{{state}}/<path>` alone.

## Boom

The invariant `a-steps-report-is-written-where-no-gate-reads`, design
decision 5, is proposed in Boom (`d42ca438047e`, entry 7591), binding
flume, and waits for the person's acceptance.
