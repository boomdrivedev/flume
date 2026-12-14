# Proposal

## Why

flume records each message to a role's address as a delivery of the store of the drive `local`, and so makes `local` a drive unlike every other: its store holds the host's own facts beside its places, and it alone refuses flume host's start when it does not open. The person ruled on 2026-12-13 that no drive is special and that a host's own bookkeeping stays apart from every drive: a message to a role's address is a delivery in flume's store of the host, which belongs to no drive and never syncs (`a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host@ae5c83aa769f`, `a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89`). sluice makes the same move for its worktree claims in `sluice-keeps-the-hosts-own-claims-apart-from-every-drive`, and this change keeps flume's store of the host by the same rule.

## What Changes

- **flume keeps a store of the host.** flume host opens `flume_host`, flume's store of the host, through weir-resident's one opening with `host` in the place of a drive's id, with no attachment, no `host.toml` read and no backend. It belongs to no drive and never syncs.
- **A message is a delivery of the store of the host.** A message to a role's address is recorded there, keyed `message/<stream>/<role>/<token>` as now. Each hand-over and confirm of it is committed there, and a recipient's position for messages is its position in that store.
- **A message recorded before this change stays where it is.** flume reads, hands over and confirms a message already in `flume_local` in `flume_local`, as it reads every store's deliveries, until it is confirmed or expires.
- **The store of the host gates flume host's start.** flume host opens its store of the host and the store of each drive it serves before it binds its socket. Its store of the host that does not open refuses the start. The store of `local` that does not open stays closed with its words, as every other drive's store does, and holds back no other.
- **The store of the host is listed as no drive.** The `drives` ask answers the drives alone. The `read` document, which `flume store` prints, gives the store of the host apart, under `host`, with its id and its sync, and never among the stores of the drives. An ask that names `host` reaches the store of the host. An attachment or a held place that names a drive `host` gives flume host no drive, since `flume_host` would then name two objects.
- **The inbox names `host` for a message.** `flume inbox` gives each message with `host` as the drive of its store, where the store of the host holds it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `deliveries`: a message to a role's address is a delivery of the store of the host, and a recipient's position for messages is its position there; a message recorded in the store of `local` stays there.
- `drive-stores`: flume host keeps a store of the host that belongs to no drive; it opens it before it binds its socket, and its failure, not `local`'s, refuses the start; the store of `local` that does not open holds back no other; flume host serves no drive `host`.
- `end-delivery`: a batch, an inbox and status give each message of the store of the host with `host` as the drive of its store.
- `command-line`: the stores' document, and `flume store`, give the store of the host apart from the stores of the drives, with its id and its sync.
- `seam-contracts`: the stores of the host's drives give the store of the host by `host`, and list it as no drive.
- `seam-fakes`: the fake store of the host is open in every world beside `local`'s, and is listed as no drive.

## Impact

- `crates/flume-seams/src/lib.rs` and `drive.rs`: the word `host` of the store of the host, and `DriveStores`' contract for it.
- `crates/flume-fakes/src/drive.rs`: the fake store of the host.
- `crates/flume-core/src/message.rs` and `deliveries.rs`: a message recorded in the store of the host, and each read of deliveries reading it.
- `crates/flume/src/resident.rs`, `profiles.rs`, `served.rs` and `host/attach.rs`: the opening of the store of the host at the start, its slot apart from the drives', the asks that name it, and no drive `host`.
- `crates/flume-conformance/src/engine/`: the message scenarios read and record in the store of the host.
- `site/src/content/docs/`: `reference/state.md`, `reference/commands.md` and `guides/callers-and-holds.md` name the store of the host.
- No event, no schema version and no socket ask is added. `flume inbox --json` gives `host` in a message's `drive` where it gave `local`, and the stores' document gains `host`.
