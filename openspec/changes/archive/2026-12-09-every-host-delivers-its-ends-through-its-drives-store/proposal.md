# Proposal

## Why

flume records each end as a delivery in the store of its place's drive, but only where that store speaks version 4 of flume's schema (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@36b5e0c11622`, `a-reader-keeps-its-own-position@17a93cd4be84`). flume-events lists versions 1 and 2 as spoken, so every store that flume host opens refuses version 4, no host records a delivery, and an end reads owed with no key: nothing can be confirmed, handed over or read after a position through the binary. boomdrive-cloud's main now marks version 4 of flume's store spoken, and version 3 still not (its `ecb1c1616`, pin tree `27c82ff6` for version 4). flume lists a version as spoken in the commit that follows the cloud's mark (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@6ea86f2f96a5`), and this change is that commit.

## What Changes

- flume-events lists versions 1, 2 and 4 of flume's store as spoken, and not version 3. `DELIVERIES`, 4, is now one of the spoken versions.
- flume host opens each store of a drive speaking versions 1, 2 and 4. So every host records each end with recipients as a `v4.Delivery` in its drive's store, and each hand-over and confirm there, and status, the inbox and a wait give each end's delivery key.
- Through the binary, a confirm, a reader's inbox, a wait that confirms on receipt and a read after a position work again. The binary tests that the change `flumes-deliveries-are-events-of-its-store` moved out of its task 6.6 come back: a key and an end confirmed, a reader's place collected, a read after a position, and a wait's hand-over.
- Version 3 stays unspoken. A launch still commits `v1.PlaceLaunched`, and no change of priority and no wait for room reaches the store.
- A store that does not speak version 4 still gets no delivery event. On a host of this release, only a test opens such a store.
- The conformance world's stores speak flume-events' spoken versions with nothing added, since those versions now include 4.
- The site's page of what the host keeps says that every store speaks version 4.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: the spoken versions are 1, 2 and 4, and version 3 is not spoken.
- `seam-contracts`: a store as it opens speaks versions 1, 2 and 4, not 3, and takes a delivery event.
- `drive-store-profile`: a store that the profile opens as the cloud speaks it speaks versions 1, 2 and 4, and takes a `v4.Delivery`.

## Impact

- `crates/flume-events`: `SPOKEN` and its test.
- `crates/flume-fakes`: the test of the versions that the fake speaks.
- `crates/flume-conformance`: the drive store scenario of the versions a store speaks; the engine world's versions.
- `crates/flume`: the doc comments of the profile's `SPOKEN`; the resident's tests over a world's events; the binary tests in `tests/commands.rs`.
- `site/`: `reference/state.md`.
- Other tools: none. boomdrive-cloud's main already speaks version 4. A rollback to the release before this one is safe: that release opens the stores, reads no delivery, and records none.
