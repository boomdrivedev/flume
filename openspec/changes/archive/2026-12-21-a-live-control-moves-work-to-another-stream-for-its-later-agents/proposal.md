# Proposal

## Why

A live control's move now gives a live place a new stream, where its
later agents start. Its running agent stays where it opened and counts
against the new stream, and the control and its done answer record the
move (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents@bab1931c718f`).
On this bolt the host that holds a place still answers every move not
done and records nothing, so a long place stands in a stream that no
longer suits its work, and one act of the schema does nothing
(`flume-host-does-each-live-control-and-each-host-answers-it@e969c0a85280`,
`flume-host-does-each-live-control-once-and-its-record-decides-the-answer@08d0fb62ba1f`).

## What Changes

- The host that holds a live place does a `move` of it once, in the
  store's settled order, through one write of the place's document. The
  write gives the place the stream asked, from `move` and naming the
  control, and records the control. The host answers the move done, once,
  after a restart too. A move to the stream the place runs in is done
  and changes nothing.
- The move goes through the one function that takes a place's stream,
  the launch's check among it
  (`flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460`).
  A move to a stream that the host does not run, or that drains for the
  place's drive, records nothing. The host answers it not done, once,
  and names why.
- The running agent stays in the session and terminal it opened in, and
  counts against the new stream from the move. Each start records the
  stream its agent opened in. A stop-short names a role of that stream,
  and status gives the agent's stream.
- The place's later agents start in the new stream's session, terminal,
  pool and settings. A stage that waits for room waits in the new
  stream's queue, and its wait in the store goes on.
- flume's store gives a place's stream as the stream of its newest move
  that a host answered done, else its launch's. The fold and the
  LiveStore profile's tables give it the same way, and the launch keeps
  its own stream. No new event or schema version is needed: the control
  and its answer hold the move.
- Status gives a moved place's stream from `move`, with the control's
  id. Status and the store agree on it.
- No edit of the host's selectors moves a standing place. Only a move
  does.
- The site's agent-settings guide, configuration and command references
  and its state reference say the same.

Outside this change:

- The drive's page, which sends the move and shows it done only on
  flume's answer, and the cloud's own reading of a place's stream from
  flume's store
  (`the-drives-page-sends-a-live-control-of-a-places-stream-and-priority-and-moves-no-agent@10d0ff030860`,
  which binds boomdrive-cloud).
- A command of flume's that moves a place. A member's move comes only
  as a live control.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-controls`: a move gives a live place the stream asked, recorded
  in the place's document, and is answered done; a move to a stream the
  host does not run, or one that drains, is not done; the record decides
  a move's answer as it decides a reprioritise's.
- `streams`: a place's stream is taken at its launch, and only a live
  control's move changes it.
- `stage-runs`: a stop-short's role is a role of the stream its agent
  opened in.
- `drive-stores`: status and the store agree on a place's stream now.
- `seam-contracts`: the drive store gives a place the stream of its
  newest move answered done.
- `drive-store-profile`: the profile's tables give a place's stream now,
  which a move's done answer sets, beside its launch's.

## Impact

- `crates/flume-events/src/places.rs`: `PlaceFacts` gains `stream`, the
  place's stream now, and `Places` folds a move's ask and its first
  answer.
- `crates/flume/src/profiles/drive/livestore.rs`: the `places` table
  holds the launch's stream and the stream now, and the materializer of
  `LiveControlAnswered` sets the stream now.
- `crates/flume-seams/src/host.rs` and `held.rs`: `StreamFrom::Move`,
  `StreamHeld::control` and `StartHeld::stream`.
- `crates/flume-core/src/live_controls.rs`, `launch.rs`, `start.rs`,
  `agent_acts.rs`, `status.rs` and `answer.rs`: the move, the one check
  of a stream, the start's stream and the stop-short's role.
- `crates/flume/src/commands/print.rs`: the person's form of a moved
  place's stream and of an agent's stream.
- The conformance engine's live controls, streams, stage runs and drive
  store scenarios; the drive seam's scenario of a move;
  `crates/flume/tests/commands.rs` and
  `crates/flume/tests/profiles/drive_livestore.rs`.
- `site/`'s agent-settings guide and its configuration, commands and
  state references.
- A held document that holds a move reads in this version alone. An
  earlier release names it as a document it cannot read, and writes
  nothing over it.
