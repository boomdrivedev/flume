# Verify: flume-keeps-role-messages-apart-from-every-drive

The work on `change/flume-keeps-role-messages-apart-from-every-drive`, at `f9866d729`, holds the change. The gate's checks pass, every task is done, the change is valid under `--strict`, and each requirement and scenario of its specs is met by the code and by the test that the scenario names.

## The checks

`sluice exec bolt/flume-keeps-role-messages-apart` was run once, with no command after it, for what the head touched against `bolt/flume-keeps-role-messages-apart`. **14 tasks passed and none failed.** sluice recorded the 14 results under their keys for `f9866d7`. `flume:calls` ran its three tests: `a_bolt_the_copy_lacks_is_unlanded_with_no_call`, `a_launchs_record_of_the_default_branch_calls_once` and `reads_of_status_settles_wakes_and_offers_call_no_remote` passed. `seams:lint` had no result that sluice recorded when moon replayed it, so sluice ran it again, and it passed.

## OpenSpec

- `openspec instructions apply --change flume-keeps-role-messages-apart-from-every-drive --json` gives `state: all_done`. All 14 tasks, 1.1 to 6.1, are done.
- `openspec validate flume-keeps-role-messages-apart-from-every-drive --strict` gives `Change 'flume-keeps-role-messages-apart-from-every-drive' is valid`.

## Requirements and scenarios

### seam-contracts

- **The stores of the host's drives.** `HOST_STORE`, `host`, is in `crates/flume-seams/src/lib.rs` beside `LOCAL_DRIVE`. `DriveStores`' docs in `drive.rs` say that `store(HOST_STORE)` gives `flume_host` and that `drives()` never answers `host`.
  - *The store of the host:* `the_fake_store_of_the_host_is_no_drive` in `crates/flume-fakes/tests/fakes.rs` commits a message's `v4.Delivery` to `store(HOST_STORE)`. It asserts that the id is `flume_host`, that the store gives the delivery, that the store of `local` gives none, and that `drives()` and `open_stores()` give `local` alone.
  - *A drive with no store* and *Each drive's store* are unchanged, and their tests stay.

### seam-fakes

- **The fake stores keep each drive's events apart.** `FakeDriveStores` holds `host: Arc<FakeDriveStore>`, `flume_host`, in every world. `open`, `get` and `store` give it for `host`, `host()` names it, and `speak` reaches it. `drives()` and `open_stores()` read the drives' map alone.
  - *A world's stores:* `a_world_holds_the_store_of_local_alone` in `crates/flume-conformance/tests/engine.rs` asserts `drives()` is `["local"]`, the store of `host` is `flume_host` with no places, `open_stores()` is `["local"]`, and the fake host names no attached drive.

### deliveries

- **A message's delivery key.** `record_message` in `crates/flume-core/src/message.rs` checks, reads, commits and logs in `HOST_STORE`, and its refusal names `flume_host`.
  - *A message recorded:* the engine's `a_message_recorded` reads the record from the fake store of the host and asserts that the store of `local` holds no delivery. The core's `a_message_is_a_delivery_of_the_store_of_the_host` asserts that the key is in the store of the host alone, that the delivery is logged "in the store of the host, flume_host", and that its drive is `host`. A store of the host that speaks versions 1 and 2 refuses the message, naming `flume_host`, and takes nothing.
  - *A message from no one the command names* is unchanged.
- **flume holds a position for each reader with no storage of its own.** `read_deliveries` in `crates/flume-core/src/deliveries.rs` reads each drive's store and then the store of the host under `host`, and names a store it cannot read as unread. `drive_of`, `owing`, `confirm` and the batch find each key's store as before.
  - *One position in each store:* the engine's `one_position_in_each_store` and the core's `a_confirm_commits_in_the_store_that_holds_its_key` record the message in the store of the host. They assert that `ops`'s position in the attached drive's store stands at the end, that its position in the store of the host stays none, and that the message stays owed.
  - *A position moves forward only* and *A hand-over moves nothing* are unchanged in their text. The core's hand-over test now gives `east/planner` an end in `local` where it recorded a message there.
- **A message recorded in the store of local stays there.**
  - *A message an earlier release recorded:* the engine's `a_message_an_earlier_release_recorded_stays_in_local` records a message in the fake store of `local` and runs the inbox with `--confirm`. It asserts that the message is given with `local`, that `local`'s store holds its hand-over and its confirm, that the store of the host holds no event, and that the next inbox gives nothing.

### end-delivery

- **A batch to a recipient holds the deliveries of every store.**
  - *An end and a message in two stores:* the engine's `an_end_and_a_message_in_two_stores` records the message in the store of the host. It asserts that the inbox gives the message with `host`, and that the attached drive's store and the store of the host each hold their own delivery's hand-over and confirm. `every_owed_delivery_given` in `end_delivery.rs` asserts `east/planner`'s position in each store, before and after.

### drive-stores

