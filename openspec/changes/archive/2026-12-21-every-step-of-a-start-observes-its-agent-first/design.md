# Design

## Context

See proposal.md for why. `flume-hears-each-agents-exit-from-its-own-machine` built one observation of a start's agent (`Engine::observe` in `crates/flume-core/src/observe.rs`), a watch for each start armed by its terminal profile, and a record that caches the last observation. It left out the order of flume host's start. This is how flume host starts now (`serves` and `run` in `crates/flume/src/resident.rs`):

1. It opens its stores and binds its socket.
2. It starts the status re-read of flume's state folder, the store's lead and the socket's server.
3. It starts `claim_at_start`, the socket to the cloud with its follows' keeper, and the main checkouts' keeper.
4. It starts `run`, which gives every watch its wake (`on_exit`) and arms every live start's watch (`Engine::arm_live`).
5. Only then does `run` start the merge queue's subscription and the first watch's settle.

A start whose agent exited while flume host was down closes in that first settle, through its place's own task, after step 3 has already started.

These facts shape the approach:

- **The core never asks whether the host rebooted.** A start's liveness comes from its watch alone. The watch is right only where the profile kept the process before the reboot.
- **herdr's profile keeps a process lazily.** It keeps the agent's process id and start time only when a watch is first armed (`watch_of` in `crates/flume/src/profiles/terminal/herdr/mod.rs`). Its open already reads that process (`runs`/`runs_now` through `pane process-info`) to check the program, and drops what it read. Rex's servers are flume's own and do not outlive a reboot. A printed start's lease lapses.
- **`deliver` closes a starting start never begun at its agent's exit.** It does not look at what stands in the pane afterwards. A NeverBegun stage's only step is `begun_after`. `read_end` handles a bare agent only for a lost stage: it ends the agent once quiet, or leaves it in a conversation's pane with `left_in_pane`.
- **A retry ends only the live agents of its place first** (`end_each_agent`). A start closed lost or never begun is not live, so what stands in its pane stays beside the stage's next start unless a settle ended it once quiet. A restart of herdr leaves just that: herdr's restore runs a plain `claude --resume` in the place's pane, with no Flume plugin and no prompt, which holds an account's seat, sits idle, and is counted by nothing. herdr has no setting that skips a workspace's restore, and herdr is not flume's.
- **A settle reads the merge queue.** `settle_place` collects the submission's outcomes, and reads a base place's take, the entries its conflict named and its forecast; a tidy closes the branch through it. With sluice host silent, each of those reads waits on it. On 2026-12-21 a silent sluice host held every path of a flume host for an hour (trackers/flume-fixes/rca-a-silent-sluice-host-holds-every-path-of-flume-host.md). The steps that close a start read its agent and, for a begun stage, its deliverable in the place, and never the merge queue.
- **`pending` already reads a place pending while a start's record holds no exit** (`Pending::Runs`). The check comes before every reason that the place waits on.

The claims this design rests on:

