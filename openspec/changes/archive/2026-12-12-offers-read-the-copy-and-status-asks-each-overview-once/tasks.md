# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on.

## 1. The specs

- [x] 1.1 The delta specs of `history-and-host`, `seam-contracts`, `merge-queue-profile`, `place-status` and `launch-offers` hold each requirement within OpenSpec's bound as the archive writes it. Check: `sluice exec <base> -- moon run root:changes`.

## 2. The walkthrough and the conflict's base

- [x] 2.1 `a_bare_change_runs_propose_apply_and_verify` in `crates/flume/tests/profiles/tools/walkthroughs.rs` expects `flume/change@8` at version 8. Check: `sluice exec <base> -- cargo check -p flume --tests`.
- [x] 2.2 The sluice profile's outcome reads a conflict's base with `base_held` alone, and `base_at` goes (design 2). Check: `sluice exec <base> -- cargo clippy -p flume --all-targets -- -D warnings`.

## 3. One read of a repository

- [x] 3.1 The merge queue seam gives `read_repository` and `RepositoryRead`, its default reading no submission with no branch asked, and `a_repository_is_read_with_its_copies_and_only_the_branches_asked` in `crates/flume-fakes/tests/fakes.rs` holds the `seam-contracts` scenario "A repository's read with no branch" (design 1). Check: `sluice exec <base> -- cargo test -p flume-fakes --test fakes a_repository_is_read`.
- [x] 3.2 The sluice profile answers `read_repository` from one ask of sluice host's overview, and `a_repositorys_submissions_and_copies_are_read_from_one_overview` in `crates/flume/tests/profiles/merge_queue_sluice_documents.rs` holds the `merge-queue-profile` scenario "A repository read once" (design 1). Check: `sluice exec <base> -- cargo test -p flume --test profiles merge_queue_sluice_documents`.
- [x] 3.3 Status reads each repository with `read_repository` once, and the conformance scenario "A bolt's copy and its age" holds the `place-status` scenario (design 1). Check: `sluice exec <base> -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 4. The default branch's words

- [x] 4.1 `History::default_branch` gives git's words where the repository names none, and a wake, a standing role's checkout and an offer give them; `the_default_branch_is_the_remotes` in `crates/flume/tests/host.rs` holds the `history-and-host` scenario "The default branch is the remote's" (design 3). Check: `sluice exec <base> -- cargo test -p flume --test host the_default_branch_is_the_remotes`.

## 5. An offer's decision reads the copy

- [x] 5.1 The history gives `origin_branch_held`, and the history scenario and `the_branch_at_origin_held_is_the_copys` in `crates/flume/tests/host.rs` hold the `history-and-host` scenarios (design 4). Check: `sluice exec <base> -- cargo test -p flume --test host -- history the_branch_at_origin_held`.
- [x] 5.2 `resolve_launch` takes `Resolving`, and an offer's decision reads its base from the copy, so the conformance scenario `calls`, with an offer waiting for room, fails with 100 calls where 0 was due before and passes after (design 4, 5). Check: `sluice exec <base> -- cargo test -p flume-conformance --test calls`.

## 6. The counts

- [x] 6.1 The count over the fakes drives a status of the repository and a decision of the drive's offers at each round, and holds the `seam-contracts` scenario "The calls of reads under load" and the `launch-offers` scenario "An offer waiting for room" (design 5). Check: `sluice exec <base> -- cargo test -p flume-conformance --test calls`.
- [x] 6.2 The count over real git, `reads_of_status_settles_wakes_and_offers_call_no_remote`, drives the sluice profile's `base_held` and the history's `origin_branch_held` of `main` in each clone, and holds the `history-and-host` scenario "The held branch read with no call" (design 5). Check: `sluice exec <base> -- cargo test -p flume --test calls`.
