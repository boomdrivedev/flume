# Verify

The verify stage's report on `change/flume-asks-sluice-host-for-each-base-that-it-cuts-from` at `427d0fd`, cut from `bolt/flume-takes-each-base-from-sluice-host`.

## Checks

`sluice exec bolt/flume-takes-each-base-from-sluice-host`, run once with no command, exited 0: 26 tasks passed, their results recorded under their keys for `427d0fd`. Among them were `conformance:calls` and `flume:calls`:

- `conformance:calls`: `reads_under_load_call_no_remote` passed, with the scenario `acts: each act asks the fetcher once for its base` among its scenarios.
- `flume:calls`: 5 passed: `the_git_fetchers_launches_within_a_floor_call_once`, `a_launchs_record_of_the_default_branch_calls_once`, `the_sluice_fetcher_calls_no_remote`, `a_bolt_the_copy_lacks_is_unlanded_with_no_call` and `reads_of_status_settles_wakes_and_offers_call_no_remote`.

The rest were the format and lint tasks of the crates the head touched, `events:schema-generated` and `root:lint`.

## OpenSpec

- `openspec instructions apply --change flume-asks-sluice-host-for-each-base-that-it-cuts-from --json`: state `all_done`, 22 of 22 tasks done.
- `openspec validate flume-asks-sluice-host-for-each-base-that-it-cuts-from --strict`: valid.

## Requirements and scenarios

Each test that a scenario or a task names is in the tree, and `the_record_of_the_default_branch_is_a_call_to_a_remote`, which task 5.1 removes, is not.

