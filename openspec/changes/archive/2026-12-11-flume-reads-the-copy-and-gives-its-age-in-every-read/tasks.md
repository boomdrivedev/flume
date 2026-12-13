# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The specs

- [x] 1.1 The delta specs of `history-and-host`, `kinds-profile`, `merge-queue-profile`, `seam-contracts`, `place-status`, `base-places` and `the-gate` hold each requirement within OpenSpec's bound as the archive writes it. Check: `sluice exec <base> -- moon run root:changes`.

## 2. The counts, failing first

- [x] 2.1 The conformance scenario `calls` in `crates/flume-conformance/src/engine/calls.rs`, run alone by `crates/flume-conformance/tests/calls.rs`, holds the `seam-contracts` scenario "The calls of reads under load". Before section 3 it fails with 1,000 calls where 0 was due. Check: `sluice exec <base> -- cargo test -p flume-conformance --test calls`.
- [x] 2.2 The test `reads_of_status_settles_and_wakes_call_no_remote` in `crates/flume/tests/profiles/calls/main.rs` holds the `merge-queue-profile` scenario "Bolts read with no call" over three clones whose `origin` counts each `upload-pack`. Before section 3 it fails with 1,002 calls where 0 was due. Check: `sluice exec <base> -- cargo test -p flume --test calls`.

## 3. The reads of the copy

- [x] 3.1 `Git::default_branch` in `crates/flume/src/git.rs` reads `origin/HEAD` alone, with no `git ls-remote` and no fetch (design 1). The test `the_default_branch_is_the_remotes` in `crates/flume/tests/host.rs` holds the `history-and-host` scenario. Check: `sluice exec <base> -- cargo test -p flume --test host the_default_branch_is_the_remotes`.
- [x] 3.2 The weir profile's `read_binding` reads the binding held, and `default_revision` goes (design 2). The tests of `crates/flume/tests/profiles/kinds_weir.rs` hold the `kinds-profile` scenarios "Origin moved after the copy's last fetch" and "A bare repository's HEAD on a branch never made". Check: `sluice exec <base> -- cargo test -p flume --test profiles kinds_weir`.
- [x] 3.3 The merge queue seam gives `base_held` and `copies`, with `CopiesRead` and `RemoteCopy`, and the fake merge queue implements them, its copies set by a scenario (design 3, 5). Check: `sluice exec <base> -- cargo check -p flume-fakes`.
- [x] 3.4 The sluice profile gives `base_held` from the copy and `copies` from sluice host's overview, and reads a conflict's base with `base_held` (design 3, 4, 5). The tests of `crates/flume/tests/profiles/merge_queue_sluice_documents.rs` hold the `merge-queue-profile` scenarios "The copies of a repository" and "An overview with no copies", and `a_bolt_the_copy_lacks_is_unlanded_with_no_call` in `crates/flume/tests/profiles/calls/main.rs` holds "A bolt the copy lacks". Check: `sluice exec <base> -- cargo test -p flume --test profiles merge_queue_sluice_documents` and `sluice exec <base> -- cargo test -p flume --test calls`.
- [x] 3.5 The core reads a bolt's head for status and a conflict's base for a settle with `base_held` (design 4). The conformance scenarios hold the `base-places` scenario "Waiting on its places", and 2.1 and 2.2 pass. Check: `sluice exec <base> -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 4. The age in status

- [x] 4.1 Status gives `copies` with their age on each place, each checkout and each repository, asking each repository's merge queue once, and `flume status` prints each copy's age beside a place's base and head, a checkout and a repository's binding (design 6). The conformance scenarios in `crates/flume-conformance/src/engine/place_status.rs` hold the `place-status` scenarios "A bolt's copy and its age", "Copies that could not be read" and "A repository's copy", and `copies_are_printed_with_their_age` in `crates/flume/src/commands/print.rs` the printed lines. Check: `sluice exec <base> -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios` and `sluice exec <base> -- cargo test -p flume --lib copies_are_printed_with_their_age`.

## 5. The gate

- [x] 5.1 The tasks `conformance:calls` and `flume:calls` run the counts in `target/calls`, tagged `check-static` beside `check-fast`; `check-layers.sh` takes `calls` as a gate task; `.config/sluice.toml`'s comment and `CLAUDE.md`'s table say the count runs in the gate (design 7). Check: `sluice exec <base> -- moon run root:layers root:targets conformance:calls flume:calls`.
