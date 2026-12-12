# Proposal

## Why

boomdrive-planner found, reading batch 208, that the change `flume-host-does-each-live-control-the-cloud-asks` built a live control's `move`: `Engine::move_stream` gives a live place the stream asked, the `places` table holds `stream_now`, and `PlaceFacts::stream` gives the stream of the place's newest move answered done. The unit's intent, as boomdrive-design's ruling amended it, says that flume host refuses each move of a place's agent to another stream and says why, since a launch fixes a place's stream (`a-launch-fixes-what-its-place-runs@85e2be778812`). The page offers pause, resume, drain and priority, and no move (`the-drives-page-sends-a-live-control-of-a-places-stream-and-priority-and-moves-no-agent`, proposed).

The claims hold the ruling already. `flume-host-does-each-live-control-and-each-host-answers-it@ad9842561c3d` and `flume-host-does-each-live-control-once-and-its-record-decides-the-answer@2ae61f8460a3`, each proposed, say that the host that holds a place answers a move not done, once, naming that the launch fixes a place's stream, and changes nothing. The new version of `a-launch-fixes-what-its-place-runs` and `a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents` are withdrawn.

## What Changes

- **A move is answered not done.** The host that holds the place answers a `move` not done, its words naming that the launch fixes the place's stream, and naming the stream the place runs in. It writes nothing and records nothing. Any host answers not done a move of a place whose work is over, and a host that holds no document of a live place leaves its move, as each control of a place.
- **No place's stream changes after its launch.** `Engine::move_stream` and `StreamFrom::Control` go. The account's affinity keeps its stream from each place again, and status names no stream from a live control.
- **The store holds no stream now.** The `Places` fold keeps no move and changes no place at a live control. `PlaceFacts::stream` goes, and the `places` table's `stream_now` goes with its materializer. The store's controls and their answers stay as they are.
- **The other four acts stay as built.** `pause`, `drain`, `resume` and `reprioritise`, the records, the answers and the waits do not change.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-controls`: a move is answered not done, naming that the launch fixes a place's stream; a place's control records only a priority.
- `streams`: a place's stream is fixed at its launch, and a live control's move changes it not.
- `drive-store-profile`: the tables hold each live control and its answers, and a move changes no place's row.
- `drive-stores`: status and the store agree on a place's stream as its launch fixed it.
- `seam-contracts`: the drive store gives its live controls, and its places hold no stream now.

## Impact

- `crates/flume-events/src/places.rs`: the fold of the places, and `PlaceFacts`; `crates/flume-events/tests/places.rs`.
- `crates/flume-seams/src/host.rs` (`StreamFrom`) and `round_trip.rs`.
- `crates/flume-core/src/live_controls.rs`, `accounts.rs`, `launch.rs` and `drive.rs`.
- `crates/flume/src/profiles/drive/livestore.rs`, `crates/flume/src/commands/print.rs`, and `crates/flume/tests/profiles/drive_livestore.rs`.
- `crates/flume-conformance/src/engine/live_controls.rs`, `engine/drive_store.rs` and `seams/drive.rs`.
- The site's `reference/state.md` and `reference/commands.md`.
- No event, no schema version and no seam's call changes. LiveStore builds the `places` table again from its log where its columns differ.
