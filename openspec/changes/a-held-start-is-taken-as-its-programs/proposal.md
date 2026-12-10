# Proposal

## Why

From flume 0.51.0, on chuck-herdr-alpha (Linux, with a systemd user scope), no stage agent started under herdr was taken as its stage's. Each start ended "never begun, its agent began under another program", and two fixes of switchboard-kit each used three starts that way on 2026-12-10. deneb, which has no scope, started agents fine.

The SessionStart hook compares the program its parent runs with the program the start's record names, found on the agent's `PATH` (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`). herdr leads that `PATH` with a folder of the start's own that links the kind's name, `claude`, to the program. Since a start is held in its scope, herdr links the kind's name to the hold's program, `systemd-run`, so its pane's shell runs the hold first. The agent inherits that `PATH`, so the hook found `systemd-run` as the program and compared it with Claude Code's `.claude-wrapped`. Each held start was read as under another program. Rex puts the hold's words before its kind's link and never changes what the link names, so only herdr was wrong.

The start's program was not the fleet's `claude` shim. The box's accounts lead `PATH` with claude-code's own folder, so `claude` is the nix wrapper whose program the hook counts. Under 0.48.0 the link led to that wrapper.

## What Changes

- **The agent's `PATH` names its program under a hold.** Where an agent's command carries hold words, the herdr profile links the kind's name in a second folder of the start's own, `hold`, to the hold's program, and leads the pane's `PATH` with that folder. The start's `bin` folder links the kind's name to the program, or to flume's launcher where the command carries its words, as for a start with no hold. herdr's agent start passes the hold's other words, then `/usr/bin/env` with `PATH` set to the start's `bin` and then the command's `PATH`, then the kind's link in `bin` by its absolute path, then the words that follow the kind's name in a start with no hold. So the program runs in its hold, under the `PATH` that a start with no hold gives it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `terminal-profiles`: herdr starts a program in its hold through a folder of the hold's own, and runs it under the `PATH` of a start with no hold, whose folder links the kind's name to the program.

## Impact

- `crates/flume/src/profiles/terminal/herdr/mod.rs`: the open's links, the pane's `PATH` and the agent start's words.
- `crates/flume/tests/profiles/tools/terminal_herdr.rs`: `herdr_starts_a_program_in_its_hold` reads the program's `PATH`.
- No seam, no core and no other profile changes. Rex and the printed command already leave the kind's name naming the program.
