# Design

## Context

See proposal.md for why. flume's store of a drive holds each place's launch as `v1.PlaceLaunched`, or `v3.PlaceLaunched` where the store speaks version 3, and its end as `v1.PlaceEnded` (`a-places-launch-and-end-are-facts-of-flumes-store-alone`, `flume-commits-version-three-of-its-store-only-where-the-store-speaks-it`). Each event holds only its own facts (`each-event-of-a-place-holds-its-own-facts`). Rollway on a drive with no cloud writes each unit's run from these two events, and saves the number of the event it read with its act (`a-reader-keeps-its-own-position`, Rollway's store's narrative).

flume already gives a reader with storage of its own the deliveries past a number: `flume inbox --after`, `Engine::read_after`, over `DriveStore::deliveries(after)`, which the socket's client asks of flume host by its `deliveries` ask (`each-command-of-flume-asks-flume-host`). This change gives launches and ends the same way, and reuses each part of that path that fits.

The claims that bind the files this change touches, and that the design relies on:

- `a-reader-keeps-its-own-position`: the reader asks for the events after its saved position in the store's settled order. flume keeps no position for it and no log beside the store.
- `reads-go-through-the-resident` and `each-command-of-flume-asks-flume-host`: the command reads flume's store only through flume host's socket.
- `a-places-launch-and-end-are-facts-of-flumes-store-alone` and `each-event-of-a-place-holds-its-own-facts`: the store alone holds the facts that the read gives.
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`: one answer of the core, a new key in the JSON form, and the socket's protocol at 4.
- `code-outside-a-profile-names-no-tool`: the core and the seam name no tool. Only the LiveStore profile, `profiles::drive_store`, names LiveStore.
- `a-fake-is-proved-by-its-seams-suite-alone`: the fake's read is proved by the drive store scenario and the engine's scenarios, with no test of the fake's own.
- `a-code-comment-says-its-point-or-names-a-claim`: each new comment says its point and names its claim.

## Goals / Non-Goals

**Goals:**

- One read, through flume host, of a drive's launches and ends past a number, in the store's settled order, each with its number and its facts, and the number to save.
- No write of any kind for the read.

**Non-Goals:**

- No position, list or document for the reader. The reader saves `last` itself.
- No other event of a place: no run, question, wait or delivery.
- No change to the cloud's or the broker's reads of flume's store, which read the store directly.
- No change to sluice's `outcomes`.

## Decisions

### 1. A command of its own: `flume launches --after <number> [--drive <drive>]`

The read is a new command, answered by the core over flume host's socket, in the JSON form `launches`. `--after` is required, since a reader always names the position that it saved, 0 for its first read.

Alternatives: `flume inbox --after` gives the deliveries owed to a named recipient, and a launch has no recipient. `flume status` and `flume list` give the places now, from the held state joined with the store, and no event past a number. `flume store` gives the whole store's document. `flume places --after` was the other name. `launches` names what the reader follows, a launch to its end. The name costs little to change before a reader takes it.

### 2. Every writer's events, in the store's settled order

The read gives the launches and ends of every writer of the store, as the settled order holds them: on a store with a backend, the events that the cloud confirmed, up to the upstream head; on a store with none, every event of its log. The host's own commits that wait for the cloud are not given until they settle. So a position never passes an event that a rebase puts before it. This is the order that `DriveStore::offers` reads (`one-host-at-a-time-holds-a-launchs-numbered-lease`).

`a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed` limits the read of deliveries to the host's own copy, because a host hands deliveries to its own recipients. It does not bind this read: a launch and an end are facts of the drive, and `PlaceLaunched` names no host, so a reader could not tell another host's place from its own. On a store with no backend, which is Rollway's case, every event is the host's own, and the two choices agree.

### 3. The drive store seam's `launches(after)`

`DriveStore` gains `launches(after: u64) -> Result<Vec<NumberedEvent>, String>`, where `NumberedEvent` holds a number and flume-events' `Event`. It gives the events named `v1.PlaceLaunched`, `v3.PlaceLaunched` and `v1.PlaceEnded` after the number, as Decision 2 orders them, the numbers rising. It has no default, so each store gives it and each store that wraps another forwards it: `Moving`, `Shut` and the test doubles in `crates/flume/src/resident.rs`, `SocketDrive` in `crates/flume/src/served.rs`, the fake's `FakeDriveStore` and `Unopened`, and the seam's own test store.

- The LiveStore profile reads it as it reads `deliveries`: one query of the leader's log after `after`, filtered to the three names, with `client_ids` none, `until` the upstream head where the store has a backend, and the batch whole, so a read gives every event past the number however many there are.
- The fake gives each such event of `events`, its own and another host's, numbered by its place there. Its own commits held unsettled are in `unsettled`, outside `events`, until the test lets them settle.
- flume host's socket takes `{"ask":"launches","drive":<id>,"after":<n>}` and answers `{"launches": [{"number": <n>, "name": "v<N>.<Name>", "args": {...}}, ...]}` from the open store with no run of the lead, or an `error` naming the drive, as it answers `deliveries`. An older client asks no `launches`, so the protocol stays at 4.

Alternative: widen `deliveries(after)` to take the names it reads. Each of its callers would then have to name version 4's events, and the read of deliveries is limited to the host's own copy, which this read is not (Decision 2).

### 4. The core's `Engine::launches`, in `crates/flume-core/src/launches.rs`

`Engine::launches(drive: Option<&str>, after: u64) -> Answer` names the drive as `read_after` does: the one drive of a host that serves one, or a refusal naming `--drive` and each drive. It reads the drive's store's `launches(after)` once, through the drive store seam with no cached reading, and gives `Answer::Launches { drive, after, launches, last }`. It takes no claim, commits nothing, settles nothing and writes no document.

- Each item is `LaunchRead { number, place, launch | end }`. A launch gives `LaunchFacts`: name, kind, repository, branch, base, `launched_at`, and stream and priority, which are null for a launch of version 1. An end gives `EndedFacts`: outcome, commit and `ended_at`. Each item gives its own event's facts and joins none (`each-event-of-a-place-holds-its-own-facts`). A reader has read an end's launch before the end, since the launch comes first in the store's order.
- `last` is the number of the last event the read read, or `after` where it read none.
- A store that cannot be read is refused, naming the drive and why. A drive that the host does not serve is refused as flume host refuses its store.

`a-reader-with-storage-reads-the-log-after-its-position-through-read-after` has a reader read a deliverer's log through `weir-delivery`'s `read_after`. It binds deliveries in weir's form. A launch and an end are not deliveries, so the core takes the numbers that the seam gives and uses no `read_after`.

### 5. The answer's forms

The JSON form is `{"launches": {"drive": "local", "after": 0, "launches": [{"number": 3, "place": "<id>", "launch": {...}}, {"number": 9, "place": "<id>", "end": {"outcome": "dropped", "commit": null, "ended_at": "..."}}], "last": 9}}`. The text form gives one line for each item, its number, `launched` or `ended`, its place, and its branch and base or its outcome and commit. Then it gives the last number, which the reader saves with the drive. Where the read gives nothing, the text form says that nothing lies past the number in the drive's store.

The read of deliveries names its saved number `last`, and this read does too. sluice's `outcomes` names it `position`, and reads a drive that its host does not keep as empty, where flume refuses it. Each tool's read of its own store keeps its own words here. A reader that reads both tools reads one number from each, and saves it with its drive. This change makes flume's two reads agree, and changes nothing of sluice's.

## Risks / Trade-offs

- [A host's own launch reaches the read only once the cloud confirms it, on a store with a backend] → That is the settled order that a position must count (`a-reader-keeps-its-own-position`). Rollway reads a store with no backend, where every event is settled at once.
- [A store with very many events gives every launch and end past a small number in one answer] → The profile reads the log whole past the number, as `deliveries` does, and the reader saves `last` after each read. So each later read gives only what came since.
- [A reader starts past a launch and reads the end alone] → The end gives its place's id, and the place's launch lies before the reader's first position. The reader asked from that position, so it chose to pass the launch.

## Migration Plan

Nothing to migrate: the read adds a command, an ask, a seam method and an answer, and writes nothing. An older client never asks `launches`. A newer client that asks an older flume host for it is answered with an `error`, and the command is refused saying why.
