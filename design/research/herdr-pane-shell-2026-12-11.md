# Which shell herdr 0.9.5 runs in a pane, and why the boot's agent never started

Read on deneb on 2026-12-11, from herdr's source at its tag v0.9.5, the
boot's log (boomdrive's run 48475193864, job `boot (aarch64-linux)`) and
boomdrive's main at 563431aa. Nothing was installed or changed.

## What herdr runs in a new pane

`pane split`, `tab create` and `workspace create` always start a shell.
None of them takes a command. Which shell depends on herdr's
`[terminal] shell_mode` (`src/pane.rs`, `pane_shell_command_builder_for_target`):

| Mode | When | The pane's process |
|---|---|---|
| login | `shell_mode = "login"`, or `"auto"` (herdr's default) on macOS | the program the pane's own `SHELL` names, which `--env SHELL=…` sets: flume's pane shell |
| non-login | `shell_mode = "non_login"`, or `"auto"` on Linux | `[terminal] default_shell`, else the **server's** `SHELL`. The pane's `--env SHELL=…` is only a variable |

In login mode, herdr builds portable-pty's default program, and
portable-pty reads `SHELL` from the command's environment. The pane's
`--env` is applied after herdr's own `SHELL`, so the pane's value wins.
In non-login mode, herdr runs the shell it chose directly.

## Where herdr reads `shell_mode`

herdr 0.9.5 reads one configuration file and nothing else
(`src/config/io.rs`, `config_path` and `config_dir`; the configuration
page of herdr's docs, "Set how Herdr starts newly created interactive
pane shells"):

- the file `HERDR_CONFIG_PATH` names, else
- `$XDG_CONFIG_HOME/herdr/config.toml`, else
- `~/.config/herdr/config.toml`.

It has no system-wide file, no include, and no variable for
`shell_mode`. A server reads the file when it starts and again on
`herdr server reload-config`. A file it cannot read or parse gives
herdr's defaults, `"auto"` among them. So a host that writes no file of
its own gets login mode only from a file at one of those paths.

## What herdr types

- `agent start` checks only that the pane's foreground is a bare shell.
  Then it types the kind's name and arguments into it. Its help says
  "The pane must be at its interactive shell prompt": knowing that is
  the caller's job.
- `pane run` is `send-input` with the text and Enter.
- Nothing that herdr reports tells a shell that reads a command line
  from a menu that reads a key: not `pane read`, `pane wait-output`,
  `pane process-info` or `pane get`. During zsh's new-user menu, the
  foreground is the shell itself, reading the terminal.

## What happened on the boot's box

- flume host runs as alice's systemd user service, so its `SHELL`, and
  the `SHELL` of the herdr server it starts, is alice's zsh.
- Neither boomdrive's set nor flume's Nix module writes herdr's
  configuration. So herdr runs in `"auto"` mode, which is non-login on
  Linux.
- So the pane ran alice's zsh in zsh's own mode, not flume's pane shell
  (`zsh --emulate sh -i`). alice has no startup files, so zsh loaded
  `zsh/newuser` and showed its menu.
- flume read the menu, the pane's first output, as its own shell's
  prompt and ran `agent start`. The menu took `c`, and zsh ran `laude`.
- The screen ends with NixOS's `suse` prompt,
  `alice@box:~/…/boot--first/ >`. That prompt comes from `/etc/zshrc`,
  which flume's pane shell never reads.

## What follows for flume

- flume's start holds only where herdr runs flume's pane shell. That
  shell reads no startup file, so its first output is its prompt. herdr
  runs it only in login mode.
- The accepted decision
  `a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path`
  says the set's herdr configuration sets `shell_mode = "login"` on
  every host. Nothing in boomdrive's main or flume's tree writes it.
- flume's tools tests pass in herdr's default mode on Linux because the
  test server's `SHELL` is a script that runs the pane's own `SHELL`. A
  real login shell does not.
- Through herdr's `pane` and `agent` commands alone, flume cannot tell
  when a shell of the host's reads a command line. It also cannot start
  an agent there without typing into that shell.

## The other terminals

Read in flume's tree at the same day's main.

- **Rex** (`crates/flume/src/profiles/terminal/rex/mod.rs`): a block
  runs a script of the start's own, with no shell and not as a login. The
  script execs the program under `/usr/bin/env -i`. No shell of the
  host's runs, and nothing is typed to start the program, so a
  first-start prompt cannot take a key.
- **The printed command** (`crates/flume/src/profiles/terminal/printed/mod.rs`):
  it prints the line for a person to run, and types nothing.

So only the herdr profile types a start into a shell, and only it has
this fault.
