# Design

## Context

See proposal.md for why. Today a start's record carries `live: bool`, "started and not yet read ended" (`crates/flume-seams/src/held.rs`). About thirty places in `crates/flume-core` write it, false at each close and true again when an answer reopens a kept-open start. The readers include `live_start`/`live_starts` (`start.rs`), `pending` (`pending.rs`), the queue's count (`room.rs`), status (`status.rs`), stop and message (`acts.rs`), and `advance`/`run_over` (`settle.rs`). A start's agent ends only where a settle reads `AgentState::Stopped` (`reading.rs`, `read_agent` → `state_of`): the terminal's reading, or the agent seam's `ended`, Claude Code's SessionEnd mark, where the terminal reads unknown. herdr's profile reads the pane's foreground program by `pane process-info`. Rex's reads `process` and `program_status`. The printed profile reads unknown, so a printed start ends only on its agent's record. No profile hears an exit: herdr's and Rex's doc comments say they keep no watch. flume host (`crates/flume/src/resident.rs`) wakes only at sluice's subscription, at a socket ask to settle, and at its minute backstop.

The claims this design rests on:

- `one-observation-says-whether-a-starts-agent-lives`, `an-agent-lives-until-its-machine-sends-its-exit`, `flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now`, and the terms `live` and `start`: the model.
- `rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`: Rex's calls and its watch.
- `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`: arming is a bounded call.
- `no-terminal-settles-a-place`: the watch wakes flume host and settles nothing.
- `code-outside-a-profile-names-no-tool`: the core never names herdr, Rex, kqueue or a pidfd.
- `every-process-of-a-stages-agent-ends-with-the-agent` and `flume-holds-each-start-by-its-secret-and-the-hosts-scope`: the secret stays the mark that ends processes.
- `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription` and `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`: the minute settle stays.
- `flume-launches-only-when-a-caller-asks-and-only-on-its-own-host`: no exit crosses machines.
- `the-agent-seam-answers-from-the-programs-own-record-or-says-unknown`: what the agent said.
- `flume-runs-every-program-its-terminal-can-start-under-a-profile`: the agent seam's parts.
- `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`: the lease's file.
- `each-command-of-flume-asks-flume-host`: `ack leased` asks flume host to settle.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`: a pane read stopped before the exit is not quiet.
- `flumes-agent-lifecycle`: the narrative that includes them.

## Goals / Non-Goals

**Goals:**

- One function that observes a start's agent, which every reader of liveness calls, and no `live` flag anywhere.
- One watch for each start, armed by the start's terminal profile, that hears the exit when it happens and wakes flume host.
- A record that caches the last observation and its time, overridden by the observation.

**Non-Goals:**

- What a start does at the moment of its exit beyond writing the close its state already names: closing a never-begun start whose agent still runs, stopping it once quiet, and reporting one that never goes quiet (`a-start-holds-room-only-while-its-agent-lives`) are not built here. Neither is status giving each count of room with its starts, the records of each wait (`each-wait-on-an-agent-or-the-merge-queue-is-a-record`), the deliverable since the last ask, or a message's record of its receipt. A start closed while its agent runs holds room here only because the term `live` says so.
- The order of flume host's start beyond arming before its first settle. The claim `every-step-of-a-start-reads-whether-its-agent-lives-first` is not built here.
- Reaching another machine. A machine that runs agents runs its own flume host, and herdr's `--remote` and the Rex app's remote hosts stay views.

## Decisions

### 1. One observation, read at two depths

`crates/flume-core/src/observe.rs` gives `Engine::observe(place, start, look) -> Observation`, following the narrative's `observe`:

- **The opening.** Where `start.opening` is some, the start is coming up while the host reads the opening command alive. Once it no longer runs, the start is exited, never opened.
- **No agent named.** Where `start.named` is false and no opening runs, the start is exited, never opened.
- **A recorded exit.** Where the record already holds an exit, that exit is the observation and no watch is armed: an exit is final.
- **The watch.** Otherwise the observation reads the start's watch, arming it first where none is held. An exit heard is exited with its why. A lost sender is unknown with its why. No sender yet is coming up until `started_at` plus the stage's limit, then exited, never renewed. Nothing heard means the agent lives.

`Look::Life` stops there, and the room count, `pending` and the filters of `live_starts` use it. Each of them would otherwise run a terminal call for every start under the room lock. `Look::Whole` adds, for a living agent, its doing and what it said. Its doing is the terminal's `state()`, with asking taken as `state_of` takes it now and stopped read as unknown, so it is not quiet. What it said is the agent seam's started, received and asking, as `read_agent` reads them. Status, stop, message and each step that acts on the agent use `Look::Whole`. Both depths share the life part, so they cannot disagree on whether the agent lives.

- Not taken: two functions, one for life and one whole. Two functions can drift into two answers, which the claim forbids.
- Not taken: always reading whole. The queue is counted under the host-wide room lock, and herdr's calls are bounded at ten seconds.

### 2. The record: `named` and `observed`, and no `live`

`StartHeld` loses `live`. It gains two fields:

- `named: bool`: the terminal's open answered opened. It is written once, where `open` clears `opening`.
- `observed: Option<Observed { observation, at }>`: the last observation a settle wrote.

The types `Observation`, `Exit` and `Heard` live in `flume-seams`. Status gives them, and the held state stores them.

Exit reasons:

| Reason | When |
|---|---|
| `code` | The exit code was read. |
| `ended` | The process ended and its code was not read. |
| `gone` | The process, block or lease was absent when the watch was armed. |
| `lapsed` | A lease ran out with no renewal. |
| `never_opened` | No agent was named and the opening command no longer runs. |
| `never_renewed` | A printed start had no renewal by its stage's limit. |
| `recorded_before` | The record was written with `live: false` before this change. |

**Settles.** Each settle step that observes a start writes `observed` where it differs, by the observation's kind or why, never by its time alone. It then takes the move the observation implies. The steps that read `Stopped` today read `Exited`: `deliver_reading`, `read_end`, `end_foreign`, `left_stopped`, `read_unsettled`, `session_holds`, `advance` and `run_over`.

**Closes.** Every write of `start.live = false` goes. The close that each such site writes, the stage's state and the end, stays. `open_sessions.rs`'s `start.live = true` on an answer goes, since the kept-open agent never stopped living.

**Filters.** `live_starts` keeps the starts whose record holds no exit and whose `Look::Life` observation is not exited.

**Documents written before.** A serde shim reads a legacy `live` once:

- `true` reads as `named` with no observation.
- `false` reads as `named`, observed exited with `recorded_before` at `started_at`.

Neither is written back.

- Not taken: keeping `live` as a field derived from `observed`. Two fields that mean one thing drift apart, and the brief keeps no live flag beside the observation.

### 3. The terminal seam's watch

`Terminal::watch(&self, agent: &Identity, wake: Wake) -> Box<dyn Watch>` arms the watch, where `Wake = Arc<dyn Fn() + Send + Sync>`. Its default answers `Lost` with `NO_WATCH`, "the terminal keeps no watch", as the seam's other defaults answer, and every profile of flume's and the fake build their own. `Watch::heard(&self) -> Heard` returns one of:

- `Nothing`
- `NotYet`
- `Exited { exit }`
- `Lost { why }`

Arming is one read within the terminal's bound, so an agent that is already gone answers `Exited` at its first `heard`. A watch calls `wake` once, when it hears the exit or loses its sender. Dropping a watch ends whatever thread or child it holds.

**Where the watches live.** The engine holds them in `Mutex<BTreeMap<Identity, Box<dyn Watch>>>`. The engine's wake is set by `Engine::on_exit(wake)`, and a no-op until then. Each watch is dropped when its start's exit is written or its place is tidied. A watch that answered `Lost` stays, answering `Lost`, until the settle after the one that read it: the first observation of that settle drops it and arms the start's watch again, so a sender out of reach costs one bounded read a settle. That re-arm is the one read that may hear the exit at once.

The watch settles nothing and keeps no watch over the host. The seam's doc comment says this, so `no-terminal-settles-a-place` holds. Status still gives no terminal a watch.

- Not taken: an engine-wide process watcher. Process ids and panes are a profile's, and the core names no tool.
- Not taken: polling `state()` at each settle. That hears an exit only at the next read, which the decision rules out.

### 4. herdr: the exit notice on the agent's process

`crates/flume/src/host/exit.rs` gives `notice(pid, started) -> Result<Notice, Gone>`, through `libc` with no new crate:

| | macOS | Linux |
|---|---|---|
| Register | `kqueue`, `EVFILT_PROC` with `NOTE_EXIT` | `pidfd_open` |
| Wait | `kevent` | `poll` |
| Stop at drop | `EVFILT_USER` | a pipe |

**Registration.** It checks the process's start time through `process::listed`'s readers both before and after registering. A process that is gone, or one with another start time, is `Gone`. Checking after registering closes the window in which the id could be reused. The OS gives no exit code to a process that is not its child, so the exit reads `ended`.

**The profile's watch.** The herdr profile's `Kept` record gains `pid` and `started`.

- **Where the record holds them:** the watch arms the notice on them.
- **Where it does not:** the watch reads `program_process` once. `Runs { pid }` makes the profile read the process's start time, keep both in the record, and arm the notice. `Nothing` is gone. `Unknown` falls back to the pane, below.

**The pane, where no process is read.** The fallback uses herdr 0.9.5's `events.subscribe` with `pane.exited` and `pane.closed` on the recorded server's socket. Each socket has one connection, held by the profile and shared by its watches by pane id. The subscribe call is bounded. A pane that is already gone, or a server that does not run, is gone. A subscription that ends, or that does not answer within its bound, is `Lost`.

**Why the process and not the pane.** The profile types the agent's command into flume's pane shell. That shell outlives the agent, so `pane.exited` fires only when the pane goes.

### 5. Rex: `rex wait` on the block

The Rex servers stay flume's own, as "Rex's servers are flume's own" and "Where Rex opens an agent" hold now: each terminal session of the host is a server at its socket in flume's state, each base a Rex session, each place a window, and each agent a block. The watch adds a read and a wait to them, and changes none.

The Rex profile's watch first reads the block's `process` through `block_call`, as `read_state` does:

| `process` answers | The watch answers |
|---|---|
| block not found, or no server at its socket | gone |
| `last_exit` set | the exit with its code |
| no answer within the bound | `Lost`, naming the bound |
| a record whose socket is not a local path | `Lost`, naming it, with no command run |
| the child still runs | starts the wait below |

**The wait.** The watch starts `rex --autostart=false -S unix://<socket> --timeout 10s wait <block> -s <session> --json` as one child. It runs in its own process group with the caller's `REX_*` stripped, by the runner that `Process` uses. A reader thread takes its one line:

| `rex wait` answers | The watch answers |
|---|---|
| a payload | the exit with its code |
| status 3, not found | gone |
| it ends with no payload, as when the server disconnects | `Lost` |

A watch dropped while its wait runs kills the child with its group. The reader reaps the child under a lock that the drop takes too, so a drop after the reap signals nothing: the group's id may then be another process's. `rex wait` returns a terminal block's child's exit status even with the block kept open (`exit.on_completion` false). It is preferred over `block stream`, whose data references carry `child_exited` among other data. The tools tests check the wait's payload, its status 3 and its words against rex 1.0.1.

### 6. The printed command: a lease kept by `flume ack leased`

The printed profile is built with flume's binary, the path the host names as its launcher. It leads each line with `<flume> ack leased --`, before the hold's and the launcher's words.

**What `ack leased` does:**

- It checks `FLUME_AGENT` and `FLUME_SECRET` against the start's record, as `ack exited` does, and refuses another start's secret before running anything.
- It writes `printed/<identity>.lease` in the place's own folder as `{"renewed": t, "until": t + 60}`, by a write to a temporary file and a rename.
- It runs its command as its one child, under its own environment.
- It renews the lease every 20 seconds while the child runs.
- It catches SIGINT and SIGQUIT while the child runs, and drops each. A Ctrl-C or a Ctrl-\ in the agent's terminal goes to the whole foreground group, to interrupt the agent's turn, and must not end the lease while the agent lives. Each is caught, not ignored, so the child's exec gives it back its default action.
- At the child's exit, it writes `{"ended": code}`, giving 128 plus the signal for a child killed by a signal. It then asks flume host to settle the place, as `ack exited` does, and exits with the code. A command that cannot be run ends the lease with 127 at once.

