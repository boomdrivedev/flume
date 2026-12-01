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
  code, each account's attachment file, the folder that holds them, the
  host's credential store and the machine's name. Only then does it send
  the code (an-enrollment-checks-the-host-before-it-sends-the-token). It
  attaches the host to the code's account with a key of the host's,
  writes that account's `host.toml`, and exits. It starts nothing, and
  builds no core.
- **A host serves several accounts at once.** Each account has a
  `host.toml` and a key of its own, since the cloud refuses a key that
  another account holds
  (each-account-takes-its-work-from-the-control-plane-it-names). An
  attach sends the key kept for each account of that cloud, and the
  cloud takes the one of the code's account; where it takes none, a key
  made new attaches the host to a new account, beside each account it is
  attached to.
- **Each account's `host.toml` lies in flume's configuration folder.**
  The file is `$XDG_CONFIG_HOME/flume/accounts/<account id>/host.toml`,
  else under `~/.config/flume/accounts`. flume writes each file, and each
  tool of the host reads each one there through `weir-attach`. The
  command writes no other file, and copies nothing from one account's
  file to another's (flume-host-attach-writes-only-host-toml).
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
- **A key made new is kept only once the cloud takes it.** A key is made
  new for an account the host is not attached to, or with `--new-key` in
  place of the one kept for the code's account. A refused attach leaves
  every key and every `host.toml` as they were.
- **weir's crates move together to the revision that holds
  `weir-attach`.** Cargo, the lock and the flake's hashes of weir's git
  crates move to weir's main at `def4ff5`.
- **An attach is proven against a running cloud.** A task with no layer
  takes a running cloud's origin from `FLUME_CLOUD_ORIGIN`, takes a drive
  and a code as the cloud's stand-in member, and attaches a scratch host
  with them, as weir's own proof proves the crate. The person or the
  gate that runs it starts the cloud, and flume names nothing of how.

## Capabilities

### New Capabilities

- `host-attachment`: the host's attachments to the accounts of a cloud.
  The command `flume host attach`, the checks before it sends the code,
  where each account's `host.toml` lies and what the command writes
  there, the keys, its answer and exits, and its proof against a running
  cloud.

### Modified Capabilities

- `the-gate`: "Each task that builds a binary builds it in its own
  folder" names the cloud proof's task among those that build in a
  folder of their own.

## Impact

- `crates/flume/src/commands/mod.rs`: `flume host` takes the subcommand
  `attach`. `flume host --every` runs the resident as before.
- `crates/flume/src/host/attach.rs`: new. The attach, its checks and its
  words, and the folder of the accounts' `host.toml` files.
- `crates/flume/src/host/mod.rs`: the machine's name, through nix.
- `crates/flume/src/commands/print.rs`: the attach's answer for a person.
- `crates/flume-core/src/answer.rs`: the answer `attached`.
- `crates/flume/tests/cloud.rs`: new. The proof against a running cloud,
  run by `flume:cloud`.
- `crates/flume/moon.yml`: the task `cloud`.
- `Cargo.toml`, `Cargo.lock`, `crates/flume/Cargo.toml`,
  `nix/packages/git-crates.nix`: `weir-attach` and `weir-bounded`, and
  weir's crates at `def4ff5`, and `nix`'s `hostname` feature.
  `weir-attach` brings `ureq`, `ed25519-dalek` and their crates with it,
  and the proof takes `uuid`.
- `site/src/content/docs/reference/commands.md` and
  `site/src/content/docs/reference/state.md`: the command and the files.
- The cloud and weir do not change. The flume of a host that is not
  attached works as it does today (no-open-source-tool-needs-the-cloud).