- **flume host opens its store before it serves.** `serves` in `crates/flume/src/resident.rs` calls `DriveLead::open_host()` first. Where it fails, `serves` refuses with "flume's store of the host, flume_host, did not open, so flume host does not serve: …" and binds no socket. Then `open()` opens each served drive.
  - *A store held by another opening:* `a_store_of_the_host_that_does_not_open_refuses_flume_hosts_start` holds `stores/flume_host` through weir-resident. It asserts that the refusal names the store and its folder and that no socket is bound.
  - *A commit at once* (`a_commit_asked_at_once_after_flume_host_serves`) and *Two drives end to end* (`two_drives_places_go_to_their_own_stores`) stay.
- **A drive's store that does not open holds back no other.**
  - *The store of local held by another opening:* `the_store_of_local_that_does_not_open_holds_back_no_other` holds `stores/flume_local`. It asserts that flume host binds its socket and that a `commit` naming `host` is taken and read back. It also asserts that the `read` document has no open stores of a drive and names `flume_local` closed, with words that name its folder.
  - *A store that does not open holds back no other* (`a_drives_store_that_does_not_open_holds_back_no_other`) stays.
- **flume's store of the host belongs to no drive.** `Opened`'s `Slots` holds `host` apart from `open` and `unopened`. `fill_host` fills it, and `shut` clears it. `store`, `open_store` and `host_store` give it, and `drives`, `open_stores` and `closed` never do. `DriveLead::open_host` opens it with `profiles::drive_store(state, HOST_STORE, None, tasks)`, and `close` clears it. `follow` returns at once for `host`, and `open_drive(HOST_STORE)` answers from the slot.
  - *The store of the host on an attached host:* `the_store_of_the_host_reads_no_host_toml` asserts these things beside a `host.toml` naming `d1` and one that does not read:
    - the store of the host has backend `None`, its folder `stores/flume_host` holds the leader's lock, and it holds the committed delivery;
    - `d1` syncs at the cloud's origin and holds none of the message;
    - a second `open()` leaves the store of the host as it was, and `close` clears it.
- **flume host serves no drive named host.** `attached_drives` and `Accounts::drives` in `crates/flume/src/host/attach.rs`, and `DriveLead::served`, filter out `host`. Each cites `a-store-of-a-drive-is-named-by-its-store-and-its-drive` and `no-drives-id-is-host`.
  - *A drive named host:* `flume_host_serves_no_drive_named_host` sets a `host.toml` naming `d1` and `host`, and a held place whose drive is `host`. It asserts that `served()` is `d1` and `local`, that the store of the host has no backend, that `open_drive("host")` answers from its slot, and that `stores/` holds only `flume_d1`, `flume_host` and `flume_local`.
- **The store of the host is listed as no drive.**
  - *Asks over the store of the host:* `the_store_of_the_host_is_listed_as_no_drive` in `crates/flume/src/served.rs` commits by a `commit` ask naming `host`. It asserts:
    - `drives` answers `["local"]`;
    - `deliveries` gives one for `host` and none for `local`;
    - `SocketDrives::store(HOST_STORE)` has the id `flume_host` and reads the delivery.

### command-line

- **store asks flume host for flume's store.**
  - *Asked through the resident:* `store_asks_flume_host` in `crates/flume/tests/commands.rs` asserts that the document's `host` is `{"store": "flume_host", "sync": {"backend": "none"}}`, that `flume_local` is the one store with the place, and that `stores/flume_host` is a folder of the state folder.
  - *No flume host* is unchanged.
- **The stores' document gives the store of the host apart.** `stores_document` takes the store of the host and gives `host` beside `stores` and `closed`, with its id and its sync read at the ask. The socket's module doc and `LeadAsk::Read` give the field.
  - *A read of a host's stores:* `a_read_gives_the_store_of_the_host_apart` seeds the store of the host with one message. It asserts that `host` is `{"store": "flume_host", "sync": {"backend": "none"}}`, that `stores` holds `flume_local` alone with its place, and that `closed` is empty.

### The site and the claims

- `reference/state.md`, `reference/commands.md` and `guides/callers-and-holds.md` say what task 5.1 says: flume's store of the host, the start that rests on it, `local`'s store that stays closed, and the document's `host`.
- The core, the seams, the fakes, the conformance suite and the `flume` crate cite `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host` and `a-hosts-own-bookkeeping-stays-apart-from-every-drive` where they name the store of the host, and name no tool. No comment still cites `a-message-to-a-roles-address-is-a-delivery-of-the-store-of-local`.

## Notes

- In `reference/state.md`'s tree, the line `stores/flume_host/` is between `stores/flume_<drive>/` and the files indented under it. Those files, `eventlog.db`, `state<hash>.db` and `leader.lock`, are the same in each store, so the tree is still true. But they now read as `flume_host`'s alone. This does not hold back the archive.
- The proposal's Impact names `crates/flume/src/profiles.rs`. The work does not change that file, because `profiles::drive_store` already opens a store with no attachment, as design decision 1 says.