The renewal period is a parameter of the function, so a unit test can run it at 50 milliseconds.

**The printed watch.** It reads the lease file at each `heard`:

| The lease file | `heard` answers |
|---|---|
| no mark for the identity | gone |
| a mark and no lease | `NotYet` |
| `ended` | `Exited { code }` |
| `until` passed | `Exited { lapsed }` |
| otherwise | `Nothing` |

A timer thread calls the wake at `until` and re-reads the file then, sleeping again where a renewal moved `until`. A lapse is final once a settle writes it: a later renewal changes no record, since a recorded exit is never observed again.

- Not taken: renewing through flume host's socket into the held document. That costs a compare-and-set write every 20 seconds per start, and loses renewals while flume host restarts.
- Not taken: renewing from the agent's hooks. An idle agent sends no hook and would lapse while it lives.
- Not taken: only reporting the exit. A renewer that is killed would then hold room forever.

### 7. flume host

`resident.rs` calls `core.on_exit(wake)` before its first settle. The wake notifies a second `Notify`, `exits`, beside `heard`. In `run()`'s `select!`, `exits` settles at once, with no `GATHER`, and an exit heard while a merge-queue change gathers, or while the gather after a place's settle beside the watch that moved what the resident follows runs, ends the gather. Exits heard together, or heard while a settle runs, make one settle after it, as `Notify`'s single permit gives. Before its first settle, `run()` calls `core.arm_live()`, which arms the watch of every start, in every place, whose record holds no exit. The minute settle stays. It reads watches through `observe`, and asks no process and no agent. The `Driven` test fake gains `exit()`, which calls the wake that `on_exit` was given.