| Spec | Requirement | Where the work holds it |
|---|---|---|
| fetcher-profile | The sluice fetcher reads a head through sluice host's refresh | `crates/flume/src/profiles/fetcher/sluice/mod.rs` `head`: `NoRemote` with no ask where the copy lacks the remote, else one `refresh`; exits 0, 1, 2 and 3 map to `At`, `Lacks`, `NoRemote` and `Refused` with the copy's age. Test: `the_head_is_asked_of_sluice_host_as_a_refresh` |
| fetcher-profile | The sluice fetcher refuses a sluice host it cannot ask | `answers_refresh` checks the hello against `LEAST_RELEASE` (0.129.0) before any ask. Tests: `a_sluice_host_before_0_129_0_is_asked_no_head`, `no_sluice_host_refuses_the_head` |
| fetcher-profile | The sluice fetcher records a default branch through sluice host | `record_default_branch`: a `refresh` of `origin` with no branch, or `Ok` with no ask where there is no `origin`. Test: `the_default_branch_is_recorded_by_a_refresh_of_origin` |
| fetcher-profile | The sluice fetcher calls no remote | It starts no process. Test: `the_sluice_fetcher_calls_no_remote` (gate, `flume:calls`) |
| fetcher-profile | The git fetcher fetches at a launch alone | `crates/flume/src/profiles/fetcher/git/mod.rs` `head`: the copy alone for `Move`, `Submit` and `Take`; `Git::fetch_remote` for `Launch`. Test: `a_launch_fetches_and_the_other_acts_read_the_copy` |
| fetcher-profile | The git fetcher's launches within one floor make one call | `fetched` takes a `flock` on `<state>/fetches/<id>.lock` and joins a fetch whose `last` began within `FLOOR` (10 s). A refusal stands for its floor. Tests: `the_git_fetchers_launches_within_a_floor_call_once` (gate), `a_refused_fetch_stands_for_its_floor`, `a_launch_waits_for_the_fetch_in_flight` |
| fetcher-profile | The git fetcher records the default branch with its one fetch | `record_default_branch` makes the same joined fetch. It is refused with git's words and `Reader::set_head()`'s command. Test: `a_launchs_record_of_the_default_branch_calls_once` (gate) |
| fetcher-profile | The git fetcher gives the age of its fetch | `copies` reads the record with no call. Test: `the_git_fetchers_copies_are_its_record` |
| seam-contracts | One interface per seam | `crates/flume-seams/src/fetcher.rs` `trait Fetcher`. No tool is named outside `profiles`: a search of the seams, the core and the fakes for `sluice` as a word found none |
| seam-contracts | The base, a change's location and a place's folder | `MergeQueue::base_lives`, `BaseLives`. Conformance: `crates/flume-conformance/src/engine/launching.rs` ("No base revision readable"), `seams/merge_queue.rs` ("a base the merge queue lands not") |
| seam-contracts | The fetcher seam reads a head for an act | `crates/flume-conformance/src/seams/fetcher.rs`. Tests: `the_fake_fetcher_passes_the_fetcher_scenarios`, `the_git_fetcher_passes_the_fetcher_scenarios` |
| seam-fakes | The fake fetcher answers from the fake git and logs each ask | `crates/flume-fakes/src/fetcher.rs`. Tests: `the_fake_fetcher_answers_from_the_fake_git`, `a_base_the_fake_merge_queue_scripts_lives_on_its_remote` |
| merge-queue-profile | Read, base and the place's data; A base sluice lands not; Where sluice lands a base is read with no call | The sluice profile's `base_lives` reads the policy from the copy, and `base_revision` is gone. Test: `where_a_base_lives_is_read_with_no_call` |
| launching | A place is cut where its base's current revision lives | `crates/flume-core/src/launch.rs` `base_now` and `where_lives`: on the queue's remote through the fetcher, else `origin` through it, else the host's own branch |
| launching | A launch records the default branch its copy lacks | `launch_default_branch` reads the copy, then makes one `record_default_branch` ask, then `decided_branch`. Tests: `a_launch_takes_the_branch_the_copy_names_after_its_record`; conformance `engine/default_branch.rs` ("A record that sets no default branch" among its scenarios) |
| launching | Each act reads its base through the host's fetcher | `HeadFor::Launch` in `launch.rs`, `Move` in `standing_role.rs`, `Submit` in `base.rs`, `Take` in `take.rs`. An engine with no fetcher refuses. Tests: `an_engine_with_no_fetcher_reads_no_base`; conformance `each_act_asks_the_fetcher_once` asserts the five heads in order: launch, launch, move, take, submit |
| history-and-host | Each git call goes through the child call; A call to a remote stops at the family's limit; three requirements REMOVED | `Git::fetch_remote` runs through `reach` at `TRY_FOR`. `fetch_branch`, `remote_holds` and `record_default_branch` are gone, and `GitHistory` makes no call to a remote. Tests: `a_git_call_runs_in_its_own_group_with_its_record`, `only_a_call_to_a_remote_has_a_limit`, `a_fetch_past_its_limit_is_ended_whole` |
| git-reads | git runs only for an act or a call to a remote | No `git ls-remote` remains under `crates/*/src`. The tools tests' own `ls-remote` calls in `merge_queue_sluice.rs` only check what landed on `origin`. Each base those tests read goes through the sluice fetcher. Test: `reads`, through the sluice fetcher under the counting `git` |
| place-status | Status gives the age of the copy | Where the binding names no merge queue, status gives `Fetcher::copies`. Tests: `a_repository_that_binds_no_queue_gives_the_fetchers_copies`; conformance `engine/place_status.rs` ("A repository that binds no merge queue") |
| host-configuration | The managed layer names the host's fetcher | `crates/flume/src/host/config.rs` `fetcher_of` reads the managed layer alone. `crates/flume/src/profiles.rs` `fetcher_profile` refuses another word, naming `host.fetcher`, `sluice` and `git`. Test: `the_hosts_fetcher_is_the_managed_layers` |
| host-module | settings declares the host's fetcher | `nix/modules/options.nix` `host.fetcher`. `nix/tests/options.nix` has "The host's fetcher", set and unset |
| the-gate | The gate counts the calls to a remote | `conformance:calls` and `flume:calls` ran in this gate and passed |

The pages give `[host] fetcher` (`site/src/content/docs/reference/configuration.md`, `guides/merge-queue.md`). `devenv.nix` pins sluice 0.129.0, and the sluice profile's module doc names that release.

## Notes

- The git fetcher's fetch gives its refspec as `-c remote.<remote>.fetch=+refs/heads/*:refs/remotes/<remote>/*`. Design 7 wrote it as an argument of the command. Either way the fetch takes every branch, prunes, and sets `<remote>/HEAD` where it is unset with `followRemoteHEAD=create`, as fetcher-profile requires.
- A `[host] fetcher` word that names no profile, such as `"rsync"`, is read by `config.rs` and refused where `core_with` builds the host's fetcher, naming `host.fetcher`, `sluice` and `git`. A word of another type, such as `3`, is refused at the read. Design 2 places the refusal there.

## Outcome

The checks pass and the work holds the change's specs, so the change is archived.
