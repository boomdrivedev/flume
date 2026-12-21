# Proposal

## Why

flume decides whether a start's agent lives from a flag it wrote, `live` on the start's record, and clears it only when a settle happens to read the agent stopped: herdr's profile reads the pane's foreground program, Rex's reads the block, and a printed start reads the agent's own record. On 2026-12-19, after deneb rebooted, a start with no agent held a stream's room for 49 minutes because no reading cleared the flag. Boom now rules that one observation says whether a start's agent lives, whether its machine has sent the agent's exit (`one-observation-says-whether-a-starts-agent-lives`), that each terminal profile arms one watch that sends the exit when it happens (`an-agent-lives-until-its-machine-sends-its-exit`), and that flume's record of an agent is a cache of what it observes (`flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now`).

## What Changes

- **One observation of a start's agent.** The core gains one function that observes a start's agent: coming up while flume's opening command runs and before the terminal names the agent; living until its watch hears its exit, with whether it works or waits from its terminal and what it said from its own record; unknown while its watch's sender is out of reach; or exited, with why. Status, the room count, stop, message and every step of a settle call it.
- **BREAKING (held state): no live flag.** A start's record keeps no `live` flag. It keeps whether the terminal's open named the agent and its last observation with its time, a cache that the observation overrides: status shows the observation at once, and the next settle writes the close it implies. A start written before reads its flag once into the new record.
- **The terminal seam arms one watch for a start.** Arming is one read: a process, block or lease already gone is heard as its exit at once. The watch wakes flume host when it hears the exit or loses its sender. A start whose watch's sender is out of reach reads unknown, holds room, and is said once.
- **herdr's watch** is the operating system's exit notice on the agent's process, kqueue on macOS and a pidfd on Linux, watched by its id and the time it started, kept in the profile's record so that a reused id is never watched; where the profile reads no process for the agent, it is herdr 0.9.5's `pane.exited` for the agent's pane.
- **Rex's watch** is the exit that the Rex server of flume's own on this machine sends: `rex wait` on the agent's block, which returns the child's exit code as rex 1.0.1 gives it, bounded, naming its server, the caller's `REX_*` stripped.
- **The printed command's watch** is a lease: the printed line runs the agent under `flume ack leased`, which renews the start's lease in the place's own folder while its command runs, ends it with the command's exit code, and lets it lapse on its own if it is killed. A printed start comes up until its first renewal, and until its stage's limit at most.
- **flume host hears each exit.** When it starts it arms the watch of every live start before its first settle, so each exit it missed, a reboot's among them, is heard at once. An exit heard wakes a settle within a second. The minute settle reads what each watch heard and asks no process and no agent whether it lives.
- **BREAKING (agent seam): no `ended` part.** The agent's own record no longer says whether it ended: every agent's exit is its terminal's watch's. The agent seam's parts are fifteen, and status names no `ended` part degraded.
- **The secret stays the mark of what to end.** A process that carries the start's secret keeps no start live; the secret still finds every process to end, by a cgroup where the host has one and by a token in the agent's environment where it has none.

## Capabilities

### New Capabilities

- `agent-observation`: the one observation of a start's agent, its four answers, what reads it, and flume's record of it as a cache.

### Modified Capabilities

- `seam-contracts`: the terminal seam arms a watch on an agent's exit and its types; the agent seam's parts lose `ended`.
- `terminal-profiles`: herdr's, Rex's and the printed command's watches; what herdr and Rex read of a living agent; the printed command's lease.
- `terminal-readings`: an agent's end is its terminal's watch's for every profile.
- `settling`: flume host arms every live start's watch when it starts and settles at each exit heard.
- `held-state`: a restart hears each exit it missed, and a bare agent brought back holds its start not live.
- `command-line`: `flume ack leased` holds a printed start's lease.
- `seam-fakes`: the fake terminal sends each watched agent's exit and scripts a sender out of reach; the fake agent builds no `ended`.
- `place-status`: status gives each agent's observation, and the record where it differs; no `ended` part.
- `agent-profile`: Claude Code's profile reads no `ended`.
- `agent-programs`: the common profile degrades fifteen parts.

## Impact

- `crates/flume-seams`: `terminal.rs` (the watch, its types), `held.rs` (`StartHeld` without `live`, with `named` and `observed`; the observation's types), `agent.rs` (no `ended` part), `round_trip.rs`.
- `crates/flume-core`: a new `observe.rs`; every reader and writer of `start.live` (`room.rs`, `status.rs`, `settle.rs`, `pending.rs`, `start.rs`, `end.rs`, `deliver.rs`, `unsettled.rs`, `acts.rs`, `message.rs`, `live.rs`, `chart.rs`, `uncarried.rs`, `spent.rs`, `hibernate.rs`, `open_sessions.rs`, `tidy.rs`, `submit.rs`, `command.rs`, `ends.rs`, `telemetry.rs`, `holds.rs`, `terminals.rs`, `standing.rs`, `relay.rs`, `clues.rs`, `batch.rs`, `answer_takes.rs`); `reading.rs` reads no `ended`; `answer.rs` gives the observation.
- `crates/flume`: `host/exit.rs` (the exit notice, through `libc`), the herdr, Rex and printed profiles, `resident.rs` (arming at start, the exit's wake), `commands` (`ack leased`), Claude Code's and the common agent profile.
- `crates/flume-fakes`: the fake terminal's watch; the fake agent without `ended`.
- `crates/flume-conformance`: the terminal seam's watch scenarios and the engine's observation scenarios.
- `site/`: the pages that say how flume knows an agent ended.
- No new dependency: `libc` is already the workspace's. Rex 1.0.1 and herdr 0.9.5 stay pinned.
