# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The specs

- [x] 1.1 The delta specs of `drive-store-profile` and `launch-offers` hold each requirement within OpenSpec's bound as the archive writes it. Check: `devenv shell -- moon run root:changes`.

## 2. The leases table

- [x] 2.1 The test `the_leases_table_keeps_the_first_take_of_each_lease` in `crates/flume/tests/profiles/drive_livestore.rs` holds the `drive-store-profile` scenarios "Two takes of one lease in a store of local" and "Two takes read again after an opening". Before 2.2 it fails on the lease's row naming the host's own take. Check: `devenv shell -- cargo test -p flume --test profiles the_leases_table_keeps_the_first_take_of_each_lease`.
- [x] 2.2 The materializer of `v1.LeaseTaken` in `crates/flume/src/profiles/drive/livestore.rs` inserts its row with `on conflict ("launch", "lease") do nothing` (design 1). Check: as 2.1.

## 3. The launch

- [x] 3.1 The engine scenario `the_first_of_two_settled_takes_launches_its_place` in `crates/flume-conformance/src/engine/launch_offers.rs` holds the `launch-offers` scenario "The first of two settled takes" over the fake drive store (design 2). Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
