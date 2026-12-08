# Design

## Context

See proposal.md, "Why". The accepted claims `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@36b5e0c11622` and `a-reader-keeps-its-own-position@17a93cd4be84` say what holds:

- Each end of a place, each hand-over and each confirm is an event of flume's store for the place's drive. flume keeps no document, log or file of deliveries on the host beside its stores.
- A delivery's number is its place in its store's settled order. A recipient has one position in each store: the newest delivery that its confirms there name. A position moves forward only.
- A reader with storage of its own keeps its position in its own store and reads past it by `flume inbox --after <number>`. flume holds no position for it.
- No write replaces the deliveries or the positions whole, and no release reads them as absent and numbers them again.

What flume has today, on this change's base:

- **The document.** `crates/flume-core/src/deliveries.rs` keeps weir's records of every end and message in the host's one document, `HostKey::Deliveries`, at `deliveries.json` in the state directory. Every process reads and writes it whole by compare-and-set through the `Store` seam. Beside the records it keeps `DeliveryClaim`s, the hand-overs in flight. Each delivery takes the next number of the host's feed.
- **The calls.** `record_deliveries` records each end with recipients through `weir_delivery::record` at the passes of a settle, a wait, an inbox and a drop. `batch.rs` claims, sends and records hand-overs. `wait.rs` gives the inbox, a wait and `read_after`. `Engine::confirm` confirms a key. `owing` folds the records into `Owing` through `weir_delivery::upgrade` and `pending`. `let_go_where`, `let_go_of` and `let_go_of_the_gone` prune done deliveries. `ends.rs` keeps a tidied place's document while an end is owed, reading `Owing`.
- **The store.** The drive store seam (`crates/flume-seams/src/drive.rs`) reads places and moves from the LiveStore profile's tables and commits events. No call reads events in the store's order. `speaks` says whether a store takes a version. flume-events' schema holds versions 1 to 3, and `SPOKEN` lists 1 and 2. flume host alone opens the stores (`crates/flume/src/resident.rs`); every other process reaches them through flume host's socket (`crates/flume/src/served.rs`, protocol 4).
- **weir.** flume takes weir's crates at `e1109212`. weir's main at `47487cc3` holds the event form: `weir_delivery::Event` with `Delivery`, `Handover`, `Confirmation` and `Known` of the formats `weir-delivery/3`, `weir-handover/1`, `weir-confirmation/3` and `weir-known/1`, none holding a number; every call takes `&[Numbered]`, a store's events with their numbers in its settled order; `record` gives `Recorded::Add` or `Recorded::Held`; `read_after` gives the last number read; `upgrade` and the earlier majors are gone; the store seam reads `Vec<Numbered>` and adds events that the store numbers.
- **LiveStore.** weir-resident's `OpenStore::store()` gives LiveStore's store "for the tool's reads". Its `events_stream` gives the events of the leader's log that the sync backend confirmed, each with its global sequence number, from a number given, filtered by name and by client id. weir-resident's commit checks each event against the store as the cloud speaks it, and refuses a version that the cloud does not speak.

The claims this design relies on, beside the two above:

- the delivery form: `flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir@752e18fde580`, `a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@7b0157774496`, `a-deliverys-records-name-four-formats@96a18c0cc247`, `weir-delivery-alone-spells-a-deliverys-records@714e5d3e55eb`, `a-delivery-is-recorded-once-per-key-and-never-changes@5bedab8cb0fc`, `a-prune-keeps-each-readers-position-and-the-logs-last-number@f233d5c99815`, `a-reader-with-storage-reads-the-log-after-its-position-through-read-after@c00886b004e7`, `a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration@6737f385350a`, `a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch@932b405181bb`;
- the store and its schema: `every-tools-records-for-a-drive-are-its-livestore-store@97ca19913d11`, `a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone@dd6e379a9303`, `each-event-of-a-place-holds-its-own-facts@bde0230e4ee6`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`, `the-cloud-leads-each-stores-schema@a39b25c328db`, `flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@6ea86f2f96a5`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`, `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`;
- the drives and the host: `a-places-drive-is-the-one-its-launch-names@74e78ea32aaa`, `a-host-that-is-not-attached-serves-one-drive-named-local@6abac519532f`, `flume-host-serves-each-drive-an-attachment-or-a-held-place-names@68f5e79ae265`, `flume-keeps-its-held-state-on-its-host-outside-every-repository@55c958c3e86d`, `each-command-of-flume-asks-flume-host@367267c1b6f8`, `reads-go-through-the-resident@69134e5825d7`, `flume-host-decides-each-places-events-in-turn@c057441ea2f6`, `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`;
- the acts: `an-act-is-done-only-after-its-event-is-committed@7047238b8340`, `every-act-of-flume-is-safe-to-repeat@ce357261788a`;
- the release: `an-upgrade-of-flume-or-sluice-starts-with-no-state@7b54881d4001`, `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes@e5baf3022f68`;
- the seams: `code-outside-a-profile-names-no-tool@689dfd51f07b`, `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed@09b427e09190`, `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`, `one-conformance-suite-holds-every-profile-to-flumes-contracts@cfefdcfab3eb`.

