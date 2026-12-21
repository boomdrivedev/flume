# Proposal

## Why

On 2026-12-19 deneb rebooted while weir's fix--main--mains-gate-trusts-the-github-pool was starting its code step's run 2. Its pane came back as a fresh Claude Code that never got flume's prompt. Status showed its agent stopped while the stream counted 6 of 6, and the start held that room for 49 minutes until ops stopped it by hand (trackers/flume-fixes/brief-a-start-whose-agent-is-gone-holds-no-room.md, rca-a-streams-room-holds-ended-agents.md).

flume now counts room by one observation of each start's agent (`one-observation-says-whether-a-starts-agent-lives`), and four ways back to that fault are still open:

- flume host arms the live starts' watches at its start, but it closes them only in a settle that runs after its merge queue's subscription and its other keepers have started (`every-step-of-a-start-reads-whether-its-agent-lives-first`).
- herdr's profile keeps an agent's process only when a watch is first armed. A start opened just before a reboot has no process kept, so after the reboot its watch reads the fresh agent that herdr brought back as the start's own.
- No rule says that a reboot ends every start begun before it (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).
- A start closed never begun leaves the bare agent in its pane running, with no step that ends it or leaves it for a person.

## What Changes

- **flume host observes every live start before it watches for anything else.** When flume host starts, after a reboot too, it opens its stores and binds its socket as it does now. Then it observes every live start of every place, not only the pending ones:
  - a start whose agent exited closes as it stood, through its place's settle, and frees its room;
  - a start observed unknown holds its room, and flume says once what it cannot observe;
  - a living start has its watch armed.

  The stages waiting for room start next. Only then does flume host claim its places' worktrees and start its merge queue's subscription, its keepers, its socket to the cloud and its settles.
- **A reboot ends every start begun before it.** The host seam gives when the host booted. A start begun before the host's boot is observed exited, `rebooted`, whatever its terminal brings back, and no watch is armed for it.
- **herdr's open keeps the agent's process.** The herdr profile keeps the process its open checked running the agent's program, by its id and the time it started, before it answers that the agent opened. Its watch never takes a process that its open did not keep.
- **A bare agent in a never-begun start's pane is never the stage's.** The pane of a start closed never begun may hold an agent that the terminal brought back. Each step of that stage observes the stage's own agent first. For a stage that is not a conversation, the step ends the bare agent once it is quiet. For a conversation's stage, the step leaves it in its pane and sends it nothing. A caller's stop, drop or done ends it, and a caller's retry waits while it stands, as it does for a lost start's.
- **Every step observes first, and a start that holds room is pending.** The specs say that every step of a start observes its agent before it acts, in every state, never begun and lost among them. They also say that a start that holds room makes its place pending, whatever the place waits on. Tests show both.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-observation`: a start begun before the host's boot is exited by the reboot; every step of a start observes its agent first, a never-begun start's among them, and a bare agent in its pane is never the stage's.
- `settling`: flume host observes every live start before it watches for anything else; a start that holds room makes its place pending whatever it waits on.
- `held-state`: a restart closes each start whose agent did not survive with the close its state names, a start that was starting among them, at the host's start; a bare agent in a never-begun start's pane is ended once quiet, or left for a person in a conversation's.
- `terminal-profiles`: herdr's open keeps the agent's process, and its watch takes no process that its open did not keep.
- `seam-contracts`: the host gives when it booted, and an exit's why may be a reboot.
- `seam-fakes`: the fake host reboots.

## Impact

- `crates/flume-seams`: `host.rs` (`Host::booted_at`), `held.rs` (`Exit::Rebooted`, its words), `round_trip.rs`.
- `crates/flume-core`: `observe.rs` (the reboot in the observation, `on_host_start` in place of `arm_live`, `left_agent` of a never-begun stage), `settle.rs` and `chart.rs` (the never-begun step's bare agent), `deliver.rs` (the never-begun close's pane), `live.rs` and `acts.rs` (a retry that waits while a never-begun start's left agent stands), `pending.rs` (its reason's words and a test).
- `crates/flume`: `host/mod.rs` (`RealHost::booted_at`, by `sysctl` on macOS and `/proc/stat` on Linux, through `libc`), `resident.rs` (the order of flume host's start), `profiles/terminal/herdr/mod.rs` (the open keeps the process).
- `crates/flume-fakes`: `host.rs` (`reboot`).
- `crates/flume-conformance`: `engine/restart.rs` and `engine/observations.rs`.
- `site/`: `reference/state.md` and `guides/places-and-herdr.mdx`.
- No new dependency. `libc` is already the workspace's.
- `a-start-holds-room-and-an-account-only-while-its-agent-runs`, built beside this change on the same bolt, builds the rest of `a-start-holds-room-only-while-its-agent-lives`: the close at the exit by the start's state, a started start's among them; the stop of a never-begun start's own agent once quiet, and the one report of an agent that is not; and status's starts behind each count. This change builds none of those.
