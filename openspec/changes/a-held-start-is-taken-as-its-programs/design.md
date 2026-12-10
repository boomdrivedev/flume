# Design

## Context

A terminal starts an agent program by the name of its kind, and herdr types that name into the pane's shell. herdr leads the pane's `PATH` with the folder `herdr/<digest>/bin` of the start's own, where the kind's name links to the program. The agent inherits that `PATH`. The SessionStart hook finds the program that the start's record names on its own `PATH`, counts the files that the program's nix wrappers run in its place (`a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name`), and compares them with the program its parent runs (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`). So the hook relies on the kind's link naming the program.

From flume 0.51.0 a start on a host with a scope is held in a systemd user scope (`every-process-of-a-stages-agent-ends-with-the-agent`). herdr linked the kind's name to the hold's program, so the shell runs `systemd-run` first. The agent then found `systemd-run` as `claude` on its `PATH`. On chuck-herdr-alpha, `/proc/<pid>/environ` of a 0.48.0 agent leads `PATH` with the Linux wrapper's own folders, then `herdr/<digest>/bin`, whose `claude` led to the claude-code wrapper. Each 0.51.0 start's link there led to `/run/current-system/sw/bin/systemd-run`, and each start's record said that the program differed.

## Decisions

### 1. herdr keeps the agent's link and gives the shell another

The start's `bin` folder links the kind's name to the program, or to flume's launcher where the command carries its words, whether or not the start is held. Where the command carries hold words, a second folder of the start's own, `hold`, links the kind's name to the hold's program, and the pane's `PATH` is `hold`, then `bin`, then the command's `PATH`. herdr's agent start passes:

1. the hold's words after its program;
2. `/usr/bin/env` and `PATH=<bin>:<the command's PATH>`;
3. the absolute path of the kind's link in `bin`;
4. the words that follow the kind's name in a start with no hold: the launcher's words after its program and the program's absolute path where the command carries the launcher's words, then the command's arguments.

So the hold's program runs first in the pane's process, `env` sets the agent's `PATH` and execs the link, and the link runs the program, or the launcher, which execs it. The agent's `PATH` is a start's with no hold, and its kind's name names its program. Rex already runs `/usr/bin/env` before its hold's words, and every host flume runs on has it.

The path not taken: the hook could find the program on its `PATH` with the folders under the place's own folder left out. That leaves `claude` naming `systemd-run` for each command that the agent runs, such as `claude -p`. It also keeps herdr apart from Rex, whose kind's link always names the program.

### 2. The test reads the program's `PATH`

The tools test `herdr_starts_a_program_in_its_hold` opens the stand-in through a scratch hold under the pinned herdr. It checks that the first `amp` on the `PATH` that the stand-in kept is the program, and that the program still runs in the hold's process. Before this change the first `amp` led to the hold, so the test fails there. The macOS host has no scope, and the scratch hold stands in for `systemd-run`, so the test runs on every host.

## Risks

- A `PATH` that holds a word the shell would read is passed through herdr's agent start, which quotes each word that it types, as it does for the standing prompt's words.