## Goals / Non-Goals

**Goals:**

- Every delivery fact is an event of a drive's store, counted by that store's settled order, and the host keeps none of its own.
- The behaviour that recipients see stays as it is: notices, batches, the inbox, a wait, confirms on receipt, expiry, readers with storage, wakes and the tidied place's document.
- Each process reaches the stores' deliveries the way it reaches their places: flume host through its open stores, every other process through flume host's socket.

**Non-Goals:**

- Listing version 4 as spoken. That is the commit that follows the cloud's mark (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).
- The cloud's pin, mark, materializers and view of version 4.
- sluice's outcomes as events of its store. sluice takes the same crate in its own change.
- A role carried on another host taking a delivery through the store. A host acts on its own deliveries alone (decision 6).
- A table of deliveries in the profile, and a prune of one.
- The tidied place's document. It is a place's held state, and it stays while an end of the place is owed, as today.

## Decisions

### 1. weir's crates move to `47487cc3` together

`weir-kinds`, `weir-engine`, `weir-delivery`, `weir-pack`, `weir-attach`, `weir-bounded`, `weir-schema`, `weir-instance` and `weir-resident` take weir's main at `47487cc3b530ca373cf59ae531976bc45a1774e3`, as the workspace takes them at one revision today. LiveStore's crates stay at `fc59cee`, which weir takes at that revision too. The workspace's comment on the pin names the event form. weir's generator at that revision writes `src/generated/` again; where it writes another byte for versions 1 to 3, the task takes what it writes.

### 2. Version 4 holds the four events as weir spells them

`crates/flume-events/schema/v4/` holds `Delivery`, `Handover`, `Confirmation`, `Known` and a `shared.schema.json` with `time`. Each names `boomdrive.host.report`: a host commits each of them, a confirm included, since a recipient confirms through flume. Each holds the fields of its JSON in `weir_delivery::json`, `format` first as a `const`, and no other, so no event holds a number, a `place` or a `lease`:

- `Delivery`: `key` 1 to 512 characters, `readers` an array of 1 or more unique strings of 1 to 200, `message` 1 to 12000, `recorded_at` and `expires_at`.
- `Handover`: `key`, `reader`, `by` and `at`. `by` is 1 to 32 lowercase letters and hyphens, so flume's ways and the pack's take it.
- `Confirmation`: `key`, `reader` and `at`.
- `Known`: `reader` and `known_at`.

A `message` holds a notice, whose largest part is an agent's words, which version 1 bounds at 8000. Each file gives two examples. `weir schema gen` writes `src/generated/v4.rs` and the new `mod.rs`. `flume_events::DELIVERIES`, `4`, names the version that holds them. `Event::place` gives none for each, `Places::apply` passes over them, and `Places::admit` takes them as they come.

- Not taken: the four events added to version 3. Version 3 is not spoken and could change, but each version is one change's events, so the cloud marks each when its own materializers are ready.
- Not taken: `place` and `lease` on each event. `weir-delivery` reads no field its format does not name, so weir's pack would fail over the store (`weir-delivery-alone-spells-a-deliverys-records`). A delivery names its place through its key.

