# Verify

The verify stage's report on `change/flume-asks-sluice-host-for-each-base-that-it-cuts-from` at `b75f352`, cut from `bolt/flume-takes-each-base-from-sluice-host`.

## Checks

`sluice exec bolt/flume-takes-each-base-from-sluice-host` ran one time with no command. It exited 0: 27 tasks passed, and their results are recorded under their keys for `b75f352`. Among them:

- `conformance:calls`: `reads_under_load_call_no_remote` passed.
- `flume:calls`: 5 passed: `a_bolt_the_copy_lacks_is_unlanded_with_no_call`, `the_git_fetchers_launches_within_a_floor_call_once`, `a_launchs_record_of_the_default_branch_calls_once`, `the_sluice_fetcher_calls_no_remote` and `reads_of_status_settles_wakes_and_offers_call_no_remote`.
- `root:fence`: the cases of all 8 rules passed, and the scan found no call outside the files the rules list.
- `root:lint` (licenses ok), `nix:typecheck`, `events:schema-generated`, and the format and lint tasks of the projects that the head touched.

## OpenSpec

- `openspec instructions apply --change flume-asks-sluice-host-for-each-base-that-it-cuts-from --json`: state `all_done`, 23 of 23 tasks done.
- `openspec validate flume-asks-sluice-host-for-each-base-that-it-cuts-from --strict`: valid.

## Requirements and scenarios of the change's specs

Each test that a scenario or a task names is in the tree. `the_record_of_the_default_branch_is_a_call_to_a_remote`, which task 5.1 removes, is not in the tree.

| Spec | Requirement | Where the work holds it |
|---|---|---|
| fetcher-profile | The sluice fetcher reads a head through sluice host's refresh; refuses a sluice host it cannot ask; records a default branch through sluice host | `crates/flume/src/profiles/fetcher/sluice/`. Tests: `the_head_is_asked_of_sluice_host_as_a_refresh`, `a_sluice_host_before_0_129_0_is_asked_no_head`, `no_sluice_host_refuses_the_head`, `the_default_branch_is_recorded_by_a_refresh_of_origin` |
| fetcher-profile | The sluice fetcher calls no remote | `the_sluice_fetcher_calls_no_remote` (gate, `flume:calls`) |
| fetcher-profile | The git fetcher fetches at a launch alone; its launches within one floor make one call; it records the default branch with its one fetch; it gives the age of its fetch | `crates/flume/src/profiles/fetcher/git/`. Tests: `a_launch_fetches_and_the_other_acts_read_the_copy`, `a_refused_fetch_stands_for_its_floor`, `a_launch_waits_for_the_fetch_in_flight`, `the_git_fetchers_copies_are_its_record`, and in the gate `the_git_fetchers_launches_within_a_floor_call_once` and `a_launchs_record_of_the_default_branch_calls_once` |
| seam-contracts | One interface per seam; The base, a change's location and a place's folder; The fetcher seam reads a head for an act | `crates/flume-seams/src/fetcher.rs`, `MergeQueue::base_lives`. Tests: `the_fake_fetcher_passes_the_fetcher_scenarios`, `the_git_fetcher_passes_the_fetcher_scenarios` |
| seam-fakes | The fake fetcher answers from the fake git and logs each ask | `crates/flume-fakes/src/fetcher.rs`. Tests: `the_fake_fetcher_answers_from_the_fake_git`, `a_base_the_fake_merge_queue_scripts_lives_on_its_remote` |
| merge-queue-profile | Where sluice lands a base is read with no call | `base_lives` reads the policy from the copy, and `base_revision` is gone. Test: `where_a_base_lives_is_read_with_no_call` |
| launching | A place is cut where its base's current revision lives; A launch records the default branch its copy lacks; Each act reads its base through the host's fetcher | `crates/flume-core/src/launch.rs`, `standing_role.rs`, `base.rs`, `take.rs`. Tests: `an_engine_with_no_fetcher_reads_no_base`, `a_launch_takes_the_branch_the_copy_names_after_its_record`; the conformance scenario `acts: each act asks the fetcher once for its base` |
| history-and-host | Each git call goes through the child call; A call to a remote stops at the family's limit; three requirements REMOVED | `Git::fetch_remote` at `TRY_FOR`. `fetch_branch`, `remote_holds` and `record_default_branch` are gone. Tests: `a_git_call_runs_in_its_own_group_with_its_record`, `only_a_call_to_a_remote_has_a_limit`, `a_fetch_past_its_limit_is_ended_whole` |
| git-reads | git runs only for an act or a call to a remote | No `git ls-remote` is under `crates/*/src`. Test: `reads` |
| place-status | Status gives the age of the copy | Test: `a_repository_that_binds_no_queue_gives_the_fetchers_copies` |
| host-configuration | The managed layer names the host's fetcher | Test: `the_hosts_fetcher_is_the_managed_layers` |
| host-module | settings declares the host's fetcher | `nix/modules/options.nix` `host.fetcher`; `nix/tests/` render it set and unset |
| the-gate | The gate counts the calls to a remote | `conformance:calls` and `flume:calls` passed in this gate |
| the-gate | Each test's git reaches only the remotes the tests make | The sluice fetcher's tests and the tests' `git` in `crates/flume/src/git.rs` run git through `git_fence::fenced`. The fetches of this change's tests go through `Repository::fetch` and `fetched`, in the files the fence lists. `a_tests_git_reaches_only_the_remotes_the_tests_make` makes flume's own `fetch_remote` of a `github` remote. `root:fence` passed |

