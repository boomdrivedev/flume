# Proposal

## Why

Each release's boot of a NixOS box has failed since boomdrive v0.47.0 (`the-boot-starts-a-place-before-a-set-reaches-a-box`). Its place's agent never started, and the boot waited 30 minutes for a stage that had already stalled. The research at `design/research/herdr-pane-shell-2026-12-11.md` found the cause.

The herdr profile starts an agent once the pane shows its first output. It reads that output as the prompt of flume's pane shell, which reads no startup file. herdr 0.9.5 runs flume's pane shell only in its login mode, as the pane's `SHELL` names it. In its non-login mode, the default on Linux, herdr runs its server's own `SHELL`: on the box, the member's zsh with no startup files of her own. That zsh showed its new-user menu. The menu took the first key of herdr's typed line, and zsh ran what was left as a command.

flume cannot tell, from what herdr reports, a menu that reads a key from a shell that reads a command line. A key typed into such a menu answers a question for the member, which flume never does (`flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`). The accepted decision `a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path` already says that herdr runs flume's pane shell only in login mode, which the set's herdr configuration gives. boomdrive-design ruled on 2026-12-11 that flume refuses, typing nothing, a start where herdr ran another shell, and names that setting. The set's half, giving herdr login mode where it installs herdr, is boomdrive's.

## What Changes

- **flume's pane shell marks its start.** Before it runs the shell, the pane shell writes a mark in the start's own folder.
- **A pane with no mark is refused.** Once the pane shows its first output, the open and the run read the mark. Where there is none, herdr ran a shell of its own choosing. The profile closes the pane and refuses, typing nothing, in words that name what herdr ran and herdr's `[terminal] shell_mode = "login"`. The core reads the refusal as it reads any refused open: the stage ends never begun at once, with the words among the place's failures.
- **A start under login mode is unchanged.** There herdr runs flume's pane shell, which marks its start.
- **The tests run herdr in login mode on every host,** as the set gives it: the tools layer's own servers and the walkthroughs' herdr home.

## Capabilities

### New Capabilities

### Modified Capabilities

- `terminal-profiles`: herdr types only into flume's pane shell, and refuses an open or a run in a pane where herdr ran a shell of its own choosing.

## Impact

- `crates/flume/src/profiles/terminal/herdr/mod.rs`: the pane shell's mark, and the open's and the run's reading of it.
- `crates/flume/tests/profiles/tools/terminal_herdr.rs`: a test of a server whose own shell asks a question as it starts, in each of herdr's modes; the test servers run in herdr's login mode.
- `crates/flume/tests/profiles/tools/walk.rs`: a walkthrough's herdr home holds the set's herdr configuration.
- No seam and no core change. Rex starts its block's program with no shell, and the printed command types nothing, so neither changes.
