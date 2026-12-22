# Proposal

## Why

flume now hears each agent's exit and counts room by one observation (`one-observation-says-whether-a-starts-agent-lives`), but three parts of `a-start-holds-room-only-while-its-agent-lives` are not built. A start that said it started and then exits closes lost, not never begun. A start closed never begun whose agent still runs holds room with nothing to stop it and nothing said. Status gives each count of room as a bare number, so on 2026-12-19 a stream read 6 of 6 and nobody could see which starts made it. A restart of herdr leaves a copy of a place's agent in its pane that no count gives, and the place's next start opens beside it. Status also asks the terminal about what it made at each read. On 2026-12-20 deneb's flume host asked herdr about gone workspaces about twice a second, 18,838 times, because a gone workspace's record stays until its place is tidied (trackers/flume-fixes/rca-a-gone-workspaces-record-is-kept-until-its-place-is-tidied.md).

## What Changes

- **The close at the exit follows the start's state.** A start that had not begun closes never begun at its agent's exit, a started one among them. A begun one closes delivered or lost, and a kept-open one is let go. A carried start that said it started and exits is read as a carried start that did not receive its prompt.
- **flume host stops a never-begun start's agent once it is quiet.** A start closed never begun holds room and its account while its agent runs. Each settle of its place stops that agent once it reads it quiet, as a stop with no force stops it. An agent that is not quiet, or that flume cannot read, is never stopped. flume reports it once, naming the start and the room it holds: one record in the place's trace, a line in flume host's log, and status's `outlives_since`.
- **No start opens beside a copy the terminal brought back.** A restart of herdr ends a place's agent, and herdr's restore leaves a plain `claude --resume` in its pane, with no Flume plugin and no prompt: it holds an account's seat, sits idle, and flume counts nothing for it. Before a start opens, flume reads each earlier start of the place whose exit was heard, and ends an agent that its terminal reads standing under that start's identity once quiet, as a stop with no force. While one stands not quiet, or in a conversation's pane, the start waits for room, its wait naming it. A terminal that brings no agent back, as the printed command, holds no start. herdr and swancloud are unchanged.
- **A watch out of reach names the room it holds.** The one report of a start whose watch's sender is out of reach names its stream, label and account.
- **Status gives the starts behind each count of room.** The host, each stream, each label and each account give `holding`: each start that makes the count, with its place, stage, identity, its stage's state, its stream, label and account, and its observation. Each count is the number of its starts, read in one pass. The person's form lists each stream's starts under their label, a line for the starts with no label among them, and names each account's starts.
- **One status reads each start's observation once.** The host part's counts and each place's agent take the life of each start from that one reading, so they cannot disagree.
- **Status asks no terminal about what it made.** The terminal seam's `kept` answers from what the terminal's tidies recorded, asking its program nothing. herdr's and Rex's tidies record each tab, workspace, Rex session or window that they keep for what flume did not open, with what holds it. A show that the terminal answers is not found drops that record, so no later show, status or tidy asks about it.
- **The fake terminal logs each read of a watch**, so a test counts the reads of one status.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-observation`: the close at the exit by the start's state; a copy the terminal brought back is ended before the place's next start; flume host stops a never-begun start's agent once quiet and reports once one that is not quiet; the out-of-reach report names the room; one status reads each start's observation once.
- `host-queue`: status gives the starts behind each count of room.
- `seam-contracts`: the terminal seam's `kept` answers from what its tidies recorded.
- `terminal-profiles`: herdr's and Rex's tidies record what they keep, their `kept` reads the records, and a show that hears its workspace, Rex session or window not found drops its record.
- `seam-fakes`: the fake terminal logs each read of a watch.

## Impact

- `crates/flume-seams`: `held.rs` (`StartHeld::outlives_since` and `ended_quiet_at`), `terminal.rs` (`kept`'s contract), `telemetry.rs` (`LABEL`), `round_trip.rs`.
- `crates/flume-core`: `deliver.rs` (the started start's exit, `end_never_begun`), `end.rs` and `start.rs` (`end_copies` before a start), `settle.rs` and `chart.rs` (the never-begun step), `room.rs` (the queue's starts, `holding`), `status.rs`, `observe.rs` and `clues.rs` (one reading per status), `answer.rs` (`HoldingStart`, `holding`, `outlives_since`), `telemetry.rs` (`agent holds room`, the room on `agent unknown`).
- `crates/flume`: `commands/print.rs` (the person's form), `profiles/terminal/herdr/mod.rs` and `profiles/terminal/rex/mod.rs` (`kept`, tidy, show).
- `crates/flume-fakes`: `terminal.rs` (a log line for each read of a watch).
- `crates/flume-conformance`: `engine/observations.rs`, `engine/host_queue.rs`, `engine/answers.rs`, `seams/terminal.rs`.
- `site/`: `reference/state.md`, `reference/commands.md`, `reference/configuration.md` and `guides/places-and-herdr.mdx`.
- No change to herdr or swancloud. No new dependency. The socket's published schemas are unchanged: the capacity sent to the cloud keeps its counts alone.