`devenv.nix` pins sluice 0.129.0. The pages give `[host] fetcher`.

## What falls short

The change's own deltas hold. But the archive leaves requirements of `openspec/specs` that name the reads this change removes, and the work does not meet them. An archive on `b75f352`, run in a scratch copy of `openspec/`, wrote these specs as follows:

1. **seam-contracts, "The merge queue seam reads the copy".** It says "`base_revision` SHALL stay the read of an act alone: a launch's base, a launch from a take, a submit and a take". The work removes `MergeQueue::base_revision`, and each act reads its base through `Fetcher::head`. The requirement's scenario "The calls of reads under load" says "the fakes log no `origin_branch` and no `base_revision`". The fakes no longer have those reads. `crates/flume-conformance/src/engine/calls.rs` counts the fake fetcher's `head` and `record_default_branch`. The change's seam-contracts delta does not modify this requirement.
2. **seam-contracts, "Git's history records the default branch for a launch alone".** It says "Git's history SHALL give the record of a repository's default branch". Its scenario "The history's record" runs the history scenarios "against the fake history and against git". The work removes `History::record_default_branch`, and the history scenarios no longer hold the record. The fetcher records the default branch now, as fetcher-profile and launching say. No test runs this scenario.
3. **launch-offers.** Three scenarios name logs that the fakes no longer write: "An offer's decision reads the copy" / "An offer waiting for room" ("the fakes log no `base_revision` and no `origin_branch`"), "A host decides an offer from its copy" / "A decision reads the copy" ("the fakes log no `origin_branch` and no `base_revision`"), and "An offer's decision records no default branch" / "A decision over a copy that names no default branch" ("no `record_default_branch`, no `origin_branch` and no `base_revision`"). `crates/flume-conformance/src/engine/launch_offers.rs` counts the fetcher's `head` and `record_default_branch`.
4. **base-places, "Status says what a base place waits on" / "Waiting on its places".** It says "with no `base_revision` asked". `crates/flume-conformance/src/engine/base_places.rs` counts the fetcher's `head`.
5. **A minor item, not a spec: `.config/ast-grep/rules/git-remote-calls.yml`.** The comment on `crates/flume/src/git.rs` in the Rust rule's `ignores` says that the file makes "the fetch of a branch where its merge queue lands it, the listing of whether the remote holds it, and the fetch that records a repository's default branch". After this change, git.rs makes one call: the git fetcher's `fetch_remote` at a launch.

Items 1 to 4 need MODIFIED requirements in the change's deltas for `seam-contracts`, `launch-offers` and `base-places`. Each requirement must name the fetcher's `head` and `record_default_branch` asks in place of `base_revision` and `origin_branch`. For item 2, the requirement must also move or go: the change's own fetcher-profile and launching requirements already hold the record.

## Outcome

The checks pass. The work falls short of the specs that the archive would write, so the change is not archived. It goes back to its apply stage.
