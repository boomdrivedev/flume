# Proposal

## Why

A person reads the Construction lane to see what runs, in what order the rest waits, and what starts next. The user, 2026-12-07: "there doesn't seem to be any rhyme or reason to the order of everything in the construction column. It seems like there should be some better design for being able to look and see what's running, know what the order is, and know what's running next". The cloud learns flume's status from flume's store (`the-cloud-learns-flumes-status-from-flumes-store`), and today the store holds no place's stream or priority and no stage that waits for room: a wait for room reaches the cloud only as a stage with no run.

The accepted claim `flumes-store-records-each-wait-for-room-and-each-priority@f60919f19f72` says what the store holds. This change is flume's part of it. The order of the waiting stages is not in it: flume host sends that order in the host's capacity (`the-cloud-shows-flumes-own-start-order-of-the-waiting-stages`), which the change `a-hosts-capacity-lists-its-waiting-stages-in-start-order` of this bolt builds.

## What Changes

- Version 3 of flume's store schema, `crates/flume-events/schema/v3/`, holds four events, each naming `boomdrive.host.report`:
  - `PlaceLaunched`: version 1's eight fields, and the place's `stream` and `priority`.
  - `PlacePriorityChanged`: the place's new `priority` and `changed_at`.
  - `RoomWaitBegan`: a stage of the place, by its name, that waits for room, and `began_at`, when flume first read the wait.
  - `RoomWaitEnded`: that stage, which waits for room no more, and `ended_at`.

  Versions 1 and 2 keep their trees. weir's generator writes `src/generated/v3.rs`.
- Version 3 is not spoken. flume-events keeps listing versions 1 and 2 as the versions the cloud speaks, until the commit that follows the cloud's mark of version 3 (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`). The drive store seam says whether a store speaks a version. flume commits an event of version 3 only to a store that speaks it, and commits `v1.PlaceLaunched` and no other event of version 3 to a store that does not. A store that does not speak version 3 works as it does today.
- A launch commits `v3.PlaceLaunched` with its place's stream and priority, whoever launched it, where the place's store speaks version 3.
- A caller's change of a place's priority commits `PlacePriorityChanged` before flume writes it. Where the store refuses, flume changes nothing and answers the store's words.
- Each write of a place's held state commits, with the run ends it records, `RoomWaitBegan` for each stage that now waits for room and whose wait the store does not hold, and `RoomWaitEnded` for each stage whose wait the store holds and that waits no more: it started, it was held, its place's work is over, or it left the wait in any other way. Where the store refuses, flume writes nothing, and the next settle reads the wait again. A stage that waits again is a new wait with its own time.
- flume's fold and the LiveStore profile's tables read the new events alike. The place's priority is its newest change's, else its launch's. A `PlaceEnded` also ends each wait of its place that stands open. The guard of a repeated commit takes a wait's begin, a wait's end or a change of priority once, and refuses one of a place the store does not hold.
- The fake drive store speaks the versions a test gives it, flume-events' spoken versions where none, and refuses an event of a version it does not speak, as weir-resident's commit does.
- Status and the store agree on a place's stream, its priority and its stages that wait for room, for each place that the store holds launched in version 3.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: version 3 and its four events, their fields, bounds, permissions and examples; the versions, names and generated Rust that hold it.
- `drive-stores`: the launch's stream and priority, a change of priority, each wait for room's begin and end, what a store that does not speak version 3 is given, the guard's repeats and refusals of the new events, and status's agreement with the store.
- `drive-store-profile`: the tables give what version 3's events mean, a place's end ending its open waits among it.
- `seam-contracts`: the drive store says whether it speaks a version of flume's store.
- `seam-fakes`: the fake drive store speaks the versions a test gives it and refuses an event of any other.

## Impact

- `crates/flume-events`: `schema/v3/` with its four events and `shared.schema.json`; the generated `v3.rs`; `LaunchFacts`, `PlaceFacts` and a new `RoomWaitFacts`; the events made from a place's facts; `Places::apply` and `Places::admit`; `Event::place`.
- `crates/flume-seams`: `DriveStore::speaks`; `StageHeld.wait_recorded`, the time of the wait that the store holds open for a stage.
- `crates/flume-core`: `drive.rs` (the launch's facts by the store's versions, the wait's events); `held.rs` (the write's commit of run ends and waits); `room.rs` (the change of priority).
- `crates/flume`: the LiveStore profile's `places` table gains the stream and the priorities, a new `room_waits` table, and the materializers of version 3 and of `PlaceEnded`.
- `crates/flume-fakes`: the fake drive store's spoken versions.
- `crates/flume-conformance`: the drive store's scenarios of the new events, and status's agreement with the store.
- `site/`: the store's events in `reference/state.md`.
- Other tools: boomdrive-cloud pins version 3 from flume's main once this change lands there, marks it spoken, and gives its own materializers the same steps, a place's end ending its open waits among them (`the-cloud-leads-each-stores-schema`, `each-event-of-a-place-holds-its-own-facts`). A later commit of flume lists version 3 as spoken. Until then, a host's store gets no event of version 3, and the cloud reads it as today.
