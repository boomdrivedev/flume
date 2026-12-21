# Design

## Context

See proposal.md for why. `flume-hears-each-agents-exit-from-its-own-machine` built one observation of a start's agent (`Engine::observe` in `crates/flume-core/src/observe.rs`), a watch for each start armed by its terminal profile, and a record that caches the last observation. It left out the order of flume host's start. This is how flume host starts now (`serves` and `run` in `crates/flume/src/resident.rs`):

1. It opens its stores and binds its socket.
2. It starts the status re-read of flume's state folder, the store's lead and the socket's server.
3. It starts `claim_at_start`, the socket to the cloud with its follows' keeper, and the main checkouts' keeper.
4. It starts `run`, which gives every watch its wake (`on_exit`) and arms every live start's watch (`Engine::arm_live`).
5. Only then does `run` start the merge queue's subscription and the first watch's settle.

A start whose agent exited while flume host was down closes in that first settle, through its place's own task, after step 3 has already started.

Four facts shape the approach:

- **The core never asks whether the host rebooted.** A start's liveness comes from its watch alone. The watch is right only where the profile kept the process before the reboot.
- **herdr's profile keeps a process lazily.** It keeps the agent's process id and start time only when a watch is first armed (`watch_of` in `crates/flume/src/profiles/terminal/herdr/mod.rs`). Its open already reads that process (`runs`/`runs_now` through `pane process-info`) to check the program, and drops what it read. Rex's servers are flume's own and do not outlive a reboot. A printed start's lease lapses.
- **`deliver` closes a starting start never begun at its agent's exit.** It does not look at what stands in the pane afterwards. A NeverBegun stage's only step is `begun_after`. `read_end` handles a bare agent only for a lost stage: it ends the agent once quiet, or leaves it in a conversation's pane with `left_in_pane`.
- **`pending` already reads a place pending while a start's record holds no exit** (`Pending::Runs`). The check comes before every reason that the place waits on.

The claims this design rests on:

