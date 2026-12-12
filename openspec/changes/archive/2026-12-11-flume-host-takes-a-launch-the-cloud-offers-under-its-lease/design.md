# Design

## Context

See proposal.md, "Why". What flume has today, on this change's base:

- **The events.** Version 1 of flume's store holds `LaunchOffered` (planning's, under `boomdrive.launch.offer`) and `LeaseTaken` (a host's). The LiveStore profile materializes them into the tables `offers`, one row per launch, and `leases`, and nothing reads either table. `Event::place` gives none for both, and the fold passes over them. `SPOKEN` is 1, 2 and 4.
- **The cloud.** Planning pushes `v1.LaunchOffered` once per offer, again at the same number with a later expiry for each renewal, and at the next number for a replacement (boomdrive-cloud `workers/control-plane/src/planning.ts`). Its reader of flume's store holds the first `v1.LeaseTaken` at the launch's current number that its machine takes, refuses a take under another number as `replaced`, and a second take as `held`; it reads `v1.PlaceEnded` under the lease as the launch's end (`planning/reads.ts`). It renews a taken lease, at half its 30 minutes, only where the take names a host of the cloud's form, `hst-` and 32 hexadecimal digits, and that host's presence is alive.
- **The seam.** `DriveStore` (`crates/flume-seams/src/drive.rs`) gives places, unanswered moves, the host's own delivery events after a number in the settled order, commits, `speaks` and `sync`. Only `deliveries` reads the settled order: the profile reads LiveStore's `events_stream` up to the sync state's upstream head, filtered to its own client id.
- **Acting on another writer's event.** flume host's lead (`crates/flume/src/resident.rs`, `DriveLead::moves`) keeps a wait on each open store's unanswered moves, runs `Engine::answer_moves(drive, host)` on the blocking pool with the host's id from `Accounts::host_of(drive)`, and wakes on each change of the query or once a minute.
- **The launch.** `Engine::launch` and `make_place_whole` (`crates/flume-core/src/launch.rs`) take a repository's folder, resolve the binding, the base, the kind and its locks, the runs, the stream and its terminal and the drive, and only then commit `PlaceLaunched` through `Engine::create` (`held.rs`). A refusal before that commits nothing; one after it commits `PlaceEnded` `refused`. Every place's lease is null: `facts_of_held` gives none. `Engine::launch_notes` is a launch made inside a settle, made safe to repeat by `launch_made`.
- **The clone.** No flume code finds a clone by its address (launching, "flume finds no clone by its address") or clones one. The host keeps its one clone of each repository at `<data>/repositories/<owner>/<name>/<name>.git` (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository@45efe9a370f7`), and the host's configuration names no root of it. `[host]` holds keys that the managed layer alone gives, such as `readers_with_storage`.
- **Room.** `Engine::queue` and `StreamRoom` (`crates/flume-core/src/room.rs`) count a stream's room as a stage's start counts it; `start_waiting` starts what waits.

The claims this design relies on, beside the sources the proposal names:

- the offer and the lease: `a-launch-is-offered-only-to-hosts-that-can-take-it@c52525773db0`, `flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room@5bd96ff64364`, `one-host-at-a-time-holds-a-launchs-numbered-lease@69c336ddaa19`, `planning-renews-a-taken-lease-while-its-host-is-alive@963506ec23e5`, `a-lease-not-renewed-ends-at-its-expiry@d7120d91b694`, `the-drive-gives-its-leases-a-grace-after-an-outage@7d095bb79ee6`, `an-expired-offer-is-neither-launched-nor-acted-on@0b0aca1ba396`, `a-launch-granted-again-starts-from-its-base@f32ae0ee61a3`, `a-host-has-no-runner@d655f73900fe`, `rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone@211f50dab630`;
- the store: `each-leased-event-names-its-lease-and-each-act-runs-once@89dd7b39faef`, `a-places-launch-and-end-are-facts-of-flumes-store-alone@d39ea1e1d997`, `a-place-is-named-in-flumes-store-by-its-trace@d06bd68612ba`, `each-event-of-a-place-holds-its-own-facts@bde0230e4ee6`, `a-reader-keeps-its-own-position@17a93cd4be84`, `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold@a0309a1d1f29`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`, `flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@6ea86f2f96a5`, `a-stores-narrative-draws-its-newest-schema-version@c3bf5db87ba7`, `a-released-schema-version-never-changes@063543dc9215`;
- the place: `a-members-move-on-a-places-question-is-an-event-in-flumes-store@ec0ac551b137`, `a-places-end-reaches-the-cloud-as-an-event-in-flumes-store@5e51637ec149`, `a-places-drive-is-the-one-its-launch-names@74e78ea32aaa`, `a-kind-declares-the-one-input-it-takes@c6bfd59bd74f`, `a-kinds-content-matches-its-locks-hash-at-each-launch@2d99877a2d9a`, `each-place-runs-in-one-stream-that-the-host-declares@6833f74e0ffd`;
- the acts and the seams: `an-act-is-done-only-after-its-event-is-committed@7047238b8340`, `every-act-of-flume-is-safe-to-repeat@ce357261788a`, `code-outside-a-profile-names-no-tool@689dfd51f07b`, `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`, `one-conformance-suite-holds-every-profile-to-flumes-contracts@cfefdcfab3eb`.

## Goals / Non-Goals

**Goals:**

- Each host of a drive reads the drive's offers, takes and declines in one order, so all hosts agree which take holds a lease.
- A place runs on one host for each lease, and on none whose lease expired by its host's clock or was replaced.
- Each offer that a host cannot take has a decline of that host's, naming what it lacks.

**Non-Goals:**

- Cloning, fetching, packing or pruning the host's clones, and any folder of flume's own for them.
- Listing version 5 as spoken. That is the commit that follows the cloud's mark.
- The cloud's pin of version 5, and planning's raise of an uncovered launch from its declines.
- A stream of the drive's own for an offered launch. `an-attached-drives-places-run-in-a-stream-of-the-drives-own@a90a6a265f0c` waits on the person, and an offered launch's stream follows the launch's order as it stands.
- A live control. `LiveControlAsked` stays unread.
- Status of offers. flume host's log says each take, decline, hold and drop.

## Decisions

### 1. The seam reads each launch's offers, takes and declines in the settled order

`DriveStore` gains `offers(&self) -> Result<Vec<OfferFacts>, String>`. `flume-events` folds `v1.LaunchOffered`, `v1.LeaseTaken` and `v5.LaunchDeclined` into one `OfferFacts` for each launch: the newest offer's facts, the newest lease's number, the newest expiry offered at each number, the takes of each number in the store's order (place, host, time), and the declines of each number (host, lack, words, time).

- **The LiveStore profile** reads LiveStore's `events_stream` from 0, filtered to those three names and to no client id, up to the sync state's upstream head where the store has a backend, and the whole log where it has none, as `deliveries` reads its own events today. So it gives only settled events, of every writer.
- **The fake** numbers its own commits once settled. While a test holds its settling, it keeps its own commits out of `offers`, and numbers them after another writer's events taken meanwhile once the test lets it settle, as a sync's rebase orders them.
- **The socket's client** refuses `offers`: flume host alone decides offers. `Opened`, `Moving` and `Shut` forward it.

- Not taken: the tables `offers` and `leases`. They hold the copy's unsettled events, and `offers` keeps one row for each launch, so they cannot say which take came first.
- Not taken: the host's own events alone, as `deliveries` reads them. The first take of a lease is a fact across hosts, and planning holds it so.

### 2. An offer is open while its lease is the launch's newest and live

An offer is open where its number is the launch's newest, the newest expiry offered at that number is after the host's clock, and no settled take names that number. flume host takes or declines only an open offer (`an-expired-offer-is-neither-launched-nor-acted-on`). An older number is never open, so a host never takes a lease that planning replaced.

### 3. flume host decides each attached drive's offers beside its members' moves

`Engine::decide_offers(drive, host)` decides the open offers of one store, and launches the places of settled takes. flume host's lead runs it beside `answer_moves`, for each open store whose drive a `host.toml` names, with `Accounts::host_of(drive)`, on the blocking pool. The lead's wait on a store wakes on each change of its offers, takes and declines, as it wakes on its moves, and once a minute at least, so an expiry by the clock is read.

- Not taken: a pass in `settle_every`. A settle runs over the host, not per drive with the host's id, and the lead already wakes on the store's changes.
- Not taken: the drive `local`. No `host.toml` names it, so no host's id holds a take there, and planning never offers into it.

### 4. An offer's repository is the host's one clone, under the root the host's configuration names

The host already keeps its one clone of each repository at `<data>/repositories/<owner>/<name>/<name>.git`, the folder that `flume launch` takes and every place is cut from (boomdrive's `crates/boomdrive/src/clone.rs`, crew's `nix/modules/runner/clone-dir.nix`). That is the host's one clone (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository@45efe9a370f7`). The managed layer of flume's host configuration names its root, `[host] clones`, an absolute path or a leading `~` the home, read from the managed layer alone as `readers_with_storage` is. flume host finds an offer's repository only at `<clones>/<owner>/<name>/<name>.git`, a bare repository, by the offer's `owner/name`, and launches in the folder `<clones>/<owner>/<name>`, the bare-container layout flume's place profile reads. With no root named, the host has no clone, and lacks the repository of every offer.

One function, `crates/flume/src/host/clones.rs`'s `location(root, repository)`, gives the path. The host profile's `Host::clone_of(repository)` gives the folder where a bare repository stands there, reading the root from the configuration as it stands now. The core reaches it through the host seam alone, and names no tool. flume makes no folder of its own and clones nothing.

This is boomdrive-design's ruling of 2026-12-11, answering this change's question: "take your option (1). The host already keeps its one copy of each repository at <data>/repositories/<owner>/<name>/<name>.git, the folder flume launch takes and every place is cut from ... flume's host configuration names that root, and flume host finds an offer's clone at <root>/<owner>/<name>/<name>.git; no clone there is the lack 'repository', and the offer is declined with it. Make no folder of flume's own and build no cloning." It changes launching's "flume finds no clone by its address" for a launch from an offer alone. It is proposed to Boom as `flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names@0f4f4d19959c`.

- Not taken: a folder of flume's own under its data folder. The host keeps its one clone already, and a second folder makes a second copy.
- Not taken: a search of the host's folders, or an ask of another tool. flume finds no clone by its address and asks no tool where a repository is; the configuration's root is the one word it reads.

### 5. A host takes an offer only where the launch's own resolution finds nothing lacking

Before it takes an offer, flume host makes the launch's own resolution with no write, as `make_place_whole` makes it before `create`, and names the first thing it lacks, in this order:

1. `repository`: no clone of it, or the clone gives no binding or base that a launch reads;
2. `kind`: the kind does not resolve in the clone at its base, no lock records it or its hash, it asks for more than flume runs, or the offer does not give the input it declares (`a-kind-declares-the-one-input-it-takes`);
3. `stream`: the offer's stream, else the one the host gives the repository and kind, is not declared, or its multiplexer names a terminal flume does not carry;
4. `room`: a stage would wait for room in the stream now: a stage already waits there, or its running agents are not under the host's bound and the stream's less what its other labels hold reserved.

The order runs from what lasts to what passes: without the clone nothing else reads, and room changes each minute. Readiness is not foreseen: it runs at the launch.

### 6. A place launches only from the first settled take of its lease

flume host commits `v1.LeaseTaken` with the launch, the number, a new place's id (a new trace's 32 hexadecimal digits), the host's id and the time, once for each number: the guard against a repeated commit takes no second take of a number that the host's copy holds a take of by the host. It launches the place only once its take is settled and is the first take of that number in the settled order, and only while the lease's newest expiry is after its clock. A host whose take is not first launches nothing and commits nothing more for that number. A take settled after its expiry waits: planning renews a taken lease while its host is alive, or replaces it, and a replacement leaves the take with no place.

Each decision reads the store again, so a restart between the take and the launch launches the place once: a settled take of the host's whose place the store does not launch is launched, and one the store launches is left (`every-act-of-flume-is-safe-to-repeat`). It is proposed to Boom as `flume-host-launches-a-place-only-from-the-first-settled-take-of-its-lease@a3f15768d3dc`.

- Not taken: a launch at the take, ended once another take proves first. Two agents would start on one launch, and the loser's worktree and agent would end again.
- Not taken: the profile's `leases` table as the holder. It holds unsettled takes and the last one it materialized.

### 7. The launch from a take is the offer's, under its lease, with no recipient

The place takes the take's place id, the clone's folder as its repository, the offer's drive, kind, name, brief, base, stream, priority, intent and held submission where the offer gives each, and no recipient. Its `PlaceLaunched` names the lease, and every later event of the place takes its lease from the store's `PlaceLaunched`, as `facts_between` reads it, in place of none (`each-leased-event-names-its-lease-and-each-act-runs-once`). The drive's members answer its questions by moves in the store, and planning reads its end from its `PlaceEnded`, so the launch is not refused for naming no recipient. It is proposed to Boom as `a-place-launched-from-an-offer-names-no-recipient@d8acee62dbf5`.

A launch from a won take that flume refuses after its `PlaceLaunched` ends `refused` as any launch does. One it refuses before then, where something changed since the check of decision 5, commits the place's `PlaceLaunched` with the offer's name, kind and repository, the base offered or the clone's default branch, and no branch, then its `PlaceEnded` `refused`, in one commit, so planning ends the launch and renews no lease that no place holds. flume host says the refusal's words in one line.

### 8. A decline is version 5's one event, once for each lack

`crates/flume-events/schema/v5/` holds `LaunchDeclined`, under `boomdrive.host.report`, with `launch`, `lease`, `host`, `lack` (`repository`, `kind`, `stream` or `room`), `words` (1 to 1000 characters) and `at`, and a `shared.schema.json`. `flume_events::DECLINES` is 5. `Event::place` gives none for it, the fold passes over it, and the profile takes it into no table. flume host commits a decline of a number only where its newest decline of that number names another lack or there is none, and only to a store that speaks version 5. It takes the offer once it lacks nothing. It is proposed to Boom as `a-host-declines-an-offer-once-for-each-lack-it-names@adabcde13379`.

- Not taken: the event in version 3, which is not spoken. Each version is one change's events, and the cloud marks each once its own reader is ready.
- Not taken: a decline at each decision. Every host would commit one each minute for each offer it cannot take.
- Not taken: a decline for a lack of input words. A host lacks a repository, a kind, a stream or room; what the launch itself lacks is the kind's.

### 9. The cloud renews the lease, and flume holds its expiry

A lease's expiry is the newest expiry offered at its number. flume commits no renewal of its own (`planning-renews-a-taken-lease-while-its-host-is-alive`). flume host keeps the host's presence through its socket, which is what planning renews by. The cloud's planning store keeping these events under another name (`the-cloud-keeps-each-drives-launches-in-rollways-store@69a72cf8635e`, waiting on the person) changes nothing that flume reads or writes: the offer and the take stay in flume's store.

### 10. A place past its lease's expiry starts and submits nothing

While its lease's expiry is at or before the host's clock, a place starts no stage run and submits nothing to its merge queue; its running agent goes on. A renewal at its number lets it go on. The settle reads each leased place's lease from the store's offers of its drive. flume host says once, for each expiry, that the place waits on its lease. It is proposed to Boom as `a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing@485996806126`.

The two claims meet here. flume does not act on an offer whose lease expired by its clock (`an-expired-offer-is-neither-launched-nor-acted-on`), so no second landing can come of a lapse. The drive gives its leases a grace after an outage (`the-drive-gives-its-leases-a-grace-after-an-outage`), and planning renews then at the same number, so the place goes on from where it stood.

- Not taken: a drop at the expiry. Every place of a host would end at each outage of the cloud, which the grace keeps.
- Not taken: a hibernate at the expiry. A kind that does not hibernate cannot, and the agent that goes on works one stage at most past the expiry.

### 11. A replaced lease drops its place

Where the settled order offers a place's launch at a newer number, flume host drops the place as `flume drop` does: it commits `PlaceEnded` `dropped` under the place's own lease first, then ends the agent and tidies (`a-host-has-no-runner`, `a-launch-granted-again-starts-from-its-base`). Planning refuses that end as `replaced`, which changes nothing.

## Risks / Trade-offs

- [The cloud does not speak version 5] → No host commits a decline until a commit lists version 5 as spoken, and planning sees an offer no host can take as offered. Hosts still take and launch offers. The cloud pins version 5 from this change's revision and marks it, and the commit that lists it follows.
- [No root named] → A host whose managed layer names no `[host] clones` lacks the repository of every offer, and declines each with `repository` once the store speaks version 5. The host's configurer sets the root to the folder where the host keeps its clones. Tests name a scratch root holding a bare clone.
- [A take that does not settle] → A host cut off from the cloud never sees its take settled, so it launches nothing, and the offer expires by its clock. Planning offers it again.
- [The host's clock and the cloud's differ] → A place may start or submit for a few seconds past the cloud's expiry, or wait a few seconds before it. A replacement drops it all the same.
- [Two agents across a lapse] → A host cut off for longer than a lease keeps its running agent until its stage ends, while another host runs the next number. The old place starts and submits nothing past its expiry, and drops once its sync brings the replacement.
- [A refused launch after a won take] → The commit of decision 7 ends the launch in the cloud with `refused` and no words; the host's log holds the words.

## Migration Plan

No held state changes. A host takes offers once its managed layer names `[host] clones`. Version 5 adds a folder of the schema, and versions 1 to 4 keep their trees. A rollback to a release before this one opens no store that holds a `v5.LaunchDeclined`, so a rollback is safe only while version 5 is not spoken. A place launched from an offer by this release stands in the held state as any place does.

The narrative `flumes-store-and-its-events` is proposed anew as `flumes-store-and-its-events@915e9445e0f1`, drawing version 5 and including the five decisions above (`a-stores-narrative-draws-its-newest-schema-version`).
