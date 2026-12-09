# Proposal

## Why

flume keeps every delivery of an end or a message, each hand-over, each confirm and each reader's position in one document on the host, `deliveries.json`, numbered in a feed of its own and written whole. On 2026-12-08 on deneb, a flume of an earlier release read that document as empty and wrote it again from 1, and every reader's position was lost. The user, 2026-12-08: "storing these deliveries and overwriting them means we are not properly using the live store design: hosts no longer track their own deliveries. Instead the clients keep the sequence number and then ask for new things after the new sequence".

Boom now holds that each end, confirm and hand-over is an event of flume's store for the drive of its place, that a recipient's position is a place in that store's settled order, and that no host keeps a document of deliveries (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@36b5e0c11622`, `a-reader-keeps-its-own-position@17a93cd4be84`). weir's delivery crate already works over a store's numbered events (weir's main at `47487cc3`). This change is flume's part.

## What Changes

- **BREAKING** flume's store schema gains version 4: the four events of weir's delivery form, `Delivery`, `Handover`, `Confirmation` and `Known`, each holding the fields that `weir-delivery` spells and nothing else. Version 4 is not spoken until the cloud marks it.
- flume takes weir's crates at `47487cc3`, where `weir-delivery`'s calls take a store's numbered events and make no number.
- **BREAKING** Each delivery of an end, and its hand-overs and confirms, is an event of the store of its place's drive. A message to a role's address is an event of the store of `local`. A delivery's number is its place in its store's settled order. The host keeps no deliveries document, and `deliveries.json` is gone.
- The write that records an end commits its delivery with it, before the write, where the place's store speaks version 4. A store that does not speak version 4 gets no delivery event, and its ends read owed with no key.
- A recipient's position is per store: the newest delivery that its confirms in that store name. `flume confirm` commits each confirm in the store that holds the key.
- A host reads, hands over and confirms only the deliveries that its own copy of a store committed.
- The drive store seam gives the host's delivery events of a store after a number, each with its number in the store's settled order. flume host's socket gains a `deliveries` ask for it.
- flume host holds the claims of hand-overs in flight, in memory, and every process claims and lets go of them through flume host's socket. A claim does not outlive flume host.
- **BREAKING** `flume inbox --after <number>` takes `--drive <drive>`, and answers with that store's numbers. `--drive` may be left out on a host that serves one drive.
- Nothing is let go of: the store's log keeps every delivery event. The let-go of done deliveries, of messages and of a gone place's deliveries goes, with its log lines.
- **BREAKING** No state of an earlier release is read: no deliveries document, no end's deliveries of the old form, and no notice claim on an end. The release is breaking, and its notes name the host's reset (`an-upgrade-of-flume-or-sluice-starts-with-no-state`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `deliveries`: each delivery an event of its drive's store, its number the store's, its key, a message's store, the position in each store, the host's own deliveries, the claims at flume host, the reads after the last number, the pack over the drive store; the document, the feed, the let-go and the earlier form removed.
- `end-delivery`: the settle's record of an end's delivery in its store, the confirm in the store of its key, the read after a position by drive, the order of a batch across stores, the hand-over's commit, and the end of the old form removed.
- `drive-store-schema`: version 4 and its four events.
- `drive-stores`: the delivery events committed with the write, a store that does not speak version 4, and the `deliveries` ask.
- `drive-store-profile`: the profile reads its delivery events in its settled order, and takes version 4's events into no table.
- `seam-contracts`: the drive store's read of its delivery events, the claims seam, and the types of the deliveries document and the old notice claim removed.
- `seam-fakes`: the fake drive store numbers its events and gives its delivery events, and the fake claims.
- `store-profile`: the deliveries document in the state directory removed.
- `command-line`: `flume inbox --after` takes `--drive`.
- `place-status`: each end's delivery and each expired end name the drive of their store.

## Impact

- `crates/flume-events`: `schema/v4/` and its generated `v4.rs`; `Event::place`, the fold and the guard pass the four events over.
- `crates/flume-seams`: `DriveStore::deliveries`; the claims seam; `HostKey::Deliveries`, `HostDocument::Deliveries`, `DeliveryRecord`, `EndHeld::deliveries`, `EndHeld::noticing` and `NoticeClaim` go; `EndHeld` gains the mark of its recorded delivery.
- `crates/flume-core`: `deliveries.rs`, `batch.rs`, `ends.rs`, `wait.rs`, `message.rs`, `held.rs`, `settle.rs`, `tidy.rs`, `acts.rs`, `status.rs`, `answer.rs`.
- `crates/flume`: the LiveStore profile's read of its events and its schema of version 4; flume host's socket (`deliveries` and the claims asks) and its claims; the state directory profile without `deliveries.json`; `flume inbox --drive`.
- `crates/flume-fakes` and `crates/flume-conformance`: the fake drive store's numbers and reads, the fake claims, the delivery scenarios over the drive store, weir's pack over it.
- `Cargo.toml` and `Cargo.lock`: weir's crates at `47487cc3`.
- `site/`: `reference/state.md`, `reference/commands.md`, `guides/callers-and-holds.md`.
- Other tools: boomdrive-cloud pins version 4 of flume's store and marks it spoken, with the four events' permission and no table of its own required; a later commit of flume lists version 4 as spoken. Until then, a host whose drive's store does not speak version 4 records no delivery there. sluice takes the same crate and keeps its outcomes as events of its own store, in its own change.