- `every-step-of-a-start-reads-whether-its-agent-lives-first`: the order of the host's start and the observation before each step.
- `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`: no recorded process outlives a reboot, the close by state, and the bare agent ended once quiet or left for a person.
- `a-settle-reads-only-the-places-where-something-is-pending`: a start that holds room is pending.
- `never-begun`: the close of a start that had not begun.
- `one-observation-says-whether-a-starts-agent-lives`: "a reboot" is one of an exit's whys.
- `an-agent-lives-until-its-machine-sends-its-exit` and `flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now`: the watch and the record.
- `a-start-holds-room-only-while-its-agent-lives`: room follows the observation.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`: a bare agent is ended only once quiet.
- `flume-host-opens-its-store-before-it-binds-its-socket`: the stores open first, as they do now.
- `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`: the subscription starts after the host's start.
- `a-worktree-names-its-one-submitter`: the claims follow the socket's binding, still.
- `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`: herdr's open keeps its one extra read within its bound.
- `code-outside-a-profile-names-no-tool`: the core names no `sysctl`, `/proc` or herdr.
- `flumes-agent-lifecycle`: the narrative that includes them.

## Goals / Non-Goals

**Goals:**

- flume host's start closes every start whose agent did not survive, and starts what waits on the room this frees, before its subscription, its keepers, its claims and its settles.
- No start begun before the host's boot lives after it, whatever any terminal brings back.
- herdr's watch never takes a process that its open did not keep as the agent's.
- A bare agent in a never-begun start's pane is treated as one in a lost start's pane.

**Non-Goals:**

- The parts of `a-start-holds-room-only-while-its-agent-lives` that `a-start-holds-room-and-an-account-only-while-its-agent-runs` builds beside this change on the same bolt:
  - the close at the exit by the start's state, a started start's never begun among them;
  - the stop of a never-begun start's own agent once quiet, and the one report of one that is not;
  - the room named in the out-of-reach report;
  - status's starts behind each count;
  - the terminal's `kept`.

  This change touches none of them. Where both changes touch the never-begun step, each adds its own call there.
- A place's stream, which rca-a-streams-room-holds-ended-agents.md found came from its intent's affinity. That is the fix `brief-only-the-host-decides-a-places-stream.md`, and nothing of it is built here.
- Any change to Rex's or the printed command's watch. The reboot in the observation covers both.

## Decisions

### 1. The host's start is one pass of the core, `Engine::on_host_start`

`Engine::on_host_start(&self) -> HostStarted` takes the place of `arm_live`. It does four things in order:

1. It reads every document once and leaves tidied places out, since a tidy ended their agents. For each start whose record holds no exit, it reads `observe(id, start, Look::Life)`. That read arms the watch of each start that is named and still living, as `arm_live` did.
2. It settles each place where a start was observed exited, through `settle_place`. That settle takes the close its state names (`deliver`'s never begun, `read_end`'s delivered or lost, `close_session`'s let go, or a chart session's), writes the exit and frees the room. A settle is how the claims say the close is taken ("the next settle writes the close"), so no second path to the close is built.
3. It writes the observation of each place where a start was observed unknown, through `record`. That write logs the watch out of reach and sends the place's trace its one `agent unknown` record, as a settle's first write of an unknown does. A later settle writes none again.
4. It runs `start_waiting()` once, so the room the closes freed is used.

`HostStarted` gives the counts observed, closed and unknown. flume host says them in one line.

- Not taken: closing the exited starts by a pass of their own, outside a settle. It would need a copy of each step's dispatch by state, `deliver`, `read_end`, `close_session` and the chart's, which could drift from the settle's.
- Not taken: settling every place at the host's start. The pass reads every live start, as the claim says, and settles only the places whose start it found exited. A place with nothing pending stays unread (`a-settle-reads-only-the-places-where-something-is-pending`).

### 2. flume host runs `on_host_start` before it watches for anything else

`resident.rs` gains `begin(settles, say) -> Arc<Notify>`, run before `run`:

- It makes the `exits` `Notify`.
- It gives every watch its wake (`Settles::on_exit`), so an exit heard during the pass is not lost.
- It awaits `Settles::on_host_start`, which takes the place of `Settles::arm_live`.
- It says the counts, and answers `exits`.

`run` takes `exits` as an argument, and no longer arms. In `serves`, the order is:

1. The stores open and the socket is bound, as now.
2. The status re-read, the store's lead and the socket's server start, as now. They read flume's state and serve asks, and they move no place.
3. `begin` runs.
4. Then, and only then, `claim_at_start`, the socket to the cloud with its follows' keeper, the checkouts' keeper and `run`, whose subscription and settles follow.

`Driven` and `Counted`, the resident's fakes, log `on_host_start` beside each hold and each settle. That log lets the unit test read the order.

- Not taken: arming at the head of `run`, as now, and making the other tasks wait on a signal from it. That spreads one order over several tasks. `begin` states it in one place in `serves`.

### 3. A reboot is an exit the core observes

**The seam.** `Host::booted_at(&self) -> Option<Seconds>` gives the host's last boot by its clock, `None` by default. `RealHost` reads it once and keeps it:

- On macOS, `sysctl` `kern.boottime`, a `timeval`, through `libc`.
- On Linux, `btime` of `/proc/stat`, as `host::process` reads it already.
- Where neither reads, it gives `None`.

**The exit.** `Exit` gains `Rebooted`, serialized `rebooted` and worded "exited, the host rebooted".

**The observation.** In `Engine::life`, after the opening, after `named` and after a recorded exit, and before the watch, a start whose `started_at` is before `booted_at` is `Exited { Rebooted }`. No watch is armed for it, and its terminal is asked nothing.

A start opened by a command that the reboot also ended still reads exited, never opened, by the checks before this one. So every process flume recorded before the reboot is exited after it, whatever the terminal brings back, and whatever any profile's record holds. That covers herdr records written with no process, Rex and the printed command alike.

**The fake.** `FakeHost::reboot()` moves the clock on a second and gives that time as the boot. The fake terminal's agents stay as the test leaves them.

- Not taken: leaving the reboot to each profile's watch. Each profile would then have to keep its process before any reboot can come, and none can for a start opened in the moments before one.
- Not taken: comparing a start with flume host's own start time. A restart of flume host alone ends no agent.

### 4. herdr's open keeps the process it checked

`runs_now` answers the id of the process it read running the program. `runs` passes it back, and `open` keeps `pid`, and `started` from `host::process::started`, in `Kept` before it answers `Opened`. Where the start time does not read, the open keeps neither, and the watch reads the process once as it does now.

`watch_of` is unchanged where `Kept` holds both. So a program that ended in the pane, and was run again by herdr or by anyone, is heard gone at once: its id or its start time differs from what the open kept. The module's doc comment says the open keeps the process.

- Not taken: reading the process at the watch's arm alone. That is the 2026-12-19 gap: a watch armed after a herdr server's restart, or after a reboot, reads whatever runs the program in the pane then.

### 5. A bare agent in a never-begun start's pane

**The step.** The NeverBegun step, in `settle.rs` and in `chart.rs`'s session step, runs `begun_after` first and then a new `brought_back(id, at)`. `brought_back` reads the stage's start and acts only where both of these hold:

- the start's observation is exited, by its record or its watch;
- the terminal reads something other than stopped under the start's identity (`agent_on(start).state()`), which is never the start's agent.

Then it acts on what stands there:

- For a stage that is not a conversation, it ends that agent once quiet, through `end_foreign`, as a lost stage's step does.
- For a conversation's stage, it writes `left_in_pane` on the stage's end once, sends it nothing, and never ends it.

`deliver`'s close never begun is unchanged. The step after it, in the same settle's loop, does the rest.

**Status and the caller's acts.** `left_agent` takes a NeverBegun stage whose end says `left_in_pane` as it takes a lost one. So status gives that agent, and a stop ends it. A drop or a done ends it through the tidy, as for a lost stage.

**A retry.** A retry of such a conversation is taken, carries no conversation, and answers that the stage waits for the agent left in its pane. The new start's room wait names the never-begun start whose pane holds that agent, in a new `RoomWait.left: Option<Identity>`. `session_again` reads it as `session_holds` reads a lost start's: `LEFT_STANDS` while the terminal reads that agent standing, and nothing once it exits.

- Not taken: ending the bare agent at the close inside `deliver`. A close is one write, and the end of an agent once quiet is a step's, read again at each settle.
- Not taken: carrying the never-begun start's conversation into the retry. The stage never began, so there is no conversation of flume's to carry.

### 6. Every step observes first, and what is pending

`settle_place` writes each live start's observation (`record`) before its first step and after each step. Every step of the settle reads the record that observation wrote, and the acts read the observation, as `flume-hears-each-agents-exit-from-its-own-machine` built.

This change adds tests for the states the claim names, never begun and lost, and changes no reader:

- `observations.rs` gains a never-begun start that speaks after its exit is heard, and a lost stage whose pane holds a bare agent.
- `pending` needs no new reason. `Pending::Runs` already reads a start whose record holds no exit before any reason the place waits on, and a tidied place's tidy ended its agents. The variant's doc comment cites `a-settle-reads-only-the-places-where-something-is-pending`, and the unit test `a_start_that_holds_room_is_pending_whatever_its_place_waits_on` holds the spec's scenario.

### 7. The suites

The engine scenarios of the held-state and agent-observation deltas go into `crates/flume-conformance/src/engine/restart.rs` and `observations.rs`, by the names the deltas give, each citing the clauses it holds. A rebuilt core in a scenario runs `on_host_start` alone, with no settle, as flume host does at its start. The resident's unit test takes the place of `flume_host_arms_each_live_start_before_its_first_settle`. The herdr tools tests run against the pinned herdr in the tools layer.

## Risks / Trade-offs

- **A slow tool in a closed place's settle holds the host's start.** The pass settles those places one after another, and each settle's tool calls are bounded. Its places are those with a start whose agent exited, which are seldom waiting on a submission. → The counts line says when the pass ended, and the subscription and settles follow it at once.
- **A clock set back across a boot could read a start begun after the boot as begun before it.** `kern.boottime` and `btime` are wall clock, like `started_at`. → The comparison is strict, and a start's clock and the boot's come from one host. A host whose boot time does not read keeps the watch's answer.
- **A start opened in the second before a reboot, whose `started_at` equals the boot time by rounding, is left to its watch.** → Its watch hears the profile's process gone, kept at open by herdr.
- **The fake terminal hears a bare agent's run as another run.** It cannot show herdr's lazy read. → The tools tests show herdr's keep at open against the pinned herdr.
- **Both this change and `a-start-holds-room-and-an-account-only-while-its-agent-runs` edit the never-begun step.** → Each adds its own call after `begun_after`: this one for what stands in the pane of an exited start, that one for the start's own living agent. The two never act on one start in one state.

## Migration Plan

- A herdr record written before this change holds no process until its first watch, which keeps it as now. A reboot before then is caught by decision 3.
- The first flume host of this release observes every live start at its start. A host whose agents all survived a restart of flume host alone closes nothing.
- An earlier release reads `rebooted` as an exit it does not know. The way back is a fix forward, as for the previous change's exits.
