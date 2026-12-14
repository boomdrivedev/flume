# Design

## Context

See proposal.md for why. This place is cut from `bolt/flume-keeps-role-messages-apart`, which is main at `92d087265`.

- `crates/flume-core/src/message.rs`'s `record_message` records each message with weir's `record` in `self.drives.store(LOCAL_DRIVE)`, commits it with `commit_deliveries(LOCAL_DRIVE, ..)` and logs it with `log_recorded(LOCAL_DRIVE, ..)`.
- `crates/flume-core/src/deliveries.rs`'s `read_deliveries` reads the deliveries of each drive that `DriveStores::drives` gives, keyed by the drive in `Read::stores`. `owing`, `confirm`, `hand_batch_to` and the inbox find each key's store through `Read::drive_of` and commit there, so a message's store is whichever store holds its key. `CollectedMessage::drive` is that key.
- `crates/flume-seams/src/drive.rs`'s `DriveStores` gives `store(drive)` and `drives()`. Its profiles are flume host's `Opened` (`crates/flume/src/resident.rs`), the socket's `SocketDrives` (`crates/flume/src/served.rs`) and the fakes' `FakeDriveStores` (`crates/flume-fakes/src/drive.rs`).
- `crates/flume/src/resident.rs`'s `serves` opens the store of `local` through `DriveLead::open_drive` and refuses the start where it does not open, then opens each other served drive, each that does not open staying closed in its slot. `Opened` keeps one map of open stores by drive, which `drives()`, `open_stores()` and `closed()` list, and which the lead's moves, controls and offers follow.
- `crates/flume/src/profiles.rs`'s `drive_store` opens `flume_<drive>` through weir-resident's `Opening` in the state folder, with the `host.toml` attachment or none. weir-resident at the revision flume takes (`47487cc3`) gives a store with no attachment no backend.
- `crates/flume/src/served.rs`'s asks `place`, `places`, `commit` and `deliveries` each name a drive, and flume host answers each from `Opened::store(drive)`, opening it first where flume host serves the drive. The `read` document holds `stores` and `closed`.
- `crates/flume/src/host/attach.rs`'s `Accounts::drives` and `attached_drives` give each drive a `host.toml` lists, any id of a drive's form, `host` among them.
- sluice's change `sluice-keeps-the-hosts-own-claims-apart-from-every-drive` opens `sluice_host` through weir-resident's opening with `host` in the place of a drive's id and no attachment, in the state folder, keyed apart from its drives' stores.

The claims this design rests on:

- `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host@ae5c83aa769f`: a message is a `v4.Delivery` of `flume_host`, keyed `message/<stream>/<role>/<token>`, and a recipient's position for messages is its position there (decisions 1, 3).
- `a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89`: the store of the host is in no drive's store, no sync carries it, and no page lists it as a drive (decisions 1, 2, 5).
- `flume-host-opens-its-store-before-it-binds-its-socket@d442129e0565`: flume host opens its store of the host and each drive's store before it binds its socket; the store of the host that does not open refuses the start, and a drive's store that does not open holds back no other (decision 4).
- `flume-host-serves-each-drive-an-attachment-or-a-held-place-names@647f899c4a49`: flume host serves the drives its attachments and its held places name, and its store of the host (decisions 2, 6).
- `a-store-of-a-drive-is-named-by-its-store-and-its-drive@6595f01b25ab`: each store id names one object, so `flume_host` names no drive's store (decision 6).
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`: the store of the host opens through weir-resident's one opening (decision 1).
- `flume-store-gives-each-open-stores-sync-read-at-the-ask@3b81e2ba409d`: the stores' document gives the store of the host's sync (decision 5).
- `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@36b5e0c11622` and `a-reader-keeps-its-own-position@17a93cd4be84`: each store's deliveries are read, handed over and confirmed in that store, so a message left in `flume_local` stays owed there (decision 3).
- `reads-go-through-the-resident@69134e5825d7`: every process reaches the store of the host through flume host's socket (decision 2).
- `places-are-independent@af686a57affd`: the store of `local` that does not open holds back no other (decision 4).
- `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed` and `code-outside-a-profile-names-no-tool`: the store of the host goes through the drive store seam's `DriveStores`, whose profiles are flume host's slots, the socket and the fakes, and the core names no tool (decision 2).
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: each comment that named `a-message-to-a-roles-address-is-a-delivery-of-the-store-of-local` names the claim that supersedes it.
- `no-drives-id-is-host@d6a1fa9f1f0a`, proposed by sluice's change and not yet accepted: weir's form of a drive's id refuses `host` once the person accepts it (decision 6).

The claim this design departs from:

- `a-history-that-only-its-host-holds-lives-in-the-data-folder@7c5f580fad49` puts a tool's store of the host in its data folder, `~/.local/share/flume/stores/flume_host/`. weir-resident's opening at `47487cc3` takes the state folder alone, so `flume_host` is in `stores/` of flume's state folder, beside every drive's store, `flume_local`'s among them, which the claim also puts in the data folder. The store of the host moves with them, by weir's opening, in the bolt that carries that claim, and this change writes no folder of its own for it, as sluice's does for `sluice_host`.

## Goals / Non-Goals

**Goals:**

- Every message to a role's address that flume records from now on is an event of `flume_host`, which has no backend on any host, attached or not.
- No drive's store takes a message's event, and no list of the host's drives holds `host`.
- flume host's start rests on its store of the host alone; the store of `local` is a drive's store like any other.

**Non-Goals:**

- No change to what a message, a hand-over, a batch, a wake or a confirm does or prints, to its key or to version 4 of the schema, but for the store that holds a new message.
- No move of a message already in `flume_local`, and no change to the drive a place takes.
- No read of the store of the host past a position by a reader with storage of its own. `flume inbox --after` takes `--drive`, and the store of the host is no drive.
- No refusal of `--drive host` at a launch, and no change to the drive a launch gives its place, which `a-places-drive-is-the-one-its-launch-names@9df68818d6de` sets and another change builds. As `launching`'s "A launch gives its place the drive it names" stands, a launch that names a drive no attachment names gives its place `local`, and no attachment names `host` once decision 6 holds; weir's form of a drive's id refuses it for every tool once `no-drives-id-is-host` is accepted.

## Decisions

### 1. The store of the host is flume's store with `host` in the place of a drive's id

`crates/flume-seams/src/lib.rs` gains `pub const HOST_STORE: &str = "host"`, beside `LOCAL_DRIVE`, the word that flume's store of the host takes in the place of a drive's id, so that `store_id_of(HOST_STORE)` is `flume_host`. Its doc cites `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host` and `a-hosts-own-bookkeeping-stays-apart-from-every-drive`.

flume host opens it with `profiles::drive_store(state, HOST_STORE, None, tasks)`, through weir-resident's one opening, with no attachment: it reads no accounts folder and no `host.toml`, so its backend is always none, and it is never opened again for a change of backend. It speaks the versions the cloud speaks, as every store does, so a message is recorded only where it speaks version 4, as now.

This is the rule sluice's change takes for `sluice_host`: a tool's store of the host is its store opened through weir-resident's opening with `host` in the place of a drive's id and with no attachment. weir owns that opening and a drive's id, and this change uses the opening as it stands.

- Not taken: a store of another name, such as `flume_hostbook`. The accepted claim names `flume_host`, and sluice's is `sluice_host`.
- Not taken: a file of messages in flume's state folder. No host keeps a document of deliveries (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

### 2. `DriveStores` gives the store of the host by `host` and never lists it

`DriveStores::store(HOST_STORE)` gives the store of the host in each profile; `DriveStores::drives` never answers `HOST_STORE`. The trait's docs say so. So every caller that takes a store by its word, `read_store`, `commit_deliveries`, `log_recorded`, `confirm`'s commits, reaches the store of the host unchanged, and every caller that walks the drives, the places' reads, the moves, the controls and the offers, never meets it.

- flume host's `Opened`: `Slots` gains `host: Option<Arc<dyn DriveStore>>`, filled once by `Opened::fill_host` and cleared by `shut`. `store(HOST_STORE)` and `open_store(HOST_STORE)` give it, or a `Shut` that names the store of the host and why. `drives()`, `open_stores()` and `closed()` read the drives' map alone, so the lead's follows of moves, controls and offers never take it. `Opened::host_store()` gives it to the `read` document.
- flume host's `DriveLead`: `open_host()` opens the store of the host as decision 1 says, keeps the `OpenDrive` in a field of its own beside `drives`, which `close` clears with the rest, and fills the host slot. `open_drive(HOST_STORE)` answers at once from the host slot, and `follow` and `served` never take `host`, so no run of the lead opens it again or shuts it.
- The socket's `SocketDrives`: `store(HOST_STORE)` is `SocketDrive::new(socket, HOST_STORE)`, whose asks name `"drive": "host"`; flume host answers them from `Opened::store`, as for a drive. `drives()` asks `drives`, which `Opened::drives` answers, so it never holds `host`. No ask is added, and the socket's module doc says that an ask names `host` for the store of the host.
- The fakes' `FakeDriveStores`: a field `host: Arc<FakeDriveStore>`, `flume_host`, open in every world. `store(HOST_STORE)` and `open(HOST_STORE)` give it, `host()` names it for a test, `speak` reaches it, and `drives()` and `open_stores()` leave it out.

- Not taken: a method `DriveStores::host()`. Each delivery read and commit keys its store by a word, so the store of the host would need a branch at each of them, and the word is the one sluice's opening and weir's form already give it.
- Not taken: keeping it in the drives' map and filtering `host` out of each list. Each walker would need to leave it out by value, as sluice's design says of a `Drive::host()`.

### 3. A message is recorded in the store of the host, and every store's deliveries are read as before

`record_message` takes `HOST_STORE` where it took `LOCAL_DRIVE`: the check that the store speaks `DELIVERIES`, `read_store`, `commit_deliveries` and `log_recorded`. Its refusal names the store of the host, `flume_host`, where it named the drive `local`. The module's comment and `record_message`'s cite `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host` in the place of the superseded claim.

`read_deliveries` reads the store of each drive that `drives()` gives and then the store of the host, under `HOST_STORE` in `Read::stores`, or names it in `Read::unread` where it cannot be read, as for a drive. Nothing else in `deliveries.rs` changes: `drive_of`, `owing`, `confirm`, the batch and the inbox find a message's store by its key, so a message already in `flume_local` is read, handed over and confirmed in `flume_local`, and a new one in `flume_host`. `CollectedMessage::drive` is `host` for the store of the host, and `local` for a message left in `flume_local`.

`log_recorded` names the store of the host, `flume_host`, for a delivery of `HOST_STORE`, and the store of the drive for every other.

- Not taken: a move of each message of `flume_local` into `flume_host` at the start. A delivery is recorded once and never changes (`a-delivery-is-recorded-once-per-key-and-never-changes`), and a recipient's position in `flume_local` already counts it.
- Not taken: an inbox that gives a message no drive. A reader of the inbox's JSON reads `drive` for each delivery, and a message left in `flume_local` still names `local`.

### 4. The store of the host gates the start; `local` is a drive like any other

`serves` calls `DriveLead::open_host()` where it called `open_drive(LOCAL_DRIVE)`, and refuses the start with "flume's store of the host, flume_host, did not open, so flume host does not serve: <why>", binding no socket. Then `open()` opens each served drive, `local` among them, and each that does not open stays closed in its slot with its words, which the first run of the lead says. `serves`' doc says so, citing `flume-host-opens-its-store-before-it-binds-its-socket`.

- Not taken: keeping `local`'s refusal of the start beside the store of the host's. The claim names the store of the host alone, and a closed `local` refuses its own launches with its words while the other drives' places go on (`places-are-independent`).

### 5. The stores' document gives the store of the host apart

The `read` document gains `"host": {"store": "flume_host", "sync": <sync>}`, beside `stores` and `closed`, from `Opened::host_store()`, its sync read at the ask as each store's is. `stores` and `closed` hold the drives' stores alone. `flume store` prints the document as it stands, with or without `--json`. The socket's module doc gives the field.

- Not taken: leaving the store of the host out of the document. `flume-store-gives-each-open-stores-sync-read-at-the-ask` gives each open store's sync, and the store of the host is open.
- Not taken: an entry of `stores` with the drive `host`. No page lists the host's bookkeeping as a drive.

### 6. flume host serves no drive named `host`

`flume_host` would also be the store id of a drive whose id is `host`. So `attach.rs`'s `Accounts::drives` and `attached_drives` leave out a drive `host` that a `host.toml` lists, and `DriveLead::served` leaves out a held place's drive `host`. A launch that names `host` then gives its place `local`, as for any drive no attachment names. A comment at each cites `a-store-of-a-drive-is-named-by-its-store-and-its-drive` and `no-drives-id-is-host`.

- Not taken: refusing `--drive host` at flume's launch now. weir owns a drive's id and takes the rule into its form for every tool once `no-drives-id-is-host` is accepted; flume's launch rule already gives such a place `local`.

### 7. Tests

Each scenario of the delta specs is one test, named in its spec:

- `crates/flume-fakes/tests/fakes.rs`: `the_fake_store_of_the_host_is_no_drive`.
- `crates/flume-conformance/tests/engine.rs`: `a_world_holds_the_store_of_local_alone` also asserts that the fake store of the host is open and listed as no drive.
- `crates/flume-conformance/src/engine/`: `messages.rs`' `records` and `messages` read the store of the host, and its scenarios' names say the store of the host; `deliveries.rs`' `an_end_and_a_message_in_two_stores` and its position scenario record the message in the store of the host; `batches.rs`' and `standing_roles.rs`' messages are recorded there; `end_delivery.rs`' positions of `east/planner` are read there; and `deliveries.rs` gains `a_message_an_earlier_release_recorded_stays_in_local`. They run under `the_engine_passes_its_scenarios`.
- `crates/flume/src/resident.rs`: `a_store_of_the_host_that_does_not_open_refuses_flume_hosts_start`, from `a_store_that_does_not_open_refuses_flume_hosts_start` holding the folder of `flume_host`; `the_store_of_local_that_does_not_open_holds_back_no_other`; `the_store_of_the_host_reads_no_host_toml`; `flume_host_serves_no_drive_named_host`.
- `crates/flume/src/served.rs`: `the_store_of_the_host_is_listed_as_no_drive`; `a_read_gives_the_store_of_the_host_apart`.
- `crates/flume/tests/commands.rs`: `store_asks_flume_host` asserts the document's `host`.

### 8. The site names the store of the host

`site/src/content/docs/reference/state.md`: the tree gains `stores/flume_host/`, flume's store of the host, which holds each message to a role's address, reads no `host.toml` and never syncs; the passage on deliveries says a message is a delivery of the store of the host. `reference/commands.md`: flume host's start rests on the store of the host, `local`'s store that does not open stays closed, and the stores' document gives `host`. `guides/callers-and-holds.md`: a recipient's positions are one in each drive's store and one in the store of the host, which holds every message.

## Risks / Trade-offs

- [A message recorded in `flume_local` before this release stays there, and weir's next landing lets `local` sync like any drive] → It is read and confirmed there as now, and expires after the host's span. How `local` joins the cloud is the join's (`a-drive-joins-the-cloud-by-turning-on-its-sync`), which an agent carries out after the host's messages are confirmed.
- [A host whose `flume_local` does not open now starts flume host, where it refused before] → Its launches that name no drive are refused with the store's words, and the first run of the lead says them once; the service manager no longer restarts flume host in a loop for one drive.
- [A host holds a `host.toml` or a held place that names a drive `host`] → No maker gives that id. Such a place's reads reach the store of the host and find nothing. The Migration Plan looks for one first.
- [A reader with storage of its own that is also a role's address reads no message past its position] → `--after` reads a drive's store, as before; a message to such an address is read through its inbox's batch alone.
- [`flume inbox --json` gives `host` where it gave `local` for a new message] → The field holds the word of the store that holds the delivery, as for every delivery.

## Migration Plan

On each host, before it takes the release:

1. Look in each `host.toml` of flume's accounts folder, and in `flume status --json`'s places, for a drive whose id is `host`. None is expected. Where one is there, the operator's agent ends its places and moves the file aside by hand.
2. Take the release and restart `flume host`. It opens `stores/flume_host/` at its start, and records each new message there.

Rollback: a release before this change records new messages in `flume_local` again, and reads none of `flume_host`; a message recorded in `flume_host` is then owed to no one, and the sender messages again.
