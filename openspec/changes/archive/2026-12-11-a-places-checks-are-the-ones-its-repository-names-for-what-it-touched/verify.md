# Verify: a-places-checks-are-the-ones-its-repository-names-for-what-it-touched

Verified on `change/a-places-checks-are-the-ones-its-repository-names-for-what-it-touched`
at `41bb65746`, cut from `bolt/a-piece-runs-only-its-own-checks` at
`0c3cdad80`.

## The checks

`devenv shell -- sluice exec bolt/a-piece-runs-only-its-own-checks`
was run once, as CLAUDE.md names the gate's checks for a change's verify
stage. sluice ran the `check-static` tasks that the worktree's changes
since `0c3cdad` affect: 12 tasks, all passed, exit 0, and their results
recorded under their keys for `41bb657`.

| project | tasks |
|---|---|
| `seams` | `format`, `lint` |
| `core` | `format`, `lint` |
| `fakes` | `format`, `lint` |
| `conformance` | `format`, `lint` |
| `flume` | `format`, `lint` |
| `root` | `format` |
| `nix` | `typecheck` |

The site has no `check-static` task. `root:format` (treefmt) covers its
pages. Nothing was fixed and nothing was run a second time.

## OpenSpec

- `openspec instructions apply --change a-places-checks-are-the-ones-its-repository-names-for-what-it-touched --json`
  reads `state: all_done`: 24 of 24 tasks done (1.1 to 1.5, 2.1 to 2.3,
  3.1 to 3.16).
- `openspec validate a-places-checks-are-the-ones-its-repository-names-for-what-it-touched --strict`
  says "Change ... is valid", exit 0.

## Requirements and scenarios against the work

| spec | requirement / scenario | where the work meets it |
|---|---|---|
| seam-contracts | The merge queue's checks / Checks formed for two bases | `MergeQueue::checks` in `flume-seams/src/merge_queue.rs`. The scenario "merge queue: checks are one command naming the place's own base, formed with no submission" in `flume-conformance/src/seams/merge_queue.rs`: one line each, the two differing only in the base, and no submission read for either branch |
| merge-queue-profile | sluice's checks are `sluice exec <base>` / A place on a bolt | `Sluice::checks` gives `sluice exec <base>`. `a_places_checks_are_sluice_exec_its_base` finds `sluice exec bolt/a-piece` with no ask logged and no `sluice` command run |
| seam-fakes | The fake merge queue gives its checks / The fake's checks asked | `FakeMergeQueue::checks` gives `queue-checks <base>` and logs nothing. `the_fakes_checks_name_the_base_and_log_nothing` finds `queue-checks main`, an empty log and no submission |
| stage-runs | A prompt's checks are its merge queue's / Checks filled from the fake merge queue, No merge queue bound | `PromptPart::Checks`, filled in `flume-core/src/start.rs` from the bound merge queue for a place with a branch. It is in the `NO_BRANCH` parts of `standing_role.rs`. Unit test `a_prompts_checks_are_its_merge_queues`. Conformance `checks_filled_from_the_fake_merge_queue` and `no_merge_queue_bound`: refused naming `checks`, no agent opened |
| kinds-profile | flume's own three kinds and their prompts / The kinds built in, Each version's prompts are its own | `own/change@7/` and its entry in the `OWN` list. `flumes_own_kinds_are_built_in` and `each_versions_prompts_are_its_own`. Conformance `seams/kinds.rs` `OWN` holds change@1 to change@7, and the statechart kinds are change@6 and change@7 |
| kinds-profile | change@7 is change@6 whose prompts ask for the merge queue's checks / change@7 read, Its prompts name no merge queue, A place launched at change@6 keeps it | `kind.toml` is change@6's at `version = 7` with its comments. `change_7_is_read_as_a_statechart_kind` compares states, transitions, agents, deliverables and send-back limits with change@6's, and finds `{{checks}}` in each prompt and no `sluice`. `a_place_launched_at_change_6_keeps_it` |
| kinds-profile | change@7's verify runs the merge queue's checks once / verify's prompt runs the checks once, verify archives or stops short | `prompts/verify.md`. `change_7s_verify_prompt_runs_the_merge_queues_checks_once` finds `queue-checks main` once, nothing after it, no "whole checks" and no call logged. `change_7s_verify_prompt_archives_or_stops_short` finds checks, then report, then archive, in that order |
| kinds-profile | change@7's propose and apply give no task the merge queue's checks / propose's tasks, apply's checks, apply sent back | `prompts/propose.md` and `prompts/apply.md`. `change_7s_propose_prompt_gives_no_task_the_checks`, `change_7s_apply_prompt_runs_only_its_tasks_checks` and `change_7s_apply_prompt_sent_back_merges_and_undoes_an_archive` |
| kind-sources | flume's own kinds are packages whose content never changes / The hashes recorded | `OWN_HASHES` in `tests/profiles/built_in.rs` records `flume/change@7` and leaves every other hash unchanged |
| kind-sources | A lock of flume's own at another hash | Not changed by this change, and its scenario is kept |
| launching | A launch may name its kind's version / No version named, change@6 named, A version flume does not hold, and the rest | `engine/launching.rs`: `no_version_named` runs change@7, `change_6_named` runs change@6, `a_version_flume_does_not_hold` refuses `change@8` naming 1 to 7, and `the_identity_status_names` covers change@1 to change@7 |
| running-through | change@6 runs its change through... / A bare change runs change@6 through | `a_bare_change_runs_change_6_through` runs under a lock that records `flume/change@6` |
| running-through | change@7 runs its change through as change@6 does / A bare change runs change@7 through, A change@7 verify finding goes back to apply | `a_bare_change_runs_change_7_through`: one submission after verify, `queue-checks main` in verify's prompt and no checks call logged. `change_7s_verify_finding_goes_back_to_apply` |

The site documents the work in `reference/prompt-parts.md` (the
`{{checks}}` row), `guides/kinds.mdx` (change@7 is the newest, and what
its stages run) and `guides/agent-settings.md` (change@4 to change@7 run
in `full`). The walkthrough `a_bare_change_runs_propose_apply_and_verify`
expects `flume/change@7`.

Each test that the tasks name exists where its task says. The gate runs
no tests, so this stage ran none of them. Each task's own check was run
by apply when it ticked the task. Task 1.5 records that the sluice
profile's scenario "merge queue: a merge queue that cannot be read says
so" also fails on the base `bd7bc9e12`, so that failure comes from
outside this change.

## Claims

The work cites
`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`,
which Boom holds. It also cites
`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`,
which is still proposed in Boom, as the proposal says.

## Outcome

The checks pass and the work holds. The change is archived with
`openspec archive a-places-checks-are-the-ones-its-repository-names-for-what-it-touched --yes`.
