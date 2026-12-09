# Design

## Context

See proposal.md for why. The design rests on the accepted invariant `every-process-of-a-stages-agent-ends-with-the-agent@cc7326e6143f`. Its choices of the token, the scope and the moments of the end are proposed to Boom as the decision `flume-holds-each-start-by-its-secret-and-the-hosts-scope@e0ec90bdaafb`, caused by that invariant. It rests on these claims as they stand:

- `a-session-in-a-herdr-pane-is-herdrs-child-and-flume-owns-its-place`: an agent is its terminal's child, never a worker of flume host. So `workers-end-with-their-owner`, `each-worker-starts-through-process-wrap` and `a-resident-ends-its-leftover-worker-groups-when-it-starts`, which hold a resident's workers by their process groups, do not reach it. A group would not hold it anyway: Claude Code's Bash tool starts each command in a session of its own.
- `an-agent-stops-short-only-through-flume-with-its-starts-secret`: each start carries a secret that flume gave it alone, and "a process that the agent started" carries it too. That secret is the mark this design ends processes by.
- `an-agent-ends-only-the-processes-it-started` binds agents, and `nothing-detached` binds every tool. flume ends an agent's processes by its hold, never by a pattern over the host's processes, as the invariant says.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`: flume ends a hold only once its agent has ended. That is after a close the terminal answered closed, or once the start is no longer live.
- `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`: an agent runs in the host user's login environment. `XDG_RUNTIME_DIR` belongs to it wherever pam_systemd sets it at the user's login.
- `code-outside-a-profile-names-no-tool`, `flume-runs-every-program-its-terminal-can-start-under-a-profile`, `a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name`, `every-act-of-flume-is-safe-to-repeat`, `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`, `code-behaves-correctly-under-load`, `a-gate-test-asserts-no-real-time-bound`, and `a-code-comment-says-its-point-or-names-a-claim`.

The family: no other tool of it starts an agent. sluice and the runner hold their workers by process groups. A run of sluice takes only the variables `run_keeps` names, so it never carries an agent's mark. It ends with `sluice host`, as the invariant's "does not break it" says. So the hold has one owner, flume, and nothing in the other tools changes.

Today an agent starts as its terminal runs its command: `AgentCommand`'s program, after the launcher's words where its profile does not build started. It ends by `Terminal::close`, which ends the pane's or the block's process group. Every place in the core that ends an agent goes through `AgentOn::close` in `terminals.rs`.

## Goals / Non-Goals

**Goals:**

- Each start, an agent's or a command stage's run, is held from the program's first instruction, and its hold ends each time flume ends its agent and once it is no longer live, at any depth, whatever session or group a process made.
- An end is safe to repeat and survives a restart of flume host: the place records each hold until its end is answered.

**Non-Goals:**

- A process a resident starts for the place, as a run of sluice, is its resident's.
- A process that clears its environment and leaves the scope, or runs where the host has no scope, escapes. Only a cgroup holds a process that clears its environment, as the invariant says.
- No limit on what an agent's processes use: the scope holds them and sets no quota.
- No status field for a hold. A hold that leaves a process shows as a failure of the place.

## Decisions

### 1. The hold goes through the host, and no profile

The hold reaches the host's service manager and process table, as the host's clock, its secrets and `process.rs`'s reading of the process table do. So it is two calls of the `Host` interface, which seam-contracts places beside the seams and not among them:

```rust
/// What holds a start's processes: the words a terminal starts its
/// program after, and the scope they make; none of either where the host
/// has no scope.
pub struct StartHold { pub words: Vec<String>, pub scope: Option<String> }

/// An end of a hold: every process of it ended, or what it left, in the
/// host's words.
pub enum HoldEnded { Ended, Left { words: String } }

