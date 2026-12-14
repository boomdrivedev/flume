# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The specs

- [x] 1.1 The delta specs of `drive-store-schema`, `drive-stores`, `drive-store-profile` and `seam-contracts` hold each requirement within OpenSpec's bound as the archive writes it. Check: `sluice exec <base> -- moon run root:changes`.

## 2. The list

- [x] 2.1 `flume_events::SPOKEN` is `[1, 2, 4, 5]`. The words of `SPOKEN`, `DECLINES` and the crate's doc in `crates/flume-events/src/lib.rs` say that the cloud speaks each version whose folder is in its schema of flume's store, and that flume lists each version it writes, version 5 among them and version 3 not. Each cites `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published` where it cited the cloud's pin (design decisions 1 and 2). The test `the_store_as_the_cloud_speaks_it` holds drive-store-schema's "The spoken versions and the maker of a move". Check: `devenv shell -- cargo test -p flume-events --test schema the_store_as_the_cloud_speaks_it`.

## 3. The fakes and the seam's scenario

- [x] 3.1 The test `the_fake_drive_store_speaks_the_versions_a_test_gives_it` in `crates/flume-fakes/tests/fakes.rs` names the spoken versions as 1, 2, 4 and 5, and still holds seam-fakes' "An event of a version the fake does not speak". Check: `devenv shell -- cargo test -p flume-fakes --test fakes the_fake_drive_store_speaks_the_versions_a_test_gives_it`.
- [x] 3.2 The drive store scenario `a store speaks the versions it was opened with` in `crates/flume-conformance/src/seams/drive.rs` reads the store as the harness opens it speaking 1, 2, 4 and 5 and not 3, and commits a `v5.LaunchDeclined` to it beside the `v4.Delivery`, which it takes. Its doc says so, as seam-contracts' "A store as the cloud speaks it" says (design decision 3). Check: `devenv shell -- cargo test -p flume-conformance --test seams the_fake_drive_store_passes_the_drive_store_scenarios`.

## 4. The profile

- [x] 4.1 The docs of `livestore::SPOKEN` and `livestore::EVERY_VERSION` in `crates/flume/src/profiles/drive/livestore.rs`, and the doc of `the_drive_store_profile_passes_the_drive_store_scenarios` in `crates/flume/tests/profiles/drive_livestore.rs`, name the versions as the store opens with them: 1, 2, 4 and 5, version 3 not. The profile passes the drive store scenarios with task 3.2's decline, as drive-store-profile's "A store as the cloud speaks it and a store of every version" says. Check: `devenv shell -- cargo test -p flume --test profiles the_drive_store_profile_passes_the_drive_store_scenarios`.

## 5. The decline

- [x] 5.1 Add the engine scenario `a_store_as_the_cloud_speaks_it_is_given_a_decline` to `crates/flume-conformance/src/engine/launch_offers.rs`, beside `a_store_of_no_version_five_is_given_no_decline` and citing its clause. It opens the offered drive's fake store with no versions given, brings an offer of a repository the fake host keeps no clone of, and decides the offers twice. It holds drive-stores' "A store of the versions the cloud speaks": one decline of lease 1, naming the host and `repository`, and no take (design decision 3). Every other scenario of offers still passes. Check: `devenv shell -- cargo test -p flume-conformance --test engine flume_host_takes_the_launches_the_cloud_offers`.

## 6. The site

- [ ] 6.1 The reference of flume's store, `site/src/content/docs/reference/state.md`, says that flume's store speaks versions 1, 2, 4 and 5, as the cloud does, and that flume writes no event of version 3, which the cloud speaks too. It drops "Until flume's store speaks version 5, a host commits no decline" and says that a host declines each offer it cannot take, once for each lack it names. Check: `sluice exec <base> -- moon run site:build`.
