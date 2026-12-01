# Design

## Context

See proposal.md for why. The cloud's first-run page shows
`flume host attach --cloud <the page's address> <code>`. The page names
its own address because staging and each local stage are clouds of
their own. `a-host-has-no-runner` gives the command in its short form,
`flume host attach <code>`, and the console's longer form adds only the
address that the attachment records.

weir's main at `def4ff5` holds `weir-attach`. Its public parts that this
change uses:

- `Origin::of_address`, the cloud's origin from the address a person
  gives.
- `can_write_attachment`, `read_attachment` and `write_attachment`, for
  a `host.toml` at the path the caller gives. One file holds one
  account. A file that does not begin with `ATTACH_LINE` is a person's or
  a host configuration's, and weir never writes over it.
- `credential_store` and `credential_store_for(os)`. On macOS the store
  is the keychain through `/usr/bin/security`. Any other operating
  system is refused, naming it.
- `KeyName::of(path)`, `KeyStore::keep` and `KeyStore::read`: a key is
  kept under the name of its `host.toml`'s path. `key_of(path,
  attachment, store)` gives the key kept for a file, refused where none
  is kept or where it is another host's. `HostKey::make` makes a key and
  keeps it nowhere.
- `attach(words, address, code, key, machine, halt)`: one signed try of
  `POST <origin>/host/v1/attach` to the family's limit, whose answer is
  the `Attachment` to write. A refusal carries the cloud's check, such
  as `lapsed`, `taken` or `another-account`, and its words.
- `Words::new(word, scheme)`, the calls' first word and the header's
  scheme, which the caller gives.

The cloud's host-attachment spec, on boomdrive-cloud's main, answers 403
`another-account` for a key that the cloud holds under another account,
and 403 `taken` for a code that another key took; in both, the code is
still issued. So one key cannot attach to two accounts. An attach with
the key of the code's account, sent again, is answered as it was first,
and names the same host.

The cloud's calls of version 1 sign `boomdrive.v1 <call>` and send
`BoomdriveHost <statement>`. flume's binary has no module that calls the
cloud yet. `flume host` runs the resident and takes `--every`. The core's
`Answer` is the one form of every command's answer.

The claims that bind the files this change touches are flume's
repository-wide claims, as `boom query --path flume:<file>` gives them,
and the family's claims of a host's attachment. This design relies on:

- `a-host-has-no-runner`: the command, and what it does.
- `each-account-takes-its-work-from-the-control-plane-it-names`: a host
  serves several accounts at once, each through its own syncs.
- `flume-host-attach-writes-only-host-toml`,
  `a-hosts-attachment-is-host-toml-alone`,
  `each-key-of-host-toml-names-what-it-holds`: the files and the write.
- `an-enrollment-checks-the-host-before-it-sends-the-token`: the checks
  before the code is sent.
- `flume-host-attach-takes-json-and-exits-0-1-or-2`,
  `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`:
  the answer and the exits.
- `a-hosts-identity-is-a-key-pair-made-on-the-host`,
  `the-hosts-key-is-kept-only-in-the-hosts-credential-store`,
  `the-hosts-key-is-read-through-macos-own-security`,
  `a-hosts-key-is-kept-under-the-path-of-its-host-toml`: the keys, kept
  by weir. Its consequence reads: a machine that serves two accounts
  holds two attachments, each in its own `host.toml`, and so two keys and
  two hosts in the cloud.
- `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller`:
  the words, the paths and the machine's name.
- `a-tool-reaches-the-cloud-only-through-its-store-and-the-workers-calls`,
  `every-connection-of-a-host-dials-out`, `no-connection-comes-in-to-a-host`:
  one module calls the cloud, and only outward.
- `code-outside-a-profile-names-no-tool`,
  `a-profile-implements-its-seams-interface-and-nothing-of-the-core`: the
  core holds only the answer's form.
- `flumes-pages-and-help-speak-to-any-hosts-operator`: no help or output
  names the family's own words, and the help cites nothing.
- `flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue`,
  `nothing-detached`: the attach starts no process.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`,
  `a-tool-has-no-mode-that-only-its-tests-use`,
  `no-credential-in-the-repository`,
  `a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it`:
  the tests.
- `no-open-source-tool-needs-the-cloud`: a host that is not attached
  works as before.
- `each-part-is-a-moon-project`, `one-task-per-check`: the proof's task.

## Goals / Non-Goals

**Goals:**

- The console's command attaches a machine, the walk's second step.
- A machine attached to several accounts at once, each through a file
  and a key of its own, at paths that every tool of the host finds.
