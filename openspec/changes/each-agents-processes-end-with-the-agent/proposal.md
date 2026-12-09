# Proposal

## Why

On 2026-12-08 an agent of a cloud fix started 14 busy loops in the background of one command. Their parent ended, so they went to the host's first process, and they ran 66 minutes after the stage and the place ended, holding deneb's load near 67 while three new places waited for their prompts. The load of 273 that morning had the same cause. flume ends a stage's agent by closing it in its terminal, which ends the agent's own process group, and Claude Code's Bash tool starts each command in a session of its own, so nothing holds what those commands start.

The accepted invariant `every-process-of-a-stages-agent-ends-with-the-agent@cc7326e6143f` says what holds: when flume ends a stage's agent, every process the agent started, at any depth, ends with it, by a systemd user scope where the host has cgroups, and by a token in the agent's environment where it has none.

## What Changes

- **A start runs in its hold.** At each start of an agent, and of a command stage's run, the core asks the host for the start's hold by the start's secret. Where the host has a scope, the hold gives the words that start the program in a systemd user scope of the start's own, and the scope's name, which the start records. Where it has none, the hold gives no words. The start's mark is its secret in `FLUME_SECRET`, which every start carries already and every process it starts inherits.
- **Each terminal puts the hold's words first.** The herdr, Rex and printed-command profiles start an agent's program, and a run's, after the hold's words and before the launcher's words, so the scope holds the program's process from its first instruction.
- **An agent's end ends its hold.** Once the terminal answers a close of a start's agent closed, the core asks the host to end that start's hold at once. A close the terminal refuses ends nothing.
- **A start that is no longer live has its hold ended once.** Each settle of a place, before it starts any stage, and its tidy, before its teardown, end the hold of each start that is not live and whose hold the place does not record ended, an agent that stopped by itself among them, and record it ended. A hold that leaves a process is named once among the place's failures and ended again at the next settle.
- **The real host's hold.** On Linux with cgroup v2, where `systemd-run --user --scope` started under the host user's login environment reaches the user's manager, the hold is a transient scope named for the start's secret, and its end stops the scope. Every end then ends each process of the host's user whose environment holds the start's mark: SIGTERM, a grace of five seconds, then SIGKILL until none is found. flume never ends its own process, and never chooses a process by its name or by a recorded list of process IDs.
- **The login environment carries the user's runtime folder.** `XDG_RUNTIME_DIR` joins the variables of the host user's own that their login shell is started from, so an agent's environment reaches the user's manager as a login session does.
- **The fake host** scripts whether it has a scope and what an end leaves, and logs each hold asked and each end.

## Capabilities

### New Capabilities

- `agent-processes`: a start's hold and its end. It covers the hold asked at each start and recorded with it, its end once the agent is closed, the ends of each start that is no longer live at a settle and at a tidy, a hold that leaves a process, the real host's scope and mark, and the runtime folder in the login environment.

### Modified Capabilities

- `seam-contracts`: the host gives a start's hold and ends it; an agent's command carries its hold's words; a start records its hold. Each type round-trips and reads none where written before.
- `seam-fakes`: the fake host scripts a scope and an end that leaves a process, and logs each hold and each end.
- `terminal-profiles`: herdr, Rex and the printed command start a program, an agent's and a run's, after its hold's words.

## Impact

- `crates/flume-seams`: `Host::hold` and `Host::end_hold` with `StartHold` and `HoldEnded` in `host.rs`; `AgentCommand.hold` in `agent.rs`; `HeldState.start_holds` with `HoldHeld` in `held.rs`.
- `crates/flume-core`: `start.rs` (the hold asked at each claim and given to the command, the run's among them); `terminals.rs` (`AgentOn::close` ends the hold); a new `holds.rs` (each start no longer live ended once); `settle.rs` and `tidy.rs` (where it runs).
- `crates/flume`: a new `host/hold.rs` (the scope and the mark); `host/process.rs` (a process's environment); `host/mod.rs` (`RealHost`'s hold, and `XDG_RUNTIME_DIR` among the login names); the herdr, Rex and printed terminal profiles.
- `crates/flume-fakes`: the fake host's hold.
- `crates/flume-conformance`: the engine's `agent_processes.rs`.
- `site/`: what an agent's end ends, and what a Linux host needs for a scope.
- Other tools: none changes. A Linux host keeps its scope through its own systemd; a host with none, macOS among them, ends an agent's processes by its mark.