### 3. A delivery event goes only to a store that speaks version 4

flume asks the store of a drive whether it speaks `DELIVERIES` before it makes a delivery event for it. To a store that does not, flume commits no delivery, hand-over or confirm, hands nothing over, and gives the store's ends owed with no key, as "Status names only a recorded delivery key" says. A confirm of a key that no store holds is refused naming the key.

- Not taken: the deliveries document kept for a store that does not speak version 4. The claim forbids any document of deliveries beside the store.
- Not taken: version 4 listed as spoken. weir-resident refuses no event of it then, but the cloud refuses each push, so no delivery would settle (`a-refused-push-waits-on-its-copy-and-is-shown`), and a reader counts settled events alone.

### 4. The drive store seam reads its host's delivery events after a number

`DriveStore` gains `deliveries(&self, after: u64) -> Result<Vec<weir_delivery::Numbered>, String>`: the events of version 4 that the host's copy of the store committed, after `after`, in the store's settled order, each read from its arguments through `weir_delivery::json` with its number. A store that wraps another forwards it.

- **The LiveStore profile** (`crates/flume/src/profiles/drive/livestore.rs`) reads LiveStore's `events_stream` on `OpenStore::store()`, from `after`, filtered to the four names of version 4 and to the open store's own client id. Where the store has a backend, these are the events that the cloud confirmed. Where it has none, every event of its log is settled, since nothing rebases it. The profile's test proves both reads of a store of `local`, and where LiveStore's stream stops at an upstream head that a store with no backend never moves, the profile reads the leader's log after the number for that store. The profile's schema defines the four events with materializers that write no table.
- **flume host's socket** gains `{"ask":"deliveries","drive":<id>,"after":<n>}`, answered `{"deliveries":[{"number":<n>,"name":"v4.<Name>","args":{...}}]}` from the open store, or an `error` naming the drive. `SocketDrive` asks it. Protocol stays 4: an older client asks nothing new and reads no answer that changed (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`).
- **The fake** numbers every event it takes by its place among them, from 1, gives its own events of version 4 after a number, and takes events as another host's copy for a test, which it keeps in its order and never gives.

`a-reader-keeps-its-own-position` and weir's own design count settled events alone: a local event's number changes when the copy rebases, and a reader with storage saves a number.

- Not taken: a read of events in weir-resident. weir-resident gives LiveStore's store for the tool's reads, and the profile reads its tables through the same store today; sluice reads its own store the same way.
- Not taken: a table of deliveries that the profile keeps and prunes. weir's calls read the log, which keeps every event (`a-prune-keeps-each-readers-position-and-the-logs-last-number`), so a table adds a copy to drop from and no read.

### 5. The engine reads each store's deliveries after the last number it read

`Reading` becomes one entry for each drive: the numbered events read and the last number. An engine reads a store's delivery events once from 0, and then after its last number at each ask, and keeps them while it runs. It works out each store's `Owing` once for each last number and each second of the host's clock, through `weir_delivery::pending` over that store's events, and joins the stores' into one `Owing` whose deliveries and positions each name their drive. flume host's engine reads its open stores. A command's engine reads through the socket, once per store for its process.

A store that cannot be read gives nothing for that ask, and its last reading stands. flume hands over, records and confirms nothing of that store while it cannot be read, and status gives its ends owed with no key.

### 6. A host acts on the deliveries its own copy committed

The seam gives only the events that the host's copy of the store committed (decision 4). So every delivery, hand-over, confirm and known name that weir's calls read is this host's, and a recipient's position is this host's recipient's.

- Not taken: every delivery of the drive's store. Two hosts of one drive that each name a recipient `ops` would share one position, and each host would notice and wake for the other's ends.
- Not taken: each reader named with its host in the store. Each recipient's name in the store and in the cloud's view would change, for the same scope.

This decision is proposed to Boom as `a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed@426136317579`.

### 7. An end's delivery is committed with the write that records it

