# Proposal

## Why

A live control is the cloud's on each host: a member who holds `boomdrive.hosts.manage` pauses, resumes or drains a stream, reprioritises a place, or moves a place's agent to another stream, by one `LiveControlAsked` in flume's store (`a-live-control-is-the-clouds-on-every-host`, `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold`). Version 1 of the schema holds `LiveControlAsked` and `LiveControlAnswered`, and the profile's `controls` table takes both, but flume host acts on no control and answers none. A member's control waits in the store forever, and no stream of flume can be paused or drained at all. The cloud's change `a-member-asks-a-live-control-from-the-page` asks controls on the page, and needs flume host to do each one and answer it.

## What Changes

- flume host reads each `LiveControlAsked` of each store it serves in the store's settled order, through a wait that a control the store's sync brings wakes, as it reads a member's moves. It does each control once and answers it once with `LiveControlAnswered`: done, with what it did, or not done, with why.
- A control of a stream holds for the places of its own drive in that stream on each host that serves the drive, and each such host answers it once, under the host's own id for the drive. A control of a place is done and answered by the host that holds the place.
- `pause` holds each agent's start of the drive's places in the stream: the stage waits as for room, naming the pause. Running agents run on. `drain` refuses each launch of a place of the drive into the stream, naming the drain, and lets the places in it run to their end. `resume` ends the stream's pause and its drain. Pause and drain are each a fact of their own, and each again changes nothing.
- `reprioritise` sets the place's priority through the act that `flume priority` runs, which commits `PlacePriorityChanged` where the store speaks version 3.
- `move` gives a live place a new stream, one the host runs that does not drain for the place's drive. The running agent stays in its terminal and session and counts against the new stream's bound, and the place's later agents start in the new stream. The store holds the move as the control and its done answer, and gives the place's stream now from them. This departs from `a-launch-fixes-what-its-place-runs`, which this change proposes again with a live control's move beside a change of priority.
- The act records the control in the write that changes what the control asks: the stream's state in a host document of the drive's controls, or the place's priority or stream in its document. The record decides the answer after a restart or a refused answer, and goes once the store holds the host's answer.
- The store takes a stream control's answer once for each host and a place control's answer once, and refuses an answer of a control it does not hold. Its tables hold each control and each host's answer, and a place's stream now.
- Status gives each stream's pause and drain, by drive, with its control and since when. A read of flume's store gives each store's controls with their answers, and never acts.

## Capabilities

### New Capabilities

- `live-controls`: flume host doing each live control of its stores once, in the store's settled order, and answering it once: what each of the five acts does, which host does it, and the record that decides its answer.

### Modified Capabilities

- `streams`: a place's stream is chosen at its launch and changed only by a live control's move; status gives each stream's pause and drain.
- `host-queue`: a stage of a place whose stream is paused for its drive waits, naming the pause.
- `drive-store-profile`: the tables hold each live control and each host's answer, and a place's stream now; the profile gives the controls in the store's settled order, and a wait on them.
- `drive-stores`: the store holds a control's answer once for each host or once for its place, and status and the store agree on a moved place's stream.
- `seam-contracts`: the drive store gives its live controls with their answers.
- `command-line`: a read of flume's stores gives each store's live controls.

## Impact

- `crates/flume-events/`: `places.rs` folds a done move's stream into the place's stream now; a fold of the controls with each host's answers, and its guard; the crate's tests.
- `crates/flume-seams/`: `drive.rs` (the controls of a store), `store.rs` (a host document of a drive's controls), `held.rs` (a place's done controls, and a stream moved by a control).
- `crates/flume-fakes/src/drive.rs`, and `crates/flume-conformance/` (the drive store's seam scenarios, the agreement of status and the store, and the engine scenarios of the live controls).
- `crates/flume-core/`: a new module for the live controls, `room.rs` (a paused stream's waits, status's pauses and drains, the act of a priority with its record), `launch.rs` (a draining stream's refusal), `tidy.rs` (a document that records a control is kept), `answer.rs` (the pause as a want of room, a stream's controls).
- `crates/flume/`: `profiles/drive/livestore.rs` (the tables, the log read in settled order, the wait on the controls), `resident.rs` (the lead does the controls at each acting run, and the read's document gives them), and the tests.
- The site's `reference/state.md` and `reference/commands.md`.
- Boom: a decision of how flume host does and answers each live control, binding flume and boomdrive-cloud, and a new version of `a-launch-fixes-what-its-place-runs`, each proposed.
