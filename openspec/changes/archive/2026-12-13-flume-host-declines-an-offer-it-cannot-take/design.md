# Design

## Context

See proposal.md, "Why". What flume has today, on this change's base:

- **The list.** `flume_events::SPOKEN` (`crates/flume-events/src/lib.rs`) is `[1, 2, 4]`. `DECLINES` is 5. The words of both say that the cloud's pin marks versions 1, 2 and 4 and not 5.
- **Who reads it.** The drive store seam's default `speaks` (`crates/flume-seams/src/drive.rs`) and the fake drive store's `speaks` (`crates/flume-fakes/src/drive.rs`) answer from `SPOKEN` where a test gives no versions. The LiveStore profile opens each store with `livestore::SPOKEN`, which takes `flume_events::SPOKEN` (`crates/flume/src/profiles/drive/livestore.rs`). weir-resident's commit refuses a whole commit that holds an event of a version that the list leaves out (`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`).
- **The decline.** `Engine::decide_offers` (`crates/flume-core/src/offers.rs`) commits `v5.LaunchDeclined` only where `drive.speaks(DECLINES)`, and leaves the offer with the lack's words where the store does not speak it (`a-host-declines-an-offer-once-for-each-lack-it-names@adabcde13379`). The engine's scenarios of declines open the fake drive store speaking every version. `a_store_of_no_version_five_is_given_no_decline` opens it speaking 1, 2 and 4.
- **The cloud.** boomdrive-cloud's main dropped every `pin.json` and its hand marks in `0e1d5e490` (2026-12-10). It speaks each version whose folder is in its schema of the store (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`). `workers/control-plane/src/flume-store/definition.ts` lists versions 1 to 5. Its folders `stores/flume/schema/v1` to `v5` hold the same git trees as flume's `crates/flume-events/schema/v1` to `v5`. Version 3 has been spoken since `bc79c1df3` (2026-12-10), and version 5 since `6f9a0aaa0` (2026-12-12).

The claims this design relies on, beside those the proposal names:

- the list and the store: `flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@524522e923a4`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`, `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`, `an-act-is-done-only-after-its-event-is-committed@7047238b8340`, `a-released-schema-version-never-changes@8d7857bc2a2e`;
- the release: `a-host-takes-a-release-only-once-its-cloud-speaks-its-versions@7fc1f50ecc16`, `staging-follows-beta-and-production-follows-stable@1975094f2431`;
- the tests and the code: `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`, `one-conformance-suite-holds-every-profile-to-flumes-contracts@cfefdcfab3eb`, `code-outside-a-profile-names-no-tool@b5d4362bd9a3`, `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.

## Goals / Non-Goals

**Goals:**

- Every store that flume host opens speaks version 5. A host declines each open offer that it cannot take, once for each lack of each lease.

**Non-Goals:**

- Listing version 3. See decision 2.
- Taking the versions from a pinned schema set of `boomdrivedev/schemas` (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@524522e923a4`). flume pins no schema set yet, so `SPOKEN` stays a list in `flume-events`.
- Any change to the decision of offers, the decline's event or its schema. Version 5 keeps its tree, which the cloud copied.
- The broker's raise of an uncovered launch from the declines. That is boomdrive-cloud's.

## Decisions

### 1. `SPOKEN` lists version 5

`flume_events::SPOKEN` becomes `[1, 2, 4, 5]`. No code of the seams, the fakes, the core or the profile changes: each reads the list. The decline that `decide_offers` already makes now reaches every store as the cloud speaks it, and weir-resident's commit takes it on the host.

The words of `SPOKEN` and `DECLINES` say what holds now. The cloud speaks each version whose folder is in its schema of flume's store. flume lists each version it writes, each one that the cloud speaks. Version 5 is among them. The code comments that named the pin name `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published` in its place. The claim `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it` still stands in Boom, but the cloud's main keeps no pin, so a comment that cites it for what the cloud speaks now is wrong.

- Not taken: the cloud's socket message `v4.Spoken` as the store's list. It names the versions of flume host's socket, not of the store.

### 2. Version 3 stays unlisted

The cloud speaks version 3 too, but this change lists only version 5. With version 3 listed, each launch commits `v3.PlaceLaunched`, and each change of priority and each wait for room commits an event. That changes every place's events, not the offers' (`flume-commits-version-three-of-its-store-only-where-the-store-speaks-it@9ae1858e6a9b`). This change's brief is the decline. Listing version 3 is one entry in the same list, so a later change can make it with its own tests over a store as the cloud speaks it.

- Not taken: listing versions 3 and 5 together. This change would then carry a change to every place's events that its brief does not ask for.

### 3. One engine scenario shows a decline to a store as the cloud speaks it

`a_store_as_the_cloud_speaks_it_is_given_a_decline` opens the offered drive's fake store with no versions given, so the fake speaks `SPOKEN`. It brings an offer of a repository the fake host keeps no clone of, and decides the offers twice. The store then holds one `v5.LaunchDeclined` of lease 1, naming the host and `repository`, and no take. The scenario sits beside `a_store_of_no_version_five_is_given_no_decline` in `crates/flume-conformance/src/engine/launch_offers.rs` and cites the same clause.

The drive store scenario `a store speaks the versions it was opened with` commits a `v5.LaunchDeclined` to the store as the harness opens it. Over the profile, this shows that weir-resident's commit takes a decline in a store opened with `livestore::SPOKEN`. Over the fake, it shows the same for the fake (`a-fake-is-proved-by-its-seams-suite-alone`).

- Not taken: changing the scenarios of declines to open the store with no versions given. They show the lacks. This scenario shows the list.

## Risks / Trade-offs

- [Production's cloud does not yet run a commit that speaks version 5] → A host that syncs with that cloud holds back a release of flume that lists version 5 (`a-host-takes-a-release-only-once-its-cloud-speaks-its-versions`). Staging follows beta, and production follows stable on the person's approval (`staging-follows-beta-and-production-follows-stable`). A host that runs this release against a cloud that does not speak version 5 has its decline refused by the cloud. The decline then waits on its copy and is shown (`a-refused-push-waits-on-its-copy-and-is-shown`).
- [Version 5 changes in the cloud before a stable release carries it] → The cloud's copy is flume's tree byte for byte now. A beta version may change, and the promotion to stable fails a difference (`a-released-schema-version-never-changes`).
- [More events in each store] → A host commits one decline for each lack of each lease, not one for each decision (`a-host-declines-an-offer-once-for-each-lack-it-names`).

## Migration Plan

No held state changes. A host that takes this release commits declines to its stores from its next decision of offers. A rollback to a release whose schema holds version 5 and does not list it commits no more declines, and still opens a store that holds a `v5.LaunchDeclined`: its profile defines the event and takes it into no table. A release before version 5 is in flume's schema does not know the event, so a rollback past that release is not safe once a store holds a decline.