`EndHeld` gains `delivery_recorded`, false where a document holds none. `stamp`, which runs before each write of a held state, makes, after the run ends and the waits it commits, one `v4.Delivery` for each end with recipients, not a repetition's, with no `delivery_recorded`, where the store of the place's drive speaks version 4: `weir_delivery::record` over that store's events, under `PlaceRecord::delivery_key`, its message the end's notice as `record_deliveries` writes it today, its readers the end's recipients, its span `[host] ends_expire`. Where `record` gives `Held`, the end is marked with no commit. `stamp` commits the deliveries with the write's other events, in one batch before the write, and marks each end. Where the store refuses, `update` writes nothing, and the next settle reads the end again, as for a run's end (`a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone`).

Every end reaches the held state through a write, so the settle's, a wait's, an inbox's and a drop's passes of `record_deliveries` go. An update that reads again after a moved version reads the store's deliveries again before it records, so `record` gives `Held` for the delivery that its first try committed.

- Not taken: a commit after the write. An end would stand with no delivery between them.
- Not taken: each act that records an end committing its delivery. Many acts record ends, and one that a later change adds and misses leaves an end owed to no one.

This decision is proposed to Boom as `an-ends-delivery-is-committed-with-the-write-that-records-the-end@f53af4a657c3`.

### 8. A message to a role's address is a delivery of the store of `local`

`record_message` records the message through `weir_delivery::record` over the events of the store of `local`, and commits it there, where that store speaks version 4. Its key, readers, words and expiry are as today. flume host serves `local` on every host (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`), and a role's run that a message wakes takes `local` where its launch names no attached drive.

- Not taken: the store of the drive of the sender's place. A command that messages names no place, and a role's address belongs to no drive.
- Not taken: the store of every drive the host serves. One message would be owed once in each store, and a confirm in one would leave it owed in the others.

This decision is proposed to Boom as `a-message-to-a-roles-address-is-a-delivery-of-the-store-of-local@0855cc25cbcd`.

### 9. Hand-overs and confirms commit in the store of their delivery

`deliver` and `confirm` run over the events of the store that holds the key, and their events are committed there. A batch, an inbox or a wait that gives a recipient deliveries of several stores commits once for each store. A batch orders its items by `recorded_at`, then by drive, then by number. A call that confirms on receipt confirms, in each store, the last delivery of the run it gave from the recipient's position there.

`flume confirm` finds the store whose events hold the key, in order of drive, through the engine's reading, and confirms there. A key no store holds is refused naming the key, in weir's words. A reader with storage of its own is refused as today.

### 10. flume host holds the claims of hand-overs in flight

A new seam, `Claims` in `crates/flume-seams`, holds what `DeliveryClaim` holds with the delivery's drive: claim a set for a recipient, each refused where a claim of its key and recipient stands; read the claims; mark a claim answered; let go of claims. flume host implements it as a list behind a mutex. The socket gains `{"ask":"claims","op":"claim"|"read"|"answered"|"release",...}`, and `SocketDrives` gives a client of it. The fakes hold one list that every engine over them shares. `batch.rs`, `start.rs` and `take` reach claims through the seam alone, and their meaning stays: a claim holds its delivery out of every batch, a claim still sending is recorded by no other settle, and a claim answered whose hand-over did not commit is recorded by the next settle at its time.

A claim does not outlive flume host. A send in flight when flume host stops is handed again at the next batch, which the claim allows ("Does not break it: an inbox that hands an end over again until its recipient's position passes it").

- Not taken: a host document of claims. It is a hand-over kept in a document beside the store, which the claim forbids.
- Not taken: a claim as an event of the store. It would sync a lock of one host to the cloud and to every host of the drive.

This decision is proposed to Boom as `flume-host-holds-the-claims-of-hand-overs-in-flight@df9cf9034b1f`.

### 11. `flume inbox --after` names its drive

`flume inbox --recipient <reader> --after <number>` takes `--drive <drive>`, and reads that drive's store through `weir_delivery::read_after` over its events. It may leave out `--drive` where the host serves one drive. Otherwise it is refused naming `--drive` and each drive the host serves. The answer gives each delivery with its number and the last number read, and the reader saves the drive with it.

### 12. Nothing is let go of, and no earlier state is read

`let_go_where`, `let_go_of`, `let_go_of_the_gone`, `let_go_of_messages` and their log lines go. The store's log keeps every event, and flume holds no copy to drop. `settle_tidied` and `keep_for_ends` read what each store owes, and keep a tidied document while an end of it is owed or its store cannot be read, as today.

`HostKey::Deliveries`, `HostDocument::Deliveries`, `Deliveries`, `DeliveryRecord`, the state directory profile's `deliveries.json` and its lock, `EndHeld::deliveries` of the old form, `EndHeld::noticing`, `NoticeClaim`, `ends::record_claims`, the token given to a document that holds none, and every call of `weir_delivery::upgrade` go. A file that an earlier release left in the state directory is read by nothing.

### 13. Status and the answers name each delivery's drive

`EndDelivery`, `Position`, `EndStatus`, `ExpiredEnd`, the inbox's `DeliveryRead`, `EndRead` and `CollectedMessage`, and `Confirmed`'s positions gain `drive`. Every field they had stays (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`).

