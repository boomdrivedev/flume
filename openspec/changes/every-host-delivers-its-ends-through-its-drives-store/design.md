# Design

## Context

See proposal.md, "Why". What stands on this change's base:

- **The delivery machinery.** The change `flumes-deliveries-are-events-of-its-store` made every delivery, hand-over and confirm an event of version 4 of the store of a place's drive. The machinery runs wherever a store speaks `flume_events::DELIVERIES`, 4. Before it makes a delivery event, the core asks the drive store seam's `speaks`. The engine reads only the stores that speak version 4 (`crates/flume-core/src/deliveries.rs`). `stamp` commits an end's `v4.Delivery` only to such a store (`crates/flume-core/src/held.rs`). A message goes to the store of `local` only where that store speaks it (`crates/flume-core/src/message.rs`).
- **The spoken list.** `flume_events::SPOKEN` is `[1, 2]`. The LiveStore profile opens each store of flume host with it (`drive::livestore::SPOKEN`, through `profiles::drive_store`), and weir-resident's commit refuses any other version. A test opens a store speaking every version (`EVERY_VERSION`). The fake drive store speaks `SPOKEN` unless a test gives it other versions. The conformance world gives its fakes `SPOKEN` and `DELIVERIES` (`world::delivering`).
- **So through the binary,** flume host's stores refuse version 4 and record no delivery. An end reads owed with no key, and a confirm of any key is refused. The change `flumes-deliveries-are-events-of-its-store` proved the behaviour over fakes and over the profile opened with every version. Its task 6.6 took four binary tests out of `crates/flume/tests/commands.rs` and moved them here: `a_key_confirmed_through_the_binary`, `a_readers_place_collected_through_the_binary`, `a_read_after_a_position_through_the_binary`, and the hand-over of `a_wait_exits_by_its_outcome`. The scenarios that those tests prove stand in `openspec/specs/command-line` and `openspec/specs/deliveries` as they would read with version 4 spoken.
- **The cloud.** boomdrive-cloud's main pins flume's store at flume's `8cf3c6d9`. It marks versions 1, 2 and 4 spoken and version 3 not (`ecb1c1616`). Version 4's tree is `27c82ff6182d1ac04bd0a733b28ac47445dda0f0`, the tree of `crates/flume-events/schema/v4` on this base. A `FlumeStore` object takes version 4's four events from a host of the drive's Account by `boomdrive.host.report`, and refuses every event of version 3.

The claims this design relies on:

- the spoken versions: `flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@6ea86f2f96a5`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`, `each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`, `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`, `flume-commits-version-three-of-its-store-only-where-the-store-speaks-it@9ae1858e6a9b` (proposed);
- the deliveries: `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@36b5e0c11622`, `a-reader-keeps-its-own-position@17a93cd4be84`, `a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@7b0157774496`, `an-ends-delivery-is-committed-with-the-write-that-records-the-end@f53af4a657c3` (proposed), `a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed@426136317579` (proposed), `a-message-to-a-roles-address-is-a-delivery-of-the-store-of-local@0855cc25cbcd` (proposed), `flume-host-holds-the-claims-of-hand-overs-in-flight@df9cf9034b1f` (proposed);
- the tests and the code: `a-tool-has-no-mode-that-only-its-tests-use@5c166944dc3e`, `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`, `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`, `one-conformance-suite-holds-every-profile-to-flumes-contracts@cfefdcfab3eb`, `code-outside-a-profile-names-no-tool@689dfd51f07b`, `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`;
- the release: `an-upgrade-of-flume-or-sluice-starts-with-no-state@7b54881d4001`, `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes@e5baf3022f68`.

The change reaches no tool beyond the drive store seam and its one profile, LiveStore's (`crates/flume/src/profiles/drive/livestore.rs`), chosen as today.

## Goals / Non-Goals

**Goals:**

- Every store that flume host opens speaks version 4, so each host records its ends, messages, hand-overs and confirms in its drives' stores.
- The binary tier proves a delivery key end to end: confirmed, collected by a reader, read after a position, and handed over and confirmed by a wait.

**Non-Goals:**

- Version 3. The cloud does not speak it, so a launch still commits `v1.PlaceLaunched`.
- A gate check of `SPOKEN` against the cloud's pin (`each-tool-offers-only-schema-versions-the-cloud-speaks`). It is a check apart from this change, as the decision of `flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds` says.
- Any change to the delivery machinery, the socket or the answers. They work as the change `flumes-deliveries-are-events-of-its-store` built them.
- The cost of a command's read of each store's delivery events. Risks names it.

## Decisions

### 1. `SPOKEN` lists versions 1, 2 and 4

`flume_events::SPOKEN` becomes `[1, 2, 4]`, as the cloud's pin on main marks them. Its doc comment and `DELIVERIES`' say that version 4 is spoken and version 3 is not. The profile's `SPOKEN`, the fake's default and the seam's default `speaks` all read the list, so each of them follows with no code of its own. The test `the_store_as_the_cloud_speaks_it` holds the list, `DELIVERIES` among it and 3 not.

- Not taken: versions 1 to 4. The cloud refuses every event of version 3, so each launch's `v3.PlaceLaunched` would wait on its copy (`a-refused-push-waits-on-its-copy-and-is-shown`).
- Not taken: version 4 left unspoken, with flume host opening its stores speaking it for the binary tests alone. That is a mode only the tests use (`a-tool-has-no-mode-that-only-its-tests-use`).

### 2. flume still asks whether a store speaks version 4

The core keeps every `speaks(DELIVERIES)` check, and the drive-stores requirement "A store that does not speak version 4 is given no delivery event" stands. A store speaks the versions it was opened with, and the seam answers which (seam-contracts' "The drive store says which versions it speaks"). A tool checks before it commits what the store's object checks (`a-refused-push-waits-on-its-copy-and-is-shown`). Version 3 uses the same check (`flume-commits-version-three-of-its-store-only-where-the-store-speaks-it`). On a host of this release, every store flume host opens speaks version 4, and only a test opens one that does not.

- Not taken: the check removed now that version 4 is spoken. Each event would then go to weir-resident's commit unasked. A store that does not speak version 4 would refuse each write that records an end, so no settle would end a run.

### 3. The conformance world speaks what flume host speaks

`world::delivering` goes, and the world's fake drive stores speak `SPOKEN`, which now holds `DELIVERIES`. The scenario that gives a store with no version 4 still gives its fake versions 1 and 2. The resident's tests over a world, `a_move_the_store_holds_wakes_the_lead` and `a_move_in_an_attached_drives_store_wakes_the_lead`, fill flume host's store with the world's events. Those events now hold the world's `v4.Delivery` events, which flume host's store takes because it speaks version 4. `a_hosts_world` stays only if it still says something that `World::new` does not.

### 4. The drive store scenario commits a delivery to the store as it opens

`a store speaks the versions it was opened with` commits a lone `v4.Delivery` to the store as the harness opens it, before it opens one speaking every version. The store takes the delivery and gives it after 0, and its places stay none. So the profile opened through `profiles::drive_store`, as flume host opens it, proves that it takes version 4. The fake proves it too. The scenario's refusal of `v3.PlaceLaunched` and its later commit stay as they are.

### 5. The four binary tests come back as the specs' scenarios say them

Each test runs over a scratch repository and the scratch host of `crates/flume/tests/commands.rs`. Its flume host serves `local` alone, and the store of `local` has no backend, so every event of its log is settled.

- `a_key_confirmed_through_the_binary` proves command-line's "A key confirmed through the binary" and deliveries' "An end confirmed through the binary". It drops a fix whose recipient is `boomdrive`, and takes its ends' keys from `flume inbox`. A first confirm moves the position, with when it moved. A second writes nothing and answers the position. The next inbox gives nothing, and the state directory holds no `deliveries.json`.
- `a_readers_place_collected_through_the_binary` proves command-line's "A reader's place collected".
- `a_read_after_a_position_through_the_binary` proves command-line's "A read after a position through the binary", with the answer's drive `local`.
- `a_wait_exits_by_its_outcome` confirms on receipt again: the wait with `--confirm` answers the end delivered, handed over by `wait`, and the next wait reads it.

Each test's comment names the claims it rests on, and no comment says that version 4 is not spoken. The test bodies that commit `17bed9d16` removed are where each test starts.

### 6. The site says every store speaks version 4

`site/src/content/docs/reference/state.md` says that flume's store speaks versions 1, 2 and 4, so every host records each delivery. Its paragraph that begins "Until the store of a drive speaks version 4" keeps only what still holds on a host: a store that cannot be read, the claims in flume host's memory, and no document of deliveries.

## Risks / Trade-offs

- [The deployed cloud lags main's pin] → An attached drive's store pushes its version 4 events, and a cloud that does not speak them yet refuses them. The events wait on the copy, unsettled (`a-refused-push-waits-on-its-copy-and-is-shown`), and nothing of that store is handed over until the cloud takes them. The store of `local` has no backend, so it is not held back.
- [Every command reads each store's delivery events whole] → The predecessor named this cost, and it now runs on every host. Each command's process reads every delivery event of each store once through flume host's socket, and the log only grows. flume host's own engine reads after its last number. A later change can serve what is owed from flume host.
- [The walkthroughs of the tools and live layers] → While version 4 was unspoken, no end gave a delivery key through the real binary, so a walkthrough that reads one could not pass. With this change they read a key again. A person runs those layers by hand.

## Migration Plan

The release changes no kept field and needs no move on the host (`a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`), so it installs over a host whose places are open. An end that a host recorded while its store spoke versions 1 and 2 has no delivery recorded. The first settle after the install reads that end's place as pending, and its write commits the delivery (`an-ends-delivery-is-committed-with-the-write-that-records-the-end`). From then on, status names the end's key.

A rollback to the release before this one is safe. That release opens each store with version 4's events in its schema, reads no store that does not speak version 4, and records nothing. Its ends read owed with no key, and the delivery events stay in each store's log for the next upgrade.
