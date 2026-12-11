# Design

## Context

The herdr profile gives each start a shell of its own, `herdr/<digest>/shell` in the place's folder. That shell sets flume's `PATH` and runs the login shell with no startup file (`the-pane-shell-sets-flumes-path-itself-whatever-shell-runs-it`, `a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path`). The pane's `SHELL` names it. Because that shell reads no startup file, its first output is its prompt, and the profile runs `agent start` or `pane run` once the pane shows any output.

herdr 0.9.5 runs the pane's `SHELL` only in its login mode (`src/pane.rs`, `pane_shell_command_builder_for_target`). In its non-login mode, it runs `[terminal] default_shell`, else its server's own `SHELL`, and the pane's `SHELL` is only a variable. `"auto"`, herdr's default, is login mode on macOS alone. herdr reads the mode from one file, which the research names. Nothing herdr reports tells a menu that reads a key from a shell that reads a command line, and herdr's `pane` and `agent` commands only ever type into the shell.

The terminal seam is unchanged. Only the herdr profile reaches herdr.

## Decisions

### 1. The pane shell marks its start, and the profile reads the mark

flume's pane shell writes `shell.ran`, an empty file in the start's own folder, before it runs anything. `write_pane_shell` removes any mark left from before. The shell's first output can only come after the mark, since the same process writes the mark and then execs the shell. So once the pane shows its first output, the mark says whether flume's pane shell ran there. It needs no call to herdr and no second reading.

The mark holds where a shell of the host's runs flume's pane shell in its place, as a login shell that runs the pane's `SHELL` does. There, flume's pane shell still sets `PATH` and reads no startup file (`the-pane-shell-sets-flumes-path-itself-whatever-shell-runs-it`).

Paths not taken:

- **The shell's arguments as herdr reports them.** The pane shell runs zsh as `--emulate sh -i`, bash as `--noprofile --norc` and anything else as `/bin/sh -i`. A wrapper that execs another shell, as the tools layer's held shell does, changes the program's path, and a shell of the host's run as `/bin/sh -i` reads the same.
- **A title or a line that the pane shell prints.** herdr keeps the terminal's title, but the shell and the program may set it again, and a printed line stays on the person's screen.

### 2. A pane with no mark is closed and refused, nothing typed

Where the mark is missing once the pane shows its first output, the open and the run close the pane and refuse, before `agent start` or `pane run`. The words name what herdr ran, from `pane process-info` where herdr gives it, and herdr's `[terminal] shell_mode = "login"`, citing `a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path`. Such a shell may ask a question of its own as it starts. flume answers none of it (`flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`).

The core reads a refused open as the stage never begun, at once, with the words among the place's failures. A refused run fails the run with the words. Neither is a change to the core.

The path not taken: waiting for the shell's prompt. No reading tells a prompt from a question, so any wait would type into the question once it ended.

### 3. Every test that runs a herdr server gives it login mode

A host under the set has herdr's login mode. The tools layer's own servers run under the set's herdr configuration, `[terminal] shell_mode = "login"`, by `HERDR_CONFIG_PATH`. The walkthroughs' herdr home holds the same file as `config/herdr/config.toml`. On macOS nothing changes, since `"auto"` there is login mode. On Linux, those servers ran their own `SHELL` until now, and would be refused.

`the_pane_keeps_flumes_path_under_herdrs_default_and_login_shell_modes` keeps herdr's default mode, under a login shell that runs the pane's own `SHELL`. That shell runs flume's pane shell, so the mark holds and the start opens.

## Risks

- **A shell that runs flume's pane shell only after it has printed something.** The profile reads the mark at the first output, before the pane shell runs, and refuses. No host flume runs on starts its panes so, and the refusal names the setting that avoids it.
- **A host whose herdr has no login mode.** Every start there is refused until its herdr configuration gives that mode. Before this change, such a start typed into a shell flume did not know, and on the boot's box it stalled.
