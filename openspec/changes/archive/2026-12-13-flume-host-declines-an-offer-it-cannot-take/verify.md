# Verify

The verify stage of `flume-host-declines-an-offer-it-cannot-take`, on `change/flume-host-declines-an-offer-it-cannot-take` at `68639ab39`, against its base `bolt/flume-declines-an-offer-it-cannot-take` at `cfc03226d`.

## The checks

`sluice exec bolt/flume-declines-an-offer-it-cannot-take`, run once with no command, ran the checks that the branch's changes affect since `cfc0322`. It passed all 15 tasks and recorded their results for `68639ab`:

| task | outcome |
|---|---|
| `root:format` | passed |
| `nix:typecheck` | passed |
| `events:format`, `events:lint`, `events:schema-generated` | passed |
| `seams:lint` | passed |
| `core:lint` | passed |
| `fakes:format`, `fakes:lint` | passed |
| `conformance:format`, `conformance:lint`, `conformance:calls` | passed (`conformance:calls` 1 test) |
| `flume:format`, `flume:lint`, `flume:calls` | passed (`flume:calls` 3 tests) |

The narrow checks that the tasks name, each run once through `sluice exec bolt/flume-declines-an-offer-it-cannot-take --`:

| task | check | outcome |
|---|---|---|
| 2.1 | `cargo test -p flume-events --test schema the_store_as_the_cloud_speaks_it` | 1 passed |
| 3.1 | `cargo test -p flume-fakes --test fakes the_fake_drive_store_speaks_the_versions_a_test_gives_it` | 1 passed |
| 3.2 | `cargo test -p flume-conformance --test seams the_fake_drive_store_passes_the_drive_store_scenarios` | 1 passed |
| 4.1 | `cargo test -p flume --test profiles the_drive_store_profile_passes_the_drive_store_scenarios` | 1 passed |
| 5.1 | `cargo test -p flume-conformance --test engine flume_host_takes_the_launches_the_cloud_offers` | 1 passed |
| 6.1 | `moon run site:build` | passed (cached for these inputs), every internal link valid |

## OpenSpec

- `openspec instructions apply --change flume-host-declines-an-offer-it-cannot-take --json`: state `all_done`, each of the 7 tasks done.
- `openspec validate flume-host-declines-an-offer-it-cannot-take --strict`: the change is valid.

## The specs against the work

**drive-store-schema, "flume-events gives its store as the cloud speaks it".** `flume_events::SPOKEN` is `[1, 2, 4, 5]` (`crates/flume-events/src/lib.rs`). `DECLINES` is 5 and is among `SPOKEN`. Version 3 is not among it. The words of `SPOKEN`, `DECLINES` and the crate's doc cite `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published` where they cited the cloud's pin. The test `the_store_as_the_cloud_speaks_it` asserts each part of "The spoken versions and the maker of a move" and passes. Met.

**seam-contracts, "The drive store says which versions it speaks".** The drive store scenario `a store speaks the versions it was opened with` (`crates/flume-conformance/src/seams/drive.rs`) reads the store as the harness opens it speaking `[1, 2, 4, 5]`. It takes a `v4.Delivery` and gives it after 0, takes a `v5.LaunchDeclined` and holds no place for it, and refuses `v3.PlaceLaunched`, naming it. The store opened speaking every version speaks all five. It passes over the fake (3.2) and over the profile (4.1). Met.

**drive-store-profile, "The profile opens a store speaking the versions it is given".** `livestore::SPOKEN` takes `flume_events::SPOKEN`, and its docs and the doc of `the_drive_store_profile_passes_the_drive_store_scenarios` name versions 1, 2, 4 and 5, and version 3 not. The profile passes the drive store scenarios, the decline among them, so the store that `profiles::drive_store` opens speaks 1, 2, 4 and 5, takes a `v4.Delivery` and a `v5.LaunchDeclined`, and refuses `v3.PlaceLaunched`. The store of every version takes it. Met.

**drive-stores, "A store as the cloud speaks it is given each decline".** The engine scenario `a_store_as_the_cloud_speaks_it_is_given_a_decline` (`crates/flume-conformance/src/engine/launch_offers.rs`) sits beside `a_store_of_no_version_five_is_given_no_decline` and cites the same clause, 102. It opens the offered drive's fake store with no versions given and checks that the store speaks each version of `SPOKEN` and no other. It brings an offer of `acme/gone`, of which the fake host keeps no clone, and decides the offers twice. The store holds one decline, `("launch-gone", 1, HOST_ID, "repository")`, whose words name `acme/gone`, and no take. Every other scenario of offers still passes. Met.

**The site.** `site/src/content/docs/reference/state.md` says that flume's store speaks versions 1, 2, 4 and 5, as the cloud does, and that flume writes no event of version 3, which the cloud speaks too. It drops "Until flume's store speaks version 5, a host commits no decline" and says that a host declines each offer it cannot take, once for each lack it names.

**Outside the deltas.** seam-fakes' "Numbers among every event" and drive-stores' "A store of versions 1, 2 and 4" still name versions 1, 2 and 4. Their tests give the fake those versions explicitly (`store.speak(&[1, 2, 4])`), so the change leaves both true. The claims that the code cites (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`, `flume-commits-version-three-of-its-store-only-where-the-store-speaks-it`, `a-host-declines-an-offer-once-for-each-lack-it-names`, `flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`) are accepted in Boom.

## Verdict

The checks pass, every task is done, the change validates strictly, and the work meets each requirement and scenario of its specs. The change is ready to archive.