### 8. The agent seam loses `ended`

The narrative's observation takes doing from the pane and never from a flag that a plugin keeps, and takes the exit from the watch alone. So `Part::Ended` and `Agent::ended` go from the seam, Claude Code's profile, the common profile and the fake agent, and `state_of` reads no `ended`.

The parts are fifteen. Status's `degraded` never names `ended`. A part's word `ended` is refused when read.

Claude Code's plugin keeps its SessionEnd hook and its mark. That record is the program's own, and flume reads nothing of it. `flume-runs-every-program-its-terminal-can-start-under-a-profile` still holds as written: its line "ended: from the terminal" is now true for every profile, so no new version of it is proposed.

### 9. Unknown, said once

A settle that writes `observed` as unknown where the record held otherwise sends one telemetry record, `agent unknown`, under the start's span, naming why. A settle that writes an exit sends `agent exited`. Status gives the unknown with why and since when, taken from `observed.at`. No end goes to a recipient for it.

### 10. The fakes and the suites

**The fake terminal.** Each `Running` gains a run number, and bringing an agent back bare starts a new run. A watch records the run current when it is armed. It hears an exit when the run stops by `kill`, `close`, a state set or scheduled stopped, or `forget_all`, unless a test holds the exit back, and calls its wake at once. So a scenario that reads an agent stopped today hears its exit with no change, and one that reads a pane stopped before its exit holds the exit back first. Test controls:

- `hold_exit` and `send_exit`: hold an exit back, then send it.
- `no_sender`: script a watch that answers `NotYet`.
- `lose` and `reach`: put a watch's sender out of reach and bring it back.

The fake logs each arm.

**The seam suite.** `crates/flume-conformance/src/seams/terminal.rs` gains the three watch scenarios. Each profile's harness ends a program its own way: herdr's and Rex's tools harnesses end the program in its pane or block, and the printed harness writes the lease as `ack leased` would.

**The engine suite.** The engine's scenarios of `agent-observation` go in a new `crates/flume-conformance/src/engine/observations.rs`, run by `the_engine_passes_its_scenarios`.

## Risks / Trade-offs

- **One thread per live start's watch.** The room the host gives bounds it to tens of threads, each blocked on a kernel wait or a child's output.
- **macOS and Linux give no exit code for a process that is not flume's child.** herdr exits read `ended`. Rex's `child_exited` and the lease give codes.
- **A herdr start whose program the profile cannot read waits on its pane.** It holds room until the pane goes, since flume's pane shell outlives its agent. Only a record written before names no program.
- **A lease outlived by a flume host restart of more than a minute lapses.** The printed start then closes as its state names, and its agent runs on bare. A person's printed start is rare, and the lapse is said in status.
- **The fake terminal sends its exits at once, which hides races.** The tools tests watch real herdr and Rex processes, and `host::exit` has unit tests of its own.
- **An earlier release cannot read a place this release wrote.** It requires the `live` flag that this release no longer writes, so a regression is fixed forward rather than rolled back.
- **Removing `ended` changes status's `degraded` values.** It does not change status's form. No socket schema holds the parts.

## Migration Plan

Held documents read their `live` flag once, as decision 2 gives, and are written back without it. The first flume host of this release arms every start whose record holds no exit, and hears at once each exit that was missed. An earlier release requires `live`, so it cannot read a place that this release wrote, and the way back from this release is a fix forward. A printed start's line printed before this release carries no lease. Its watch answers `NotYet`, and it comes up until its stage's limit, then exited, never renewed, and closes as its state names.
