# flume host attach attaches the host

## Why

A host has no runner: `flume host attach` attaches the host, each tool
syncs its own store, and `flume host` holds the host's socket
(a-host-has-no-runner). The cloud's first-run page already shows the
command, `flume host attach --cloud <the page's address> <code>`, with a
code that lapses in minutes. weir's crate `weir-attach` keeps the host's
attachment, makes and keeps its key, and makes the attach call that the
key signs. flume has no such command yet, so the walk's second step
stops at the page: a person copies the command, and no machine runs it.

## What Changes

- **`flume host attach --cloud <address> <code>`.** A subcommand of
  `flume host`. It checks the host first: the cloud's address and the
  code, the attachment file, the folder that holds it, the host's
  credential store and the machine's name. Only then does it send the
  code (an-enrollment-checks-the-host-before-it-sends-the-token). It
  makes or reads the host's key through `weir-attach`, attaches the host
  with the code, writes `host.toml`, and exits. It starts nothing, and
  builds no core.
- **`host.toml` lies in flume's configuration folder.** The file is
  `$XDG_CONFIG_HOME/flume/host.toml`, else `~/.config/flume/host.toml`.
  flume writes it, and each tool of the host reads it there through
  `weir-attach`. The command writes no other file
  (flume-host-attach-writes-only-host-toml).
- **It passes the words of host calls version 1.** `weir-attach` takes the
  statement's first word and the header's scheme from its caller
  (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
  flume passes `boomdrive` and `BoomdriveHost`, as the cloud's calls name
  them, from the one module of flume that calls the cloud.
- **It answers in the one form.** The answer `attached` names the host,
  its account, the cloud's origin, the account's drives and the file
  written. A refusal is the answer `refused`. It exits 0 when it attached
  the host, 1 when it was refused, and 2 for a usage error
  (flume-host-attach-takes-json-and-exits-0-1-or-2).
- **A new key only on the person's ask.** `--new-key` makes a new key in
  place of the one kept, as the cloud's words ask where the kept key is
  another account's host's.
- **weir's crates move together to the revision that holds
  `weir-attach`.** Cargo, the lock and the flake's hashes of weir's git
  crates move to weir's main at `def4ff5`.
- **An attach is proven against the cloud's local stage.** A task with
  no layer serves the cloud's Worker from a checkout of the cloud, takes
  a drive and a code as the stage's stand-in member, and attaches a
  scratch host with them, as weir's `attach:cloud` proves the crate.

## Capabilities

### New Capabilities

- `host-attachment`: the host's attachment to a cloud. The command
  `flume host attach`, the checks before it sends the code, where
  `host.toml` lies and what the command writes there, the key, its
  answer and exits, and its proof against the cloud's local stage.

### Modified Capabilities

- `the-gate`: "Each task that builds a binary builds it in its own
  folder" names the cloud proof's task among those that build in a
  folder of their own.

## Impact

- `crates/flume/src/commands/mod.rs`: `flume host` takes the subcommand
  `attach`. `flume host --every` runs the resident as before.
- `crates/flume/src/host/attach.rs`: new. The attach, its checks and its
  words, and the path of `host.toml`.
- `crates/flume/src/commands/print.rs`: the attach's answer for a person.
- `crates/flume-core/src/answer.rs`: the answer `attached`.
- `crates/flume/tests/cloud.rs` and `crates/flume/cloud.sh`: new. The
  proof against the cloud's local stage, run by `flume:cloud`.
- `crates/flume/moon.yml`: the task `cloud`.
- `Cargo.toml`, `Cargo.lock`, `crates/flume/Cargo.toml`,
  `nix/packages/git-crates.nix`: `weir-attach` and `weir-bounded`, and
  weir's crates at `def4ff5`. `weir-attach` brings `ureq`,
  `ed25519-dalek` and their crates with it.
- `site/src/content/docs/reference/commands.md` and
  `site/src/content/docs/reference/state.md`: the command and the file.
- The cloud and weir do not change. The flume of a host that is not
  attached works as it does today (no-open-source-tool-needs-the-cloud).
