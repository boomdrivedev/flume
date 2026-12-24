# Proposal

## Why

Boom rules that status gives each fact that flume holds or reads of a
place, each setting with where it came from, and the one reason that
holds each stage that waits to start
(`status-gives-each-fact-of-each-place-with-where-it-came-from@7e50244ba64a`,
its proposed version `@f374b82db4ee`, and `flumes-status@82786dfe066d`,
its proposed version `@bd89b19d8572`). On this bolt every stage that
waits for room and that no want of room holds reads as short of the
host's room, though stages ahead of it in turn or a process of its
conversation hold it. A hold and a failed readiness are given only as
the place's one move waited on. Status gives no stage its own reason,
no wait the host's bound, no place its brief, and no priority or pool
its source.

## What Changes

- Each stage that waits to start gets the one reason that holds it, the
  first in this order: a hold, its place's readiness, its conversation,
  a pause, room, an account, its turn. The order comes from
  `@f374b82db4ee`, which adds the readiness and the conversation to the
  accepted list in the places where they hold.
- A stage waiting for room whose room and account are free waits its
  turn, with how many stages ahead of it can start. One function gives
  that count, and the start and status both read it. A stage whose
  conversation a process still runs waits on that process, with each
  process or what flume could not read. The host's room names the
  host's bound. The host's room comes before an account.
- Each stage of a place's status gives its `waits`: a hold with its
  words, a failed readiness with its step, or the want of its entry in
  the host's queue, each with since when.
- Each stream's status gives each stage of its live places that waits
  on its caller's word, on hold or on a failed readiness, with its
  reason. The person's form gives each stage that waits in the stream,
  in the queue or on its caller, as `waits:` and its reason.
- Status gives the place's input, its brief whole and its parameters'
  file. It gives the place's priority with its source: the launch, an
  offer, a fix's base place, the earlier place of a place for notes, a
  role's entry, a caller's change or a live control with its id. It
  gives the agent's pool and each stream's pool with its source, the
  stream's or the host's.
- flume host's socket of version 4 names a stage waiting its turn or on
  its conversation as lacking the host's room, as before. That version
  of the cloud's schema names no other room.
- The site's state reference, its agent-settings guide, its commands
  reference and its front page say the same.

Outside this change:

- What flume's store records. The bolt's store holds each place's
  stream and priority at its launch as `v3.PlaceLaunched`, each change
  of its priority as `PlacePriorityChanged`, and each wait for room as
  `RoomWaitBegan` and `RoomWaitEnded`, which a start, a hold or the
  place's end closes
  (`flumes-store-records-each-wait-for-room-and-each-priority@f854b7e2a282`,
  `version-three-of-flumes-store-holds-each-places-stream-priority-and-waits@77af77efdf69`).
  The change of a place's stream is a live control's move, which the
  change `a-live-control-moves-work-to-another-stream-for-its-later-agents`
  on this bolt builds: it records the move by the control and its done
  answer, gives `StreamFrom::Move` with the control's id, and gives the
  agent's stream
  (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents@bab1931c718f`).
- The list's line, which names whom a place waits on and gives no
  reason.
- A version of the host socket's schema with a turn or a conversation
  among the rooms a stage lacks, which is the cloud's to publish.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `place-status`: status gives a place's input and its priority with
  its source, its agent's pool with its source, and each stage that
  waits to start with the one reason that holds it.
- `host-queue`: each stage in the queue gives the one reason in the
  claim's order, its turn with how many stages ahead of it can start,
  and the host's bound with the host's room.
- `streams`: each stream gives its pool with its source and each stage
  of its places that waits on its caller, and the person's form gives
  each waiting stage's reason.
- `host-socket`: a stage waiting its turn or on its conversation, or
  short of the host's room at any bound, lacks the host's room in
  version 4.

## Impact

- `crates/flume-core/src/answer.rs`: `RoomWanted` gains `conversation`
  and `turn`, and `host` its `bound`; `StageStatus` gains `waits`, a new
  `StageWait`; `StreamStatus` gains `waiting_on_caller` and `pool_from`;
  `PlaceStatus` gains `brief`, `params` and `priority_from`.
- `crates/flume-core/src/room.rs`: the want's order, the count of the
  stages ahead, which `must_wait` and status both read, and each
  stream's pool with its source.
- `crates/flume-core/src/status.rs`: each stage's `waits` from the same
  read of the queue as the host's part.
- `crates/flume-seams/src/held.rs`: `HeldState::priority_from` and
  `AccountHeld::pool_from`, each read as before where a document holds
  none; `crates/flume-seams/src/launch.rs`: the launch's priority
  source, which only flume gives.
- `crates/flume-core/src/accounts.rs`, `launch.rs`, `fixes.rs`,
  `notes.rs`, `offers.rs`, `wake.rs` and `live_controls.rs`: each
  source recorded where its value is.
- `crates/flume/src/commands/print.rs`: the person's form of each
  reason, of a stage's `waits`, of the brief, the priority and the pool.
- `crates/flume/src/host/socket.rs`: `lacks` of the new wants.
- The conformance engine's host queue, place status, account pools,
  labels, live controls and streams scenarios;
  `crates/flume/tests/socket.rs`.
- `site/`'s state and commands references, its agent-settings guide and
  its front page.
- A document written before reads with its priority from the launch and
  each start's pool with no source. An earlier release reads a document
  this one wrote and leaves out the two sources, which it does not know.
