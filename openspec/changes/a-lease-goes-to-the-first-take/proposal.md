# Proposal

## Why

boomdrive-design found, after batch 204, that flume's `leases` table keeps the last take of a lease while the cloud's broker keeps the first. `crates/flume/src/profiles/drive/livestore.rs` materializes `v1.LeaseTaken` with `insert or replace`, so where two hosts take one lease, a host's copy of the store names the later host as the holder. The cloud's `planning/reads.ts` `take()` keeps the first. The proposed claim `a-lease-goes-to-the-first-take-in-the-stores-order` says a lease goes to the first take in the order of Flume's store, which the cloud fixes, that a later take holds nothing in any copy, and that the broker and every machine name the same holder (`one-host-at-a-time-holds-a-launchs-numbered-lease`).

The fold that flume host decides from already reads the first take, and a host launches only from its take that its copy reads first in the settled order. The scenarios show a take settled second launching nothing, but no scenario shows a take settled first launching while another host's take follows it.

## What Changes

- **The `leases` table keeps the first take.** `v1.LeaseTaken` takes its row only where no take of its launch's lease holds one. A later take of the same lease changes no row. A sync's rebase replays the log in the store's settled order, so the row is the first take there.
- **A test shows the table in the store's order.** A store of `local`, whose log is its settled order, holds another host's take of a lease and then the host's own. The wait's rows name the other host's take, and the same after an opening.
- **A scenario shows the first of two takes launching.** With the fake drive store, the host's take settles first and another host's take of the same lease follows it. The host launches one place under its own take.

## Capabilities

### New Capabilities

### Modified Capabilities

- `drive-store-profile`: a requirement that the `leases` table keeps the first take of each lease in the store's order.
- `launch-offers`: the scenario "The first of two settled takes", where the host's take is the first that the store's settled order gives, and another host's take follows it.

## Impact

- `crates/flume/src/profiles/drive/livestore.rs`: the materializer of `v1.LeaseTaken`.
- `crates/flume/tests/profiles/drive_livestore.rs`: the test `the_leases_table_keeps_the_first_take_of_each_lease`.
- `crates/flume-conformance/src/engine/launch_offers.rs`: the scenario `the_first_of_two_settled_takes_launches_its_place`.
- No seam, no event, no schema version and no page changes. The `leases` table is a table that the store makes again from its log, so a store that holds the last take today holds the first once it materializes again.
