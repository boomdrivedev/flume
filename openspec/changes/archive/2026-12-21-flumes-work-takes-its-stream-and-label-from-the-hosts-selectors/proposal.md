# Proposal

## Why

A base place's fix and a place launched again for the person's notes
still copy their origin's stream, where Boom rules that each takes its
stream by the host's order from its own repository and kind
(`each-place-runs-in-one-stream-that-the-host-declares@638e4fd3bc14`,
`a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5`,
`flume-keeps-each-origin-on-its-host-and-reads-the-sends-at-each-watch@86b79196c5d7`).
The fix `only-the-host-decides-a-places-stream`, cut from main, also
made each stream's count in status name the starts it counts, which
this bolt does not yet hold.

## What Changes

- A base place's fix names no stream at its launch. It takes its stream
  as any launch does: the host's selectors for its own repository and
  kind in their one order, else its drive's own stream, else `default`.
  Its launch names its base place's drive, so the drive's step reaches
  it. Its label comes from the selectors for its own kind, as before.
- A drive's notes keep no stream for an origin. A place launched again
  for notes names no stream, and takes its stream by the same order.
  An origin that an earlier release kept with a stream reads, and the
  stream is dropped when the notes are written again.
- No record of another place decides a stream: an earlier place's
  launch stream reaches no later place of its intent, whatever kind it
  runs. The stream's requirement says that each place flume launches for
  another place goes through the same order, and that an edit of the
  selectors moves no standing place.
- Status gives each stream's live starts, each with its place, stage,
  number and label, from the same read as its agents running, which is
  their number. The person's form names each start under its label, a
  label the stream gives no share on a line of its own, and the rest
  under `no label`. An agent that ended holds no start in any list.
- The site's merge-queue and kinds guides, its agent-settings guide and
  its state reference say the same.

Outside this change:

- A live control's move of a place's stream
  (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents@bab1931c718f`).
  The host still answers a move not done, and nothing moves a standing
  place. The change that builds the move amends `live-controls`.
- The intent's affinity and its accounts, which the bolt's
  `flume-takes-each-agents-account-from-the-pools-strategy` removed. The
  fix's tests of the affinity's pool have nothing left to test.
- swancloud's selectors, which afterthought writes for each host.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `base-places`: a fix takes its stream from the host's selectors for
  its own repository and kind, else its drive's own, else `default`, and
  runs in its base place's drive.
- `sent-notes`: the origin kept holds no stream, and the place launched
  for notes takes its stream by the host's order.
- `streams`: each place flume launches for another place takes its
  stream by the same order, and copies none; and status names each
  start that a stream's count holds.

## Impact

- `crates/flume-core/src/fixes.rs`: the fix's launch names no stream
  and names its base place's drive.
- `crates/flume-core/src/notes.rs` and `crates/flume-seams/src/store.rs`:
  `OriginKept` loses `stream`; the notes place's launch names no stream.
- `crates/flume-core/src/room.rs` and `answer.rs`: `StreamStatus` gains
  `starts`, and the stream's number is their count.
- `crates/flume/src/commands/print.rs`: a stream's starts under its
  labels.
- The conformance engine's base places, sent notes and streams
  scenarios; the seams' round trip of a drive's notes;
  `crates/flume/tests/profiles/store_state_dir.rs`.
- `site/`'s merge-queue, kinds and agent-settings guides and its state
  reference.
- A fix or a notes place launched after this version can run in another
  stream than its origin's, where the host's selectors send its kind
  there.
