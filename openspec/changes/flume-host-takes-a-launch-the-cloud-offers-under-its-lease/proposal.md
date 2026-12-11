# Proposal

## Why

The cloud's planning offers each launch of a drive by `v1.LaunchOffered` in flume's store of the drive, renews a taken lease while its host is alive, and offers a launch again at the next number once its lease lapses. flume host syncs those offers into its copy of the store and acts on none of them: no host of a drive takes a launch from the cloud, and no host says why it cannot.

Boom holds what each host does with an offer. A host takes a launch only under a lease that planning offered, while it keeps the repository and its stream has room (`flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room@5bd96ff64364`). The flume of one host at a time holds a launch's numbered lease (`one-host-at-a-time-holds-a-launchs-numbered-lease@69c336ddaa19`). A host that cannot take an offer declines it by an event naming the first thing it lacks (`a-launch-is-offered-only-to-hosts-that-can-take-it@c52525773db0`). flume does not launch or act on an offer whose lease expired by its clock (`an-expired-offer-is-neither-launched-nor-acted-on@0b0aca1ba396`), and the drive gives its leases a grace after an outage (`the-drive-gives-its-leases-a-grace-after-an-outage@7d095bb79ee6`). A host has no runner, so flume host is what takes the lease and drops the place of a refused one (`a-host-has-no-runner@d655f73900fe`). The cloud keeps which host holds which launch, and Rollway keeps none of it (`rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone@211f50dab630`). This change is flume's part.

## What Changes

- **BREAKING** flume's store schema gains version 5: `LaunchDeclined`, a host's decline of a launch's offer at a lease's number, naming the host, the first thing it lacks (`repository`, `kind`, `stream` or `room`) and flume's words. Version 5 is not spoken until the cloud's pin marks it, and flume commits no decline to a store that does not speak it.
- The drive store seam reads each launch's offers, takes and declines in the store's settled order, from every writer of the store, so every host of a drive reads one order.
- At each settle, flume host decides each open offer of each store it serves: an offer at the launch's newest lease number, whose newest expiry is after the host's clock, that no settled take holds.
- flume host takes an offer it can run by committing `v1.LeaseTaken` with a new place's id and the host's id from the `host.toml` that the drive's store syncs through. It launches the place only once its take is settled and is the first take of that lease in the store's order, and only while the lease is live by its clock. A host whose take is not first launches nothing.
- flume host finds an offer's repository only at the host's one clone of it, the bare repository `<clones>/<owner>/<name>/<name>.git`, by the offer's `owner/name`, under the root that the managed layer of the host's configuration names in `[host] clones`. No clone there, or no root named, is the lack `repository`. flume makes no folder of its own and clones nothing.
- A place launched from an offer takes the offer's repository, kind, name, brief, base, stream, priority, intent and held submission, runs in the offer's drive, names the lease in each of its events, and names no recipient: the drive's members answer its questions by moves in the store, and its end reaches planning as `PlaceEnded`.
- flume host declines an offer it cannot take by `v5.LaunchDeclined`, naming the first thing it lacks, in the order repository, kind, stream, room. It declines a lease again only where the lack changes, and takes the offer later once it can.
- flume host holds its lease's expiry from planning's renewals at the lease's number, and commits no renewal of its own (`planning-renews-a-taken-lease-while-its-host-is-alive@963506ec23e5`).
- A place whose lease is past its expiry by the host's clock starts no stage run and submits nothing until a renewal reaches the store. A newer lease number for its launch drops the place.

## Capabilities

### New Capabilities

- `launch-offers`: what flume host does with each launch that planning offers in a drive's store: which offers are open, the take and its settled order, the place it launches, the decline and its lack, the lease's renewal, its expiry by the host's clock, and its replacement.

### Modified Capabilities

- `drive-store-schema`: version 5 and its one event, `LaunchDeclined`.
- `drive-stores`: the read of each launch's offers, takes and declines in the store's settled order, and a decline only to a store that speaks version 5.
- `drive-store-profile`: the LiveStore profile reads the offers, takes and declines that its sync backend confirmed, from every writer, and takes version 5's event into no table.
- `seam-contracts`: the drive store seam's read of a launch's offers, takes and declines; the host seam's clone of a repository; a store speaking every version speaks version 5.
- `seam-fakes`: the fake drive store gives its offers in its settled order and holds its own commits unsettled until a test settles them; the fake host gives the clones a test sets.
- `launching`: a launch from an offer names no recipient and is not refused for one, and finds its repository by the offer's address at the host's one clone of it under the configured root.
- `host-configuration`: `[host] clones`, the root of the host's clones, from the managed layer alone.

## Impact

- `crates/flume-events`: `schema/v5/` and its generated `v5.rs`; the version that holds a decline; `Event::place`, the fold and the guard against a repeated commit pass the decline over.
- `crates/flume-seams`: the drive store seam's read of offers, takes and declines, and the facts it gives.
- `crates/flume-core`: the settle's pass over each store's open offers, the take, the launch from a settled take, the decline, the lease's expiry by the host's clock, and the drop of a replaced lease.
- `crates/flume`: the LiveStore profile's read of confirmed events from every writer and its schema of version 5; the host profile's clone of a repository under `[host] clones`, and the configuration's read of that key; flume host's lead deciding each attached drive's offers with the host's id from the `host.toml` that the drive syncs through.
- `crates/flume-fakes` and `crates/flume-conformance`: the fake drive store's settled order, another writer's events and held commits; the engine's scenarios of offers.
- `site/`: the reference of flume's store and of the host's configuration.
- Other tools: boomdrive-cloud pins version 5 of flume's store and marks it spoken, and planning raises a launch as uncovered from its declines (`a-launch-is-offered-only-to-hosts-that-can-take-it`). A later commit of flume lists version 5 as spoken. Until then, a host takes and launches offers, and declines none.