### 14. The scenarios

- `crates/flume-conformance/src/seams/drive.rs` gains `delivery_events_after_a_number`, which runs over the fake and over the profile opened speaking every version.
- `crates/flume-conformance/src/seams/store.rs` loses its delivery scenarios. weir's pack runs over flume's store of deliveries, a `weir_delivery::Store` over a drive store (`read` gives `deliveries(0)`, `add` commits the events as version 4's), over the fake and over the profile.
- The engine's world gives its fake drive stores flume-events' spoken versions and `DELIVERIES`, so every engine scenario records its deliveries, and a scenario of a store that does not speak version 4 gives its fake versions 1 and 2. Its helpers read deliveries from the fake drive stores, not a host document.
- The engine scenarios of `end_delivery.rs`, `messages.rs`, `batches.rs`, `restart.rs`, `role_waking.rs`, `caller_waits.rs`, `hibernation.rs`, `standing_roles.rs`, `place_status.rs` and `settling.rs` read and commit through the stores. The let-go scenarios and the earlier-form scenarios go with their requirements.
- `crates/flume/tests/commands.rs`, `command_line.rs` and `profiles/store_state_dir.rs` stop reading `deliveries.json`.

### 15. The site

`site/src/content/docs/reference/state.md` drops `deliveries.json` and says what the store holds of deliveries and where. `reference/commands.md` gives `flume inbox --drive`, and `guides/callers-and-holds.md` says that a position is per store.

## Risks / Trade-offs

- [The cloud does not speak version 4] → No host records a delivery, `local` included, until a commit lists version 4 as spoken. Ends still reach status and a wait, with no key, and nothing is noticed. The cloud pins version 4 from this change's revision and marks it, and the commit that lists it follows before any release; the walkthroughs of `check-tools` and `check-live` deliver ends only once it lands.
- [A host that cannot reach the cloud] → Its new deliveries do not settle, so nothing new is handed over until the cloud confirms them. A store of `local` has no backend and is not held back. weir's design counts settled events alone, and so does this change.
- [LiveStore's stream on a store with no backend] → Decision 4 names the read that the profile takes where the stream gives nothing, and the profile's test of `local` proves it.
- [A command reads each store's deliveries whole] → Each command's process reads every delivery event of each store once through the socket, and the log only grows. flume host's own engine reads after its last number. A later change can serve what is owed from flume host.
- [A claim lost at a restart of flume host] → A send in flight may be handed again once. The claim allows it, and the recipient's position decides what is owed.
- [weir's main moves 86 commits] → The pin moves every weir crate. The tasks run each crate's tests that the move touches before the delivery code changes.
- [A rollback] → A release before this one does not define version 4's events. The Migration Plan says when a rollback is safe.

## Migration Plan

The release is breaking (`an-upgrade-of-flume-or-sluice-starts-with-no-state`). Its notes name the host's move, as `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes` asks: with no place open and no submission queued, remove `deliveries.json` and `deliveries.lock` from flume's state directory, then install. The drive stores stay: their events of versions 1 to 3 read as before. No code converts the earlier state.

A rollback to a release before this one finds no `deliveries.json` and starts its deliveries empty. Once a store has taken an event of version 4, that release opens the store with a schema that lacks the event, so a rollback is safe only while version 4 is not spoken.