fn hold(&self, secret: &Secret) -> StartHold;
fn end_hold(&self, secret: &Secret) -> HoldEnded;
```

Each has a default for a host that builds no hold: `hold` gives no words and no scope, and `end_hold` answers left, in words saying the host ends no hold. `RealHost` and `FakeHost` each build both. The real host's code lies in a new `crates/flume/src/host/hold.rs`. It names systemd, the host's service manager, which is not a tool of `code-outside-a-profile-names-no-tool`'s list, and none of that list.

Not taken: a seam with a `systemd` and a `mark` profile, bound in the `[profiles]` table. The invariant binds the choice to whether the host has cgroups, which is a fact of the host, so no repository's binding may choose it. `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed` binds seams, and this is none.

### 2. The mark is the start's own secret

Every start already carries `FLUME_SECRET`, a secret no other start has, from the host's `secret()`. Every process the agent starts inherits it, and the stop-short claim reads it so. The hold's mark is that variable with that value, so no new variable enters the agent's environment, and the agent-programs requirement of the four `FLUME_*` words stands. A resume gets a secret of its own at its claim, as each start does, so ending a resumed start's predecessor never ends the resume.

Not taken: a new `FLUME_HOLD` variable. It would mean a fifth word in every profile's command and the start's record, and would hold nothing the secret does not.

### 3. The real host's scope

The real host finds once, at its first `hold`, whether it has a scope, and keeps the finding for the life of its process. It has a scope only on Linux, where `/sys/fs/cgroup/cgroup.controllers` exists, which is cgroup v2. `systemd-run` must also be on the login environment's `PATH`, and `systemd-run --user --scope --quiet --collect -- true`, run under the login environment alone by `process::run_bounded` within ten seconds, must exit 0. Otherwise it has none, macOS always.

Where it has one, a start's hold is:

- scope: `flume-agent-<the first 16 hex digits of the SHA-256 of the secret>.scope`. It is named for a digest, never the secret, since a process's cgroup path is readable by every user.
- words: `<systemd-run by its absolute path> --user --scope --quiet --collect --property=TimeoutStopSec=5 --unit=<scope> --`.

In scope mode, systemd-run makes the scope with its own process, then execs the program in that process. So the program's process is the one the terminal started, which the launcher's word and `program_process` read as before, and every process it starts, at any depth and in any session, is in the scope's cgroup. `--collect` unloads the scope once it ends, a failed one too, so a name is never left taken.

The end stops the scope named for the secret: `systemctl --user stop <scope>` under the login environment, bounded at fifteen seconds. It exits 0 once every process of the scope ended: systemd sends SIGTERM, then SIGKILL after the scope's five seconds. Exit 5, the unit not loaded, means nothing is left in it. Any other answer is a process left, in systemctl's words. The scope's name comes from the secret again, so the end needs no record of the scope. The place records the scope only for a person who reads its held state.

The probe and the scope reach the user's manager through `XDG_RUNTIME_DIR`. So `LOGIN_NAMES` in `host/mod.rs` gains `XDG_RUNTIME_DIR`. The login shell then starts from it where flume's own environment holds it, as a unit of the user's manager and a login session both do. herdr's pane and Rex's `env -i` both give the agent the login environment, so `systemd-run` in the agent's command finds the same manager the probe found.

Not taken:

- flume host moving the agent's process into a scope after the terminal opens it. Anything the program starts before the move stays out.
- Writing the cgroup's `cgroup.kill` directly. It goes around the manager that owns the cgroup, and the invariant names a systemd user scope.
- A D-Bus client in flume. It is a large dependency for what `systemd-run` and `systemctl` do, and they are always the running manager's own version.

### 4. The real host's end by the mark

On every host, after the scope where there is one, the end ends each process whose environment holds `FLUME_SECRET=<secret>`. That covers a host with no scope, and a process that left the scope by starting a scope of its own.

- `process.rs` gains `environment(pid)`: on macOS, the environment after the arguments in the same `KERN_PROCARGS2` buffer that `args` reads; on Linux, `/proc/<pid>/environ`. Each gives none for a process of another user or one that ended.
- The end lists the host's processes and selects each whose environment holds the mark, never `std::process::id()`. It sends SIGTERM to each, then lists again every 100 milliseconds for up to five seconds, sending SIGTERM to each new one, and returns at the first listing that finds none.
- After the five seconds, it sends SIGKILL to each that still holds the mark, listing again until a listing finds none, at most ten times. It reads a process's environment again just before each signal, so a process ID the system gave to another process is never signalled.
- It answers ended, or the processes left, each by its ID and its program, or why the host's processes could not be read.

The five seconds are a bound in the code with its reason, as `code-behaves-correctly-under-load` allows. SIGTERM lets a process tidy what it holds, as git removes its `index.lock` on SIGTERM, before SIGKILL, and the scope's `TimeoutStopSec` keeps the same grace. An end that finds no process returns at once, so a settle waits only where an agent left something behind.

### 5. The place records each hold

`HeldState` gains `start_holds: Vec<HoldHeld>`, beside `holds`, its caller's holds on its stages, one entry for each start: its identity, its secret, the scope its hold made, and `ended_at`, when the host answered its end ended. It is left out while empty and reads empty in a place written before.

- The claim of each start, an agent's in `start.rs` and a run's, asks `host.hold(&secret)` and appends the entry in the same write that records the start, before the terminal opens it. `open` and `open_run` give `hold.words` as `command.hold`.
- A list on the place, and no field of `StartHeld`: a stage's next start replaces its `start`, and a hold not yet ended must outlive that, as a lost start replaced by its caller's retry does.
- Each entry holds the secret, which `StartHeld` already holds in the same file, readable by the host's user alone. Status gives nothing of it.
- `keep_for_ends` clears `start_holds` in the document it keeps for a tidied place's ends, since the tidy ended every hold.

`AgentCommand` gains `hold: Vec<String>`, left out while empty. A terminal puts it before the launcher's words and the program, as decision 7 says.

### 6. When the core ends a hold

- **At each close.** `AgentOn` carries the host and the start's secret. Its `close`, once the terminal answers `Closed`, calls `end_hold` at once and gives back `Closed` whatever the end answered. Every end of an agent the core makes goes through it: a delivered stage, a stop, a drop, a done, a hibernation, a spent account, a start begun otherwise, a never-begun start and a tidy. A refused close ends nothing.
- **At each settle.** A new `holds.rs` gives `Engine::end_holds(id)`. For each entry whose `ended_at` is none and whose identity is no live start of the place, it calls `end_hold`. The settle runs it on a live place; a place whose work is over has its holds ended by its tidy, so the tidy's end is the one that keeps it. On `Ended` it records `ended_at`. On `Left` it pushes the host's words to the place's failures where the last failure is not the same, as `failed_end` does, and leaves the entry for the next settle. A stage's start that is not live and has no entry, a start written before, gets an entry with no scope, ended the same way. The settle of a place runs it after it reads the place's ends and before it starts any stage, so a start replaced in the same settle was ended first.
- **At each tidy.** Once no start of the place is live, and before the place's teardown or removal, the tidy runs `end_holds`. Where an entry is left, it keeps the place, named with the host's words, as a place that holds work is kept: `Kept::Teardown` at the step `the end of its agents' processes`, so no new reason enters the held state. The next tidy ends it again.
- The close and the settle may each end one hold. A second end finds nothing and returns at once (`every-act-of-flume-is-safe-to-repeat`). The close never records, so a write of held state needs no new path through `AgentOn`.

