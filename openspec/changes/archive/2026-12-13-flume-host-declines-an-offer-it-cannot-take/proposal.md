# Proposal

## Why

flume host decides each offer of each drive it serves, and names the first thing it lacks for an offer it cannot take. It commits that decline only to a store that speaks version 5 of flume's store, and `flume_events::SPOKEN` lists versions 1, 2 and 4. So no host declines anything, and the broker cannot say why a launch waits (`a-launch-is-offered-only-to-hosts-that-can-take-it@88844872a70a`).

The cloud's main now speaks version 5. Its commit `6f9a0aaa0` of 2026-12-12 adds `stores/flume/schema/v5/` at the tree `c2696d8c530f`, which is flume's `crates/flume-events/schema/v5/` byte for byte, and lists it in `flumeStore.versions`. The cloud speaks a version because its folder is in the cloud's schema (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`). A new version is listed in flume's commit that follows the cloud (`flume-commits-version-three-of-its-store-only-where-the-store-speaks-it@9ae1858e6a9b`). This change is that commit for version 5. With it, flume host commits a decline once for each lack of each lease (`a-host-declines-an-offer-once-for-each-lack-it-names@adabcde13379`).

## What Changes

- `flume_events::SPOKEN` lists versions 1, 2, 4 and 5. Each store that flume host opens speaks version 5, and weir-resident's commit takes `v5.LaunchDeclined`.
- flume host commits a decline that names the first thing it lacks for each open offer it cannot take, in each store as the cloud speaks it. The decision of offers does not change: it already declines only to a store that speaks version 5.
- Version 3 stays unlisted, so a launch still commits `v1.PlaceLaunched`, and a change of priority or a wait for room commits nothing.
- The tests that name the spoken versions name 1, 2, 4 and 5. A new engine scenario shows a store as the cloud speaks it given a decline.
- The site's reference of flume's store says which versions flume writes and that a host declines.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: flume-events lists versions 1, 2, 4 and 5 as the versions it writes, each one that the cloud speaks, and version 3 not.
- `drive-stores`: a store as the cloud speaks it is given each decline of a host.
- `drive-store-profile`: a store that the profile opens as the cloud speaks it speaks version 5 and takes a decline.
- `seam-contracts`: the drive store as the harness opens it speaks versions 1, 2, 4 and 5, and not 3.

## Impact

- `crates/flume-events`: `SPOKEN`, and the words of `SPOKEN`, `DECLINES` and the crate's docs; the test `the_store_as_the_cloud_speaks_it`.
- `crates/flume-fakes`: the test `the_fake_drive_store_speaks_the_versions_a_test_gives_it`, which names the spoken versions.
- `crates/flume-conformance`: the drive store scenario `a store speaks the versions it was opened with`; the engine scenario `a_store_as_the_cloud_speaks_it_is_given_a_decline`.
- `crates/flume`: the profile's docs of the spoken versions, and the doc of `the_drive_store_profile_passes_the_drive_store_scenarios`.
- `site/`: the reference of flume's store.
- Other tools: none. A host takes a release that writes version 5 only once its cloud runs a commit of boomdrive-cloud's main that speaks it (`a-host-takes-a-release-only-once-its-cloud-speaks-its-versions@7fc1f50ecc16`). The broker raises a launch as uncovered from these declines on its own side.