- `every-step-of-a-start-reads-whether-its-agent-lives-first`: the order of the host's start and the observation before each step.
- `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`: no recorded process outlives a reboot, the close by state, and the bare agent ended once quiet or left for a person.
- `a-settle-reads-only-the-places-where-something-is-pending`: a start that holds room is pending.
- `places-are-independent`: no wait on the merge queue for one place holds the host's start, and so every other place.
- `never-begun`: the close of a start that had not begun.
- `one-observation-says-whether-a-starts-agent-lives`: "a reboot" is one of an exit's whys.
- `an-agent-lives-until-its-machine-sends-its-exit` and `flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now`: the watch and the record.
- `a-start-holds-room-only-while-its-agent-lives`: room follows the observation.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`: a bare agent is ended only once quiet, unless a caller forces it.
- `a-retry-runs-the-stage-it-names-afresh-with-its-words`: a retry ends what runs in the place first, as a stop does.
- `flume-host-opens-its-store-before-it-binds-its-socket`: the stores open first, as they do now.
- `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`: the subscription starts after the host's start.
- `a-worktree-names-its-one-submitter`: the claims follow the socket's binding, still.
- `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`: herdr's open keeps its one extra read within its bound.
- `code-outside-a-profile-names-no-tool`: the core names no `sysctl`, `/proc` or herdr.
- `flumes-agent-lifecycle`: the narrative that includes them.

## Goals / Non-Goals

**Goals:**

- flume host's start closes every start whose agent did not survive, and starts what waits on the room this frees, before its subscription, its keepers, its claims and its settles.
- flume host's start reads each start's agent from its terminal and the host's own records alone, and never waits on the merge queue.
- No start begun before the host's boot lives after it, whatever any terminal brings back.
- herdr's watch never takes a process that its open did not keep as the agent's.
- A process in a place's pane that flume did not start, herdr's restore after its restart among them, is never the place's agent, and nothing of it stands beside the stage's next start.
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
- Any change to herdr or swancloud, a setting that skips herdr's restore among them. herdr has none, and herdr is not flume's.

## Decisions

### 1. The host's start is one pass of the core, `Engine::on_host_start`

`Engine::on_host_start(&self) -> HostStarted` takes the place of `arm_live`. It reads each start's agent from its terminal and the host's own records alone, and never waits on the merge queue. It does four things in order:

1. It reads every document once and leaves tidied places out, since a tidy ended their agents. For each start whose record holds no exit, it reads `observe(id, start, Look::Life)`. That read arms the watch of each start that is named and still living, as `arm_live` did.
2. It closes each start observed exited, through `close_exited(id)` for its place:
   - it holds the place's settle lock, as a settle does;
   - it writes the place's observations (`record`);
   - it takes each such start's close by its stage's state, through `close_step(id, index)`, until the close changes nothing;
   - it writes the observations again and ends the hold of each start whose exit is written (`end_live_holds`), as a settle does after each step.

   `close_step` is the step that the settle takes by a stage's state: `deliver` for a starting or started stage, which closes it never begun or lost; `read_end` for a begun, stuck or lost one, which closes it delivered or lost, or ends what stands in a lost stage's pane once quiet; `begun_after` and then `brought_back` (decision 5) for a never-begun one; and `close_session` for one ended short, which lets its agent go. `step` in `settle.rs` and `step_session` in `chart.rs` call `close_step` for those states too, so the dispatch by state is one function. `found_work` stays before `close_session` in both.

   `close_exited` takes none of the place's other steps: no submission's outcomes, no take, no read of the entries a conflict named, no forecast, no tidy, no stall, no clue and no start of a stage. Those are the merge queue's part of the place and the place's own moves, and they wait for the place's own settle once the watch runs. That settle reads the place pending where the close left an end owed or a step to take, as any settle does.
3. It writes the observation of each place where a start was observed unknown, through `record`. That write logs the watch out of reach and sends the place's trace its one `agent unknown` record, as a settle's first write of an unknown does. A later settle writes none again.
4. It runs `start_waiting()` once, so the room the closes freed is used. A start opens an agent in its terminal, and asks the merge queue nothing.

`HostStarted` gives the counts observed, closed and unknown. flume host says them in one line.

- Not taken: settling each place where a start was observed exited, through `settle_place`. Its steps read the merge queue, so a silent sluice host would hold flume host's start, and every place with it, before any watch runs (`places-are-independent`).
- Not taken: writing each exit alone at the host's start and leaving its close to the place's settle. `record` leaves a running stage's exit to the step that closes it, and the claim closes the start as it stood at the host's start.
- Not taken: settling every place at the host's start. The pass reads every live start, as the claim says, and closes only the starts it found exited. A place with nothing pending stays unread (`a-settle-reads-only-the-places-where-something-is-pending`).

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

`watch_of` is unchanged where `Kept` holds both. So a program that ended in the pane, and was run again by herdr or by anyone, is heard gone at once: its id or its start time differs from what the open kept. Where `Kept` holds neither, as in a record written before this change or after an open whose process's start time did not read, the watch is the pane's, by herdr's `pane.exited` and `pane.closed`, as for a record that names no program. It reads no process, and keeps none. The module's doc comment says the open keeps the process, and the watch takes no other.

- Not taken: reading the process at the watch's arm alone. That is the 2026-12-19 gap: a watch armed after a herdr server's restart, or after a reboot, reads whatever runs the program in the pane then.
- Not taken: reading the process at a watch's first arm where the record keeps none, as now. A record that the open could not fill would then take herdr's restore as the agent.

### 5. A bare agent in a never-begun start's pane

**The step.** The NeverBegun step of `close_step` (decision 1), which a settle, a chart's session step and the host's start take, runs `begun_after` first and then a new `brought_back(id, at)`. `brought_back` reads the stage's start and acts only where both of these hold:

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

### 6. A process in a place's pane that flume did not start

A restart of herdr ends a place's agent, and herdr's restore leaves a plain `claude --resume` in its pane. That process is not the place's agent:

- **The watch hears the agent gone.** herdr's watch takes the process that its open kept, and no other (decision 4). So the exit of the agent's own process is heard, at its arm where flume host was down at herdr's restart, and the start is observed exited. A begun stage reads lost and a starting one never begun, and their room is free.
- **A settle ends it once quiet.** A lost stage's step ends what stands in its pane once quiet (`read_end`'s `end_foreign`), and a never-begun stage's step does the same (`brought_back`, decision 5). A conversation's is left for a person, as `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages` says.
- **A retry ends it before the next start.** Before it opens the stage's next start, a retry ends what stands in the pane of the stage's last start, as it ends each live agent of the place first (`end_each_agent`). It acts where all of these hold: the stage is not a conversation; its last start is exited, lost or never begun; and the terminal reads something other than stopped under that start's identity. Unforced, the retry ends it once quiet, and is refused naming it where it is not, as for a live agent that is not quiet. Forced, it ends it. As an open that fails closes the pane it made (`abandon` in herdr's and Rex's profiles), nothing that a start left stands beside the next one.

`retry_answering` in `acts.rs` runs this beside `end_each_agent`, through a new `end_left_behind(id, index, force)`, after `working` and before the stage's start. A conversation's retry is unchanged: it waits while its agent stands (decision 5).

- Not taken: ending what stands in a conversation's pane at its retry. A person may be talking in it, and the claim leaves it to the caller's stop, drop or done.
- Not taken: leaving it to the settles alone. A settle ends it only once quiet, and once the retry's start is the stage's, no step reads the earlier start's pane again.

**What stands in a pane.** Every read of what stands under a start's identity, a retry's, `brought_back`'s, `read_end`'s and a wait's among them, goes through one function, `Engine::stands` in `terminals.rs`. A terminal's `unknown` counts as something standing, since a herdr pane that herdr cannot classify may hold a person's session. The printed command also answers unknown to every state, and refuses every close, but it holds no pane that could fill again. So the terminal seam says whether it holds its agents, `Terminal::holds_agents`, true by default and false for the printed command. In one that holds none, nothing stands once the start's observation is exited.

**Each retry of a conversation.** The stage's end keeps `left_in_pane` until its next start is made. So `left_beside` in `acts.rs` reads it in every state between: never begun, waiting for room after an earlier retry, on hold, or not reached. A second retry of a lost conversation that still waits is a lost conversation's too, and carries it still (`carries_lost`).

- Not taken: reading `unknown` as nothing standing everywhere. A retry would then open beside an agent that herdr cannot classify.
- Not taken: the printed command's state reading stopped once its lease ended. After a reboot a lease may not have lapsed yet, or never have been renewed, and the retry would be refused until it did.

### 7. Every step observes first, and what is pending

`settle_place` writes each live start's observation (`record`) before its first step and after each step. Every step of the settle reads the record that observation wrote, and the acts read the observation, as `flume-hears-each-agents-exit-from-its-own-machine` built.

This change adds tests for the states the claim names, never begun and lost, and changes no reader:

- `observations.rs` gains a never-begun start that speaks after its exit is heard, and a lost stage whose pane holds a bare agent.
- `pending` needs no new reason. `Pending::Runs` already reads a start whose record holds no exit before any reason the place waits on, and a tidied place's tidy ended its agents. The variant's doc comment cites `a-settle-reads-only-the-places-where-something-is-pending`, and the unit test `a_start_that_holds_room_is_pending_whatever_its_place_waits_on` holds the spec's scenario.

### 8. The suites

The engine scenarios of the held-state and agent-observation deltas go into `crates/flume-conformance/src/engine/restart.rs` and `observations.rs`, by the names the deltas give, each citing the clauses it holds. A rebuilt core in a scenario runs `on_host_start` alone, with no settle, as flume host does at its start. The resident's unit test takes the place of `flume_host_arms_each_live_start_before_its_first_settle`. The herdr tools tests run against the pinned herdr in the tools layer.

## Risks / Trade-offs

- **A slow read in a close holds the host's start.** The pass closes those starts one after another. Each close reads the start's terminal, its agent's own record and, for a begun stage, its deliverable in the place, each call bounded, and never the merge queue. → The counts line says when the pass ended, and the subscription and settles follow it at once.
- **A clock set back across a boot could read a start begun after the boot as begun before it.** `kern.boottime` and `btime` are wall clock, like `started_at`. → The comparison is strict, and a start's clock and the boot's come from one host. A host whose boot time does not read keeps the watch's answer.
- **A start opened in the second before a reboot, whose `started_at` equals the boot time by rounding, is left to its watch.** → Its watch hears the profile's process gone, kept at open by herdr.
- **The fake terminal hears a bare agent's run as another run.** It cannot show herdr's lazy read. → The tools tests show herdr's keep at open against the pinned herdr.
- **A herdr record that keeps no process is watched by its pane.** Where herdr's restore brings the pane back under its id, that watch reads the pane living. → Every open of this release keeps its process, and a record written before it kept its process at its first watch. Only a record whose watch never armed, or whose open read no start time, is watched so.
- **A retry unforced is refused while a bare agent in the last start's pane works.** → Its words name the agent and the forced retry that ends it, as a retry's refusal for a live agent does.
- **Both this change and `a-start-holds-room-and-an-account-only-while-its-agent-runs` edit the never-begun step.** → Each adds its own call after `begun_after`: this one for what stands in the pane of an exited start, that one for the start's own living agent. The two never act on one start in one state.

## Migration Plan

- A herdr record written before this change keeps the process its first watch read. One whose watch never armed keeps none, and is watched by its pane (decision 4). A reboot is caught by decision 3 for both.
- The first flume host of this release observes every live start at its start. A host whose agents all survived a restart of flume host alone closes nothing.
- An earlier release reads `rebooted` as an exit it does not know. The way back is a fix forward, as for the previous change's exits.