A conversation's agent that the terminal brought back and left in its pane for a person stays live, so no hold of it ends until its caller's stop, drop or done ends it (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

### 7. Each terminal starts the program after its hold's words

- **herdr**, at open: the words before the program are the hold's, then the launcher's. The kind's link in the start's folder leads to the first of them, and `agent start` passes the rest, then the program's absolute path, then the arguments. Where both lists are empty, the link leads to the program as now. `Kept.program` stays the program the settings name, so the foreground check reads it once systemd-run and the launcher have exec'd into it.
- **herdr**, at a run: `run_line` quotes the hold's words, then the program and its arguments.
- **Rex**: `start_script` puts the hold's words after `/usr/bin/env -i` and its variables, before the link or the run's program. Rex runs Claude Code alone and passes no launcher words; that is unchanged.
- **printed**: `line` puts the hold's words before the launcher's words and the program, for an agent and for a run.

The core reaches each through the terminal seam, as `AgentCommand` carries the words. The fake terminal keeps the command it was given, which the engine's scenarios read.

### 8. The fake host

The fake host gives, where a test scripts a scope, the words `/host/bin/hold <secret> --` and the scope `hold-<secret>`, and none of either otherwise. It logs `hold <secret>` and `end_hold <secret>`, and answers `Ended`, or the words a test scripts for its next end. It runs what a test gives it during its next end, once, as `at_next_sleep` does, so a scenario reads what stands while a hold ends. The engine's scenarios are in a new `crates/flume-conformance/src/engine/agent_processes.rs`. The new test `each_agents_processes_end_with_the_agent` in `tests/engine.rs` runs them alone. They cite the statement's clauses on ending an agent: 16, 31, 40, 45, 51, 52 and 64.

### 9. The real host's tests

`crates/flume/tests/host.rs` holds the real host's tests, which run on Linux and macOS in the fast layer:

- `a_processs_environment_is_read`.
- `a_hold_ends_every_process_that_carries_its_mark`. It starts each process with `pre_exec`'s `setsid` or through a parent that exits, under a scratch secret from `host.secret()`. It reaps or reads each by its ID, so it asserts no bound on real time, and it ends every process it started before it returns (`a-gate-test-asserts-no-real-time-bound`, `a-leaked-child-fails-its-test`).
- `the_real_host_holds_a_start_in_its_scope_where_it_has_one`. Where the host's finding is a scope, it reads `/proc/<pid>/cgroup` of each sleep for the scope's name, then ends the hold. Where it is none, it asserts that the hold has no words and no scope. So a Linux runner proves the scope only where it runs a user manager for its user.

systemd is the host's service manager, which no tree can pin, as the NixOS module's `flume-host` unit relies on the host's systemd. So `tools-at-their-pinned-versions` reaches neither `systemd-run` nor `systemctl`.

## Risks / Trade-offs

- [A Linux host whose login environment lacks `XDG_RUNTIME_DIR`, or whose user manager is not running] → the probe finds no scope, and the mark ends what the agent started. Only a process that also clears its environment escapes. The site says what a Linux host needs for a scope.
- [An end that finds marked processes holds a settle for up to five seconds, plus the scope's stop] → only where an agent left something. An end that finds nothing returns within one listing of the process table.
- [Under the printed command, a person runs the agent's line] → the printed command refuses every close, so no close ends its hold. Its hold ends once its start is no longer live, or at the tidy, as any start's does, and its line runs it in the scope where the host has one.
- [A process that ignores SIGKILL, in uninterruptible sleep] → the end names it, the place's failures say so once, and the tidy keeps the place until it ends.
- [The first start after flume host starts waits on the finding of its scope, within its ten seconds, under the room lock] → once for each process of flume's, and `systemd-run` answers in a fraction of a second where the manager runs.
- [The mark's end reads every process of the host's user] → it reads each environment only to compare one variable. It keeps nothing of what it read and logs only the IDs and programs of what it signalled.

## Migration Plan

A place made before this change holds no holds. Its live start's close ends that start's processes by its secret. Each start of it that is not live, and has no entry, is ended by its secret at its next settle and recorded with no scope. No setting changes and nothing needs to be run by hand. Rolling back leaves `start_holds` in the held state, which an older flume does not read.
