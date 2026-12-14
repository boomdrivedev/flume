# Verify

The verify stage's report on `change/flume-asks-sluice-host-for-each-base-that-it-cuts-from` at `ae8fe5f`, cut from `bolt/flume-takes-each-base-from-sluice-host`.

## Checks

`sluice exec bolt/flume-takes-each-base-from-sluice-host` ran one time with no command. It exited 0: 27 tasks passed (19 replayed), and sluice recorded 8 results under their keys for `ae8fe5f`. Among them:

- `conformance:calls`: `reads_under_load_call_no_remote` passed.
- `flume:calls`: 5 passed: `a_bolt_the_copy_lacks_is_unlanded_with_no_call`, `the_git_fetchers_launches_within_a_floor_call_once`, `a_launchs_record_of_the_default_branch_calls_once`, `the_sluice_fetcher_calls_no_remote` and `reads_of_status_settles_wakes_and_offers_call_no_remote`.
- `root:fence`: the cases of all 8 rules passed, and the scan found no call outside the files the rules list.
- `root:lint`, `nix:typecheck`, `events:schema-generated`, and the format and lint tasks of the projects that the head touched.

## OpenSpec

- `openspec instructions apply --change flume-asks-sluice-host-for-each-base-that-it-cuts-from --json`: state `all_done`, 26 of 26 tasks done.
- `openspec validate flume-asks-sluice-host-for-each-base-that-it-cuts-from --strict`: valid.
- An archive on `ae8fe5f` in a scratch copy of `openspec/` applied 15 added, 17 modified and 4 removed requirements, and `openspec validate --specs --strict` passed all 79 specs it wrote. No spec it wrote names `base_revision`, `origin_branch`, `fetch_branch`, `remote_holds` or a record of the default branch by Git's history. `record_default_branch` stays only as the fetcher's ask.

## Requirements and scenarios of the change's specs

Each test that a scenario or a task names is in the tree. `the_record_of_the_default_branch_is_a_call_to_a_remote`, which task 5.1 removes, is not in the tree, and no `fn origin_branch` remains.

| Spec | Requirement | Where the work holds it |
|---|---|---|
| fetcher-profile | The sluice fetcher reads a head through sluice host's refresh; refuses a sluice host it cannot ask; records a default branch through sluice host | `crates/flume/src/profiles/fetcher/sluice/`. Tests: `the_head_is_asked_of_sluice_host_as_a_refresh`, `a_sluice_host_before_0_129_0_is_asked_no_head`, `no_sluice_host_refuses_the_head`, `the_default_branch_is_recorded_by_a_refresh_of_origin` |
| fetcher-profile | The sluice fetcher calls no remote | `the_sluice_fetcher_calls_no_remote` (gate, `flume:calls`) |
| fetcher-profile | The git fetcher fetches at a launch alone; its launches within one floor make one call; it records the default branch with its one fetch; it gives the age of its fetch | `crates/flume/src/profiles/fetcher/git/`. Tests: `a_launch_fetches_and_the_other_acts_read_the_copy`, `a_refused_fetch_stands_for_its_floor`, `a_launch_waits_for_the_fetch_in_flight`, `the_git_fetchers_copies_are_its_record`, and in the gate `the_git_fetchers_launches_within_a_floor_call_once` and `a_launchs_record_of_the_default_branch_calls_once` |
| seam-contracts | One interface per seam; The base, a change's location and a place's folder; The fetcher seam reads a head for an act | `crates/flume-seams/src/fetcher.rs`, `MergeQueue::base_lives`. Tests: `the_fake_fetcher_passes_the_fetcher_scenarios`, `the_git_fetcher_passes_the_fetcher_scenarios` |
| seam-contracts | The merge queue seam reads the copy | `reads_under_load_call_no_remote` in `crates/flume-conformance/src/engine/calls.rs` counts the fake fetcher's `head` and `record_default_branch` over 100 rounds (none), and the offer's `base_held` at each decision (100) |
| seam-contracts | REMOVED: Git's history records the default branch for a launch alone | `History` has no record; its count is launching's "The calls to a remote count each record of a default branch" |
| seam-fakes | The fake fetcher answers from the fake git and logs each ask | `crates/flume-fakes/src/fetcher.rs`. Tests: `the_fake_fetcher_answers_from_the_fake_git`, `a_base_the_fake_merge_queue_scripts_lives_on_its_remote` |
| merge-queue-profile | Where sluice lands a base is read with no call | `base_lives` reads the policy from the copy, and `base_revision` is gone. Test: `where_a_base_lives_is_read_with_no_call` |
| launching | A place is cut where its base's current revision lives; A launch records the default branch its copy lacks; Each act reads its base through the host's fetcher | `crates/flume-core/src/launch.rs`, `standing_role.rs`, `base.rs`, `take.rs`. Tests: `an_engine_with_no_fetcher_reads_no_base`, `a_launch_takes_the_branch_the_copy_names_after_its_record`; the conformance scenario `acts: each act asks the fetcher once for its base` |
| launching | The calls to a remote count each record of a default branch | `a_launch_over_a_copy_with_no_default_branch` in `calls.rs`: 0 records over 100 decisions, 1 at the first launch, 0 calls over 100 rounds, still 1 after the second launch |
| launch-offers | An offer's decision reads the copy; A host decides an offer from its copy; An offer's decision records no default branch | `reads_under_load_call_no_remote` (the offer waiting for room), `an_offers_decision_reads_the_copy` in `launch_offers.rs`, `a_decision_records_no_default_branch` and `a_lack_the_takes_launch_finds_ends_refused` in `default_branch.rs`, each counting the fake fetcher's asks |
| base-places | Status says what a base place waits on | `waiting_on_its_places` in `base_places.rs` clears the fetcher's log after the changes' launches and finds no `head` asked by the status |
| history-and-host | Each git call goes through the child call; A call to a remote stops at the family's limit; three requirements REMOVED | `Git::fetch_remote` at `TRY_FOR`. `fetch_branch`, `remote_holds` and `record_default_branch` are gone. Tests: `a_git_call_runs_in_its_own_group_with_its_record`, `only_a_call_to_a_remote_has_a_limit`, `a_fetch_past_its_limit_is_ended_whole` |
| git-reads | git runs only for an act or a call to a remote | No `git ls-remote` runs under `crates/*/src`. Test: `reads` |
| place-status | Status gives the age of the copy | Test: `a_repository_that_binds_no_queue_gives_the_fetchers_copies` |
| host-configuration | The managed layer names the host's fetcher | Test: `the_hosts_fetcher_is_the_managed_layers` |
| host-module | settings declares the host's fetcher | `nix/modules/options.nix` `host.fetcher`; `nix/tests/` render it set and unset |
| the-gate | The gate counts the calls to a remote | `conformance:calls` and `flume:calls` passed in this gate |
| the-gate | Each test's git reaches only the remotes the tests make | The sluice fetcher's tests and the tests' `git` in `crates/flume/src/git.rs` run git through `git_fence::fenced`. The fetches of this change's tests go through `Repository::fetch` and `fetched`, in the files the fence lists. `a_tests_git_reaches_only_the_remotes_the_tests_make` makes flume's own `fetch_remote` of a `github` remote. `root:fence` passed |

`devenv.nix` pins sluice 0.129.0. The pages give `[host] fetcher`. The comment on `crates/flume/src/git.rs` among the fence rule's `ignores` names its one call, `fetch_remote`, the git fetcher's fetch at a launch.

## Outcome

The checks pass, every task is done, the change validates, and the work meets every requirement and scenario of its specs and of the specs its archive writes. The change is archived.