- Each refusal before the code is sent spends no code, and a refused
  attach leaves every key and every file as it was.

**Non-Goals:**

- `flume host` reading the accounts' `host.toml` files, its socket to
  the Host object, and the stores' syncs: later changes.
- Detaching a host from an account, and revoking its key.
- Keeping the key on Linux in an encrypted systemd credential. weir
  refuses any store but the macOS keychain, so the command is refused on
  Linux, naming the operating system.
- A change to the cloud or to weir.

## Decisions

### `attach` is a subcommand of `flume host`, outside the core

`Command::Host` takes an optional subcommand, `attach`, and keeps
`--every` for the resident. clap refuses `--every` with `attach`
(`args_conflicts_with_subcommands`), so `flume host attach --every 5s`
is a usage error that exits 2. `run_in` answers `flume host attach`
before it reaches `act`, as it answers `flume host`, `hook` and `relay`.
It builds no core and reads no place. `--json` stays the global option.
The command's help speaks to any host's operator and cites no claim and
no number; a comment beside it cites the claims by name.

Alternatives: a top-level `flume attach`. The console's command is
`flume host attach`, and the attach is the host's. An act of the core.
The attach holds no place, and the core would then reach the cloud.

### One `host.toml` for each account, under flume's configuration folder

Each account's attachment is
`$XDG_CONFIG_HOME/flume/accounts/<account id>/host.toml`, else under
`$HOME/.config/flume/accounts`, beside `config.toml`, found as
`config::config_file()` finds the configuration. flume writes each file,
and each tool of the host reads each one there through `weir-attach`.
The files lie with the tool whose command writes them
(`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).
Each account's key is named by its file's path
(`a-hosts-key-is-kept-under-the-path-of-its-host-toml`), so every tool
finds an account's key with nothing more than the path, and each account
has a key of its own, which the cloud needs, since it refuses a key that
another account holds. An account's id names its folder; an id that is
not one name of letters, digits, `-` and `_` is refused, after the cloud
attached the host, as a file that could not be written.

This design proposes the folder to Boom as a new version of the decision
`a-hosts-attachment-lies-in-flumes-configuration-folder`, for the whole
system, so that sluice and the other tools read the same files.

Alternatives: every account in one `host.toml`. weir's form holds one
account in a file, and names one key by the file's path, so one file for
several accounts needs a change to weir's form and to how it names a
key, and the family's one crate would hold two forms. A file for each
account directly in `flume/`, named `<account id>.toml`. Each file is
then no `host.toml`, and every claim that names `host.toml` changes. A
folder named by the host's id. The host's id is known before the call,
but a new key on the ask for an account would leave the account's
earlier file beside the new one, and the host would serve the account
twice.

### The checks, in their order, before the code is sent

1. The address: `Origin::of_address`. Nothing is sent for an attach that
   cannot go.
2. The files: each account's `host.toml`, by `can_write_attachment`, then
   `read_attachment`. A file that a person wrote is refused, naming it. A
   file of the attach's that does not read is refused with each of
   weir's refusals, since writing over it would lose a tool's own keys
   that weir cannot read. A file that reads gives its account, its
   cloud's origin and its tools' keys.
3. The folder: `accounts` is made where it is missing.
4. The store: the store, and `key_of` for each account of the address's
   cloud. A store that cannot read is refused. A file whose key the
   store gives back as none, or as another host's, has no key to try.
5. The machine's name, which is not empty.

Then the calls. The code's form is checked by `attach` before it sends.
A refusal names what failed, and holds no code and no byte of a key.

Alternatives: the store first, as weir's own order of the key and the
call reads. The store would be asked for an address that is no cloud's.

### The kept keys first, then a key made new

The attach sends the code with the key kept for each account of the
address's cloud, in the order of the accounts' ids. The cloud takes the
code with the key of the account it is for, and the host stays the same
host. It refuses each other account's key as `another-account`, and a
key that did not take a code another key took as `taken`; the code is
then still issued, so the attach sends the next key. Any other refusal,
or a call that does not reach the cloud, ends the attach. Where the
cloud takes no kept key, the attach sends a key made new, for an
account that the host is not attached to. With `--new-key`, it sends a
key made new at once. No key kept for an account of another cloud is
sent: that cloud does not hold it, and would take it as a host of its
own.

Alternatives: read the account from the code. The code's form is the
cloud's, and flume would hold to it. A new key for each attach. A host
that attaches again to its account would be a new host each time, and
the cloud would hold the earlier one.

### A key made new is kept only once the cloud takes it

Once the cloud takes a key, the module keeps it under the name of the
account's `host.toml`, where it is not the key kept there, and reads it
back. Only then does it write the file. A refused attach keeps no key,
so the key and the `host.toml` of each account stay as they were. Where
the store does not give the key back, the host is attached and no tool
could sign for it, so no file is written, and the refusal says the host
is attached and its key was not kept. Where the file cannot be written
after a key made new replaced the account's key, the earlier key goes
back, since the file that stays names its host. This design proposes a
new version of the decision
`flume-host-attach-makes-a-new-key-only-on-the-persons-ask`: a key made
new is sent for an account the host is not attached to, or on the ask,
and kept only once the cloud takes it.

Alternatives: keep a key made new before the call, as weir's
`key_for_attach` does. A refused attach with `--new-key` would leave the
account's `host.toml` naming a host whose key is gone, and every tool
would then fail on it. Keep the key under a name of its own until the
cloud takes it. The store would hold a key no file names.

### One module calls the cloud, behind one interface

`crates/flume/src/host/attach.rs` holds the attach. It is flume's one
caller of the cloud until a store's sync joins it
(`a-tool-reaches-the-cloud-only-through-its-store-and-the-workers-calls`).
The call goes through one interface in the module, `Cloud`, with one
method `attach(words, address, code, key, machine)` that answers
`Result<Attachment, CallError>`. `TheCloud` calls `weir_attach::attach`
with a `Halt` that is never set. The key's store is weir's own
interface, `KeyStore`. The command gives the module `TheCloud`, the
host's credential store, the folder of the accounts and the machine's
name. A unit test gives it a fake cloud, which records each call, holds
each key it took under its account and answers as told, and a store in
memory.

The cloud is no seam of flume's. A seam is a tool that a repository's
`[profiles]` table binds, one of several that the core reaches through
one interface. The host has one cloud and one protocol, and the core
does not reach it. The module lies in the binary's host edge, beside the
host's other real facts. The core holds only the answer's form, and
names no cloud and no tool (`code-outside-a-profile-names-no-tool`).

Alternatives: a seam in `flume-seams`, with a fake in `flume-fakes` and
scenarios in the conformance suite. That holds one implementation to a
contract that nothing else implements. Calling `weir_attach::attach`
straight from the command. The logic could then be proven only over the
network.

### The words, and the machine's name

The module holds `WORD = "boomdrive"` and `SCHEME = "BoomdriveHost"`,
the words of host calls version 1 as the cloud's calls name them, and
makes `Words` from them. Each tool passes them as the fixed words of host
calls version 1. They are in no help and no output. The machine's name
is the host's name from nix's `unistd::gethostname`, as telemetry gives
`host.name`, so a name of any length reads whole. The one function lies
in the host module, and both call it.

Alternatives: macOS's computer name by `scutil --get ComputerName`. It
runs a process for each attach, on macOS alone. A `--machine` option.
The console's command has none.

### The write keeps that account's tools' keys

Once the cloud takes the key and the key is kept, the module sets the
answer's `tools` to the `tools` that the account's earlier file held,
and none where it held none, and writes it with `write_attachment`,
whole and in one move. No key of another account's file is copied.
Where the write fails, the host is attached in the cloud, and the code
is spent. The refusal says so: the host is attached to the account, its
`host.toml` was not written, and the person takes a new code and
attaches again once the folder takes the file.

### The answer `attached`, and the refusals

`flume_core::Answer` gains `Attached { host, account, cloud, drives,
file }`. Each drive is `{ id, name }`, and its name is left out where the
cloud gave none. Its JSON is
`{"attached":{"host":"hst-…","account":"acct-1","cloud":"https://…","drives":[{"id":"…","name":"atlas"}],"file":"/…/flume/accounts/acct-1/host.toml"}}`.
A refusal is `Answer::refused(words)`, `{"refused":{"refusal":{"reason":"…"}}}`.
`Answer::exit` gives 0 and 1, and clap gives 2 for a usage error
(`flume-host-attach-takes-json-and-exits-0-1-or-2`). For a person,
`print::person` gives the host, the account and the cloud on one line,
one line for each drive, and the file.

A refusal of the cloud's is given with the cloud's words. Where weir's
words of a failed call name a part of how the cloud is served, the
module gives them in its own: a call that did not reach the cloud, and
an answer that flume does not read.

Alternatives: the answer as JSON of the module's own. Every command
answers in the one form.

### One try for each key, then the answer

The attach makes one try with each key, to the family's limit, and
answers. A person runs the command and reads its answer, and the code
lapses in minutes. So the command does not try again on a backoff. The
claim `an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff`
binds a tool's standing reach of the cloud, its sync and its socket. A
person's command that answers at once is not such a reach.

### The tests

The module's unit tests run through the fake cloud, a store in memory
and scratch folders. They prove every check, the write, the second
account, the keys, the words and each refusal. The core's tests prove
the answer's JSON, and `print`'s tests its form for a person. The host
module's test proves the machine's name against `hostname`. `commands`'
unit tests prove the usage errors through `commands::run`, in the test's
process.

One test of `tests/commands.rs` runs the built binary. It attaches with
`XDG_CONFIG_HOME` in a scratch folder whose
`flume/accounts/acct-1/host.toml` a person wrote, and a listener held on
a port of the loopback. The binary must refuse, name the file, exit 1
and make no connection. That proves the command's words, its paths and
its answer through the binary. It stops before the store.

This departs from `logic-is-tested-as-units-and-few-tests-run-the-binary`,
which runs each command's main path through the binary. The main path
keeps a key in the host's credential store. On macOS that is the
keychain of the person who runs the gate, and on Linux the command is
refused. No flag or variable of the binary chooses another store
(`a-tool-has-no-mode-that-only-its-tests-use`). So the main path is
proven in two parts: by the unit tests through the fake cloud, and
against a running cloud by `flume:cloud`, which calls the same function
that the command calls, with a store in memory.

### The proof against a running cloud

`crates/flume/tests/cloud.rs` proves the attach as weir's own proof
proves the crate. It takes the origin of a running cloud from
`FLUME_CLOUD_ORIGIN`, and fails naming the variable where it is unset.
The person or the gate that runs it starts that cloud, and no file of
flume's names how.

The test makes a drive, `atlas`, and takes an attach code as the cloud's
stand-in member, by `POST /api/account/drives` and
`POST /api/account/attach-codes` from the cloud's origin. It then
attaches a scratch host through the module's function, with
`TheCloud`, a store in memory and the machine `studio`, and prints the
answer's JSON. It asserts that the answer is `attached` and names
`atlas`, that `GET /api/account` as the member names the host, and that
weir's `sync_token` gives the key kept for the account's `host.toml` a
token for `test_<drive>`, as weir's own proof asks. The cloud speaks the
`test` store alone until it pins flume's store's schema, so the proof
asks for the `test` store.

`flume:cloud` runs `cargo test -p flume --test cloud -- --ignored
--nocapture`, in no layer, never cached and never run in CI, with a
comment above it that says why: it runs only where a cloud is running.
It builds in `target/cloud`, a folder of its own (`root:targets`).

New libraries:

- `weir-attach`, at weir's `def4ff5`: the family's one crate for the
  attachment, the key and the signed calls (`a-host-has-no-runner`).
- `weir-bounded`, at the same revision: the `Halt` that `attach` takes.
- `nix` 0.31, already in the lock, with its `hostname` feature: the
  machine's name.
- `ureq` 3, as a dev-dependency at the lock's version: the test's calls
  to the stand-in member's routes, as weir's own proof makes them.
- `uuid` 1, as a dev-dependency with its `v4` feature: a message's id
  for each of those calls.

### weir's crates move together to `def4ff5`

Each of weir's git crates moves to weir's main at `def4ff5`, which holds
`weir-attach` and `weir-schema`. The crates move together, as the
workspace's comment on them says, and `nix/packages/git-crates.nix`
takes each crate's new revision and hash in the same commit.
`weir-attach` and `weir-bounded` join `[workspace.dependencies]` and
`crates/flume`'s dependencies.

## Risks / Trade-offs

- [An attach for a second account sends the first account's key, which
  the cloud refuses.] → The code is still issued, and the cloud learns
  nothing it does not hold: it holds that key under the first account.
- [A host whose account's `host.toml` was lost attaches again as a new
  host of that account.] → The key kept under the file's path is found
  only by the path, and the path is named by an account the attach
  learns only from the cloud's answer. The cloud keeps the earlier
  host's record.
- [Two clouds with one account's id.] → The second cloud's attach is
  refused as a file that could not be written, naming the account that
  the folder holds, and the first account's file and key stay.
- [The code is on the command line, so the shell's history holds it.] →
  It lapses in minutes and is spent once. The console's command gives it
  so. No answer, refusal or line of flume's holds it.
- [`flume:cloud` needs a running cloud and runs by hand.] → It is the
  task that proves the walk's second step, and the verify stage runs it
  where a cloud is running.

## Migration Plan

Nothing migrates. A host with no attachment works as before. Rollback
is a revert: no host is attached before this lands.
