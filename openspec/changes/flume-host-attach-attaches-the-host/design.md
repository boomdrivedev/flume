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
  `host.toml` at the path the caller gives. A file that does not begin
  with `ATTACH_LINE` is a person's or a host configuration's, and weir
  never writes over it.
- `credential_store` and `credential_store_for(os)`. On macOS the store
  is the keychain through `/usr/bin/security`. Any other operating
  system is refused, naming it.
- `key_for_attach(path, store, new)`: the key that the store keeps under
  the name of `host.toml`'s path, or a new one made and kept. It reads
  the key back, and refuses where the store gives another key or none.
- `attach(words, address, code, key, machine, halt)`: one signed try of
  `POST <origin>/host/v1/attach` to the family's limit, whose answer is
  the `Attachment` to write. A refusal carries the Worker's check, such
  as `lapsed` or `another-account`, and its words.
- `Words::new(word, scheme)`, the calls' first word and the header's
  scheme, which the caller gives.

The cloud's calls of version 1 sign `boomdrive.v1 <call>` and send
`BoomdriveHost <statement>`. flume's binary has no module that calls the
cloud yet. `flume host` runs the resident and takes `--every`. The core's
`Answer` is the one form of every command's answer.

The claims that bind the files this change touches are flume's
repository-wide claims, as `boom query --path flume:<file>` gives them,
and the family's claims of a host's attachment. This design relies on:

- `a-host-has-no-runner`: the command, and what it does.
- `flume-host-attach-writes-only-host-toml`,
  `a-hosts-attachment-is-host-toml-alone`,
  `each-key-of-host-toml-names-what-it-holds`: the file (decisions 2, 6).
- `an-enrollment-checks-the-host-before-it-sends-the-token`: the checks
  before the code is sent (decision 3).
- `flume-host-attach-takes-json-and-exits-0-1-or-2`,
  `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`:
  the answer and the exits (decision 7).
- `a-hosts-identity-is-a-key-pair-made-on-the-host`,
  `the-hosts-key-is-kept-only-in-the-hosts-credential-store`,
  `the-hosts-key-is-read-through-macos-own-security`,
  `a-hosts-key-is-kept-under-the-path-of-its-host-toml`: the key, kept
  by weir (decision 8).
- `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller`:
  the words, the path and the machine's name (decisions 2, 5, 6).
- `a-tool-reaches-the-cloud-only-through-its-store-and-the-workers-calls`,
  `every-connection-of-a-host-dials-out`, `no-connection-comes-in-to-a-host`:
  one module calls the cloud, and only outward (decision 4).
- `code-outside-a-profile-names-no-tool`,
  `a-profile-implements-its-seams-interface-and-nothing-of-the-core`: the
  core holds only the answer's form (decisions 1, 4).
- `flumes-pages-and-help-speak-to-any-hosts-operator`: no help or output
  names the family's own words (decisions 2, 5).
- `flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue`,
  `nothing-detached`: the attach starts no process.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`,
  `a-tool-has-no-mode-that-only-its-tests-use`,
  `no-credential-in-the-repository`,
  `a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it`:
  the tests (decision 10).
- `no-open-source-tool-needs-the-cloud`: a host that is not attached
  works as before.
- `each-part-is-a-moon-project`, `one-task-per-check`: the proof's task
  (decision 11).

## Goals / Non-Goals

**Goals:**

- The console's command attaches a machine, the walk's second step.
- One file, at one path, that every tool of the host reads.
- Each refusal before the code is sent spends no code.

**Non-Goals:**

- `flume host` reading `host.toml`, its socket to the Host object, and
  the stores' syncs: F3, W3 and F4.
- A machine attached to two accounts at once
  (`each-account-takes-its-work-from-the-control-plane-it-names`). One
  `host.toml` holds one account. A second account needs a file and a key
  of its own, at a path that a later change names. No step of wave 1
  needs it.
- Detaching a host, and revoking its key.
- Keeping the key on Linux in an encrypted systemd credential. weir
  refuses any store but the macOS keychain, so the command is refused on
  Linux, naming the operating system.
- A change to the cloud or to weir.

## Decisions

### 1. `attach` is a subcommand of `flume host`, outside the core

`Command::Host` takes an optional subcommand, `attach`, and keeps
`--every` for the resident. clap refuses `--every` with `attach`
(`args_conflicts_with_subcommands`), so `flume host attach --every 5s`
is a usage error that exits 2. `run_in` answers `flume host attach`
before it reaches `act`, as it answers `flume host`, `hook` and `relay`.
It builds no core and reads no place. `--json` stays the global option.

Alternatives: a top-level `flume attach`. The console's command is
`flume host attach`, and the attach is the host's. An act of the core.
The attach holds no place, and the core would then reach the cloud.

### 2. `host.toml` lies in flume's configuration folder

The file is `$XDG_CONFIG_HOME/flume/host.toml`, else
`$HOME/.config/flume/host.toml`, beside `config.toml`, found as
`config::config_file()` finds the configuration. flume writes it, and
each tool of the host reads it there through `weir-attach`. `host.toml`
is the attach's file, so it lies with the tool whose command writes it
(`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).
The key is named by this path (`a-hosts-key-is-kept-under-the-path-of-its-host-toml`),
so every tool finds the key with nothing more than the path. This design
proposes the path to Boom as the decision
`a-hosts-attachment-lies-in-flumes-configuration-folder`, for the whole
system, so that sluice and the other tools read the same file.

Alternatives: `$XDG_CONFIG_HOME/boomdrive/host.toml`, the folder of the
runner's configuration. The runner goes, and the answer, which names the
file, would name the family's word to any host's operator
(`flumes-pages-and-help-speak-to-any-hosts-operator`). A key of flume's
configuration that names the path. Each tool would then read flume's
configuration first, and a host could hold two attachments that its tools
read apart. A file for each account. One account is enough for wave 1,
and its path is a later change's.

### 3. The checks, in their order, before the code is sent

1. The address: `Origin::of_address`. No key is kept for an attach that
   cannot go.
2. The file: `can_write_attachment`, then `read_attachment`. A file that
   a person wrote is refused, naming it. A file of the attach's that does
   not read is refused with each of weir's refusals, since writing over
   it would lose a tool's own keys that weir cannot read. A file that
   reads gives its tools' keys for the new file (decision 6).
3. The folder: `host.toml`'s folder is made where it is missing.
4. The store and the key: the store, then `key_for_attach(path, store,
   new_key)`, which makes and keeps a key where none is kept, and reads
   it back.
5. The machine's name, which is not empty (decision 5).

Then the one call. The code's form is checked by `attach` before it
sends. A refusal names what failed in weir's words, which hold no code
and no byte of a key.

Alternatives: the store first, as weir's own order of the key and the
call reads. A key would be made and kept for an address that is no
cloud's.

### 4. One module calls the cloud, behind one interface

`crates/flume/src/host/attach.rs` holds the attach. It is flume's one
caller of the cloud's Worker until a store's sync joins it
(`a-tool-reaches-the-cloud-only-through-its-store-and-the-workers-calls`).
The call goes through one interface in the module, `Worker`, with one
method `attach(words, address, code, key, machine)` that answers
`Result<Attachment, CallError>`. The real `Worker` calls
`weir_attach::attach` with a `Halt` that is never set. The key's store is
weir's own interface, `KeyStore`. The command gives the module the real
`Worker`, the host's credential store, the path of decision 2 and the
machine's name. A unit test gives it a fake `Worker`, which records each
call and answers as told, and a store in memory.

The cloud is no seam of flume's. A seam is a tool that a repository's
`[profiles]` table binds, one of several that the core reaches through
one interface. The host has one cloud and one protocol, and the core
does not reach it. The module lies in the binary's host edge, beside the
host's other real facts. The core holds only the answer's form
(decision 7), and names no cloud and no tool
(`code-outside-a-profile-names-no-tool`).

Alternatives: a seam in `flume-seams`, with a fake in `flume-fakes` and
scenarios in the conformance suite. That holds one implementation to a
contract that nothing else implements. Calling `weir_attach::attach`
straight from the command. The logic could then be proven only over the
network.

### 5. The words, and the machine's name

The module holds `WORD = "boomdrive"` and `SCHEME = "BoomdriveHost"`,
the words of host calls version 1 as the cloud's calls name them, and
makes `Words` from them. They are in no help and no output. The
machine's name is the host's name from `gethostname`, as telemetry gives
`host.name`. The one function moves from `telemetry.rs` to the host
module, and both call it.

Alternatives: macOS's computer name by `scutil --get ComputerName`. It
runs a process for each attach, on macOS alone. A `--machine` option.
The console's command has none.

### 6. The write keeps a tool's own keys

Once `attach` answers, the module sets the answer's `tools` to the
`tools` that the earlier file held, and writes it with
`write_attachment`, whole and in one move. Where the write fails, the
host is attached in the cloud, and the code is spent. The refusal says
so: the host is attached to the account, `host.toml` was not written,
and the person takes a new code and attaches again once the folder takes
the file. Decision 3 made the folder, so a write fails only where the
folder stops taking a file.

### 7. The answer `attached`, and the refusals

`flume_core::Answer` gains `Attached { host, account, cloud, drives,
file }`. Each drive is `{ id, name }`, and its name is left out where the
cloud gave none. Its JSON is
`{"attached":{"host":"hst-…","account":"acct-1","cloud":"https://…","drives":[{"id":"…","name":"atlas"}],"file":"/…/flume/host.toml"}}`.
A refusal is `Answer::refused(words)`, `{"refused":{"refusal":{"reason":"…"}}}`.
`Answer::exit` gives 0 and 1, and clap gives 2 for a usage error
(`flume-host-attach-takes-json-and-exits-0-1-or-2`). For a person,
`print::person` gives the host, the account and the cloud on one line,
one line for each drive, and the file.

Where the cloud refuses the key as `another-account`, the module adds to
the cloud's words that `--new-key` makes a new key, and that the host
then leaves the account that `host.toml` names, where it names one.

Alternatives: the answer as JSON of the module's own. Every command
answers in the one form.

### 8. A new key only on the person's ask

`--new-key` passes `new = true` to `key_for_attach`, which makes a new
key and keeps it in place of the one kept. Without it, an attach always
sends the kept key, so a host that attaches again is the same host. The
cloud refuses a key that another account's host holds, and its words ask
for a new key. The code is not spent then, so the person runs the same
command again with `--new-key`. This design proposes the rule to Boom as
the decision `flume-host-attach-makes-a-new-key-only-on-the-persons-ask`.

Alternatives: a new key made at once after `another-account`, with the
same code. The host would leave the earlier account without the person's
ask. No new key at all. A host whose key is another account's could then
attach only after a person removed the key from the keychain by hand.

### 9. One try, then the answer

The attach makes one try, to the family's limit, and answers. A person
runs the command and reads its answer, and the code lapses in minutes.
So the command does not try again on a backoff. The claim
`an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff` binds
a tool's standing reach of the cloud, its sync and its socket. A person's
command that answers at once is not such a reach.

### 10. The tests

The module's unit tests run through the fake `Worker`, a store in memory
and scratch folders. They prove every check, the write, the key, the
words and each refusal. The core's tests prove the answer's JSON, and
`print`'s tests its form for a person. `commands`' unit tests prove the
usage errors through `commands::run`, in the test's process.

One test of `tests/commands.rs` runs the built binary. It attaches with
`XDG_CONFIG_HOME` in a scratch folder whose `flume/host.toml` a person
wrote, and a listener held on a port of the loopback. The binary must
refuse, name `<scratch>/flume/host.toml`, exit 1 and make no connection.
That proves the command's words, its path and its answer through the
binary. It stops before the store.

This departs from `logic-is-tested-as-units-and-few-tests-run-the-binary`,
which runs each command's main path through the binary. The main path
keeps a key in the host's credential store. On macOS that is the
keychain of the person who runs the gate, and on Linux the command is
refused. No flag or variable of the binary chooses another store
(`a-tool-has-no-mode-that-only-its-tests-use`). So the main path is
proven in two parts: by the unit tests through the fake `Worker`, and
against the cloud's own Worker by `flume:cloud` (decision 11), which
calls the same function that the command calls, with a store in memory.

### 11. The proof against the cloud's local stage

`crates/flume/cloud.sh` and `crates/flume/tests/cloud.rs` prove the
attach as weir's `attach:cloud` proves the crate. The script takes a
checkout of the cloud from `FLUME_CLOUD_TREE`, and exits 2 naming it
where it is unset. It takes a free port, and serves the cloud's Worker
by the checkout's own `moon run control-plane:preview` in its local stage,
with none of flume's moon variables. The stage needs no credential and
makes nothing in a cloud
(`preview-the-control-plane-locally-with-a-stand-in-sign-in-and-the-hosts-own-tools`).
It then runs the ignored tests of `tests/cloud.rs` with the stage's
origin, and on exit ends the Worker by the stop script that the preview
wrote, and removes its scratch folder.

The test makes a drive, `atlas`, and takes an attach code as the stage's
stand-in member, by `POST /api/account/drives` and
`POST /api/account/attach-codes` from the stage's origin. It then
attaches a scratch host through the module's function, with the real
`Worker`, a store in memory and the machine `studio`, and prints the
answer's JSON. It asserts that the answer is `attached` and names
`atlas`, that `GET /api/account` as the member names the host, and that
weir's `sync_token` gives the host's key a token for `test_<drive>`, as
weir's own `attach:cloud` asks. That proves the host's key is given a
sync token for a store of its drive. The cloud speaks the `test` store
alone, and speaks flume's own store only once C3 pins its schema, a
later change of wave 1, so the proof asks for the `test` store.

`flume:cloud` runs the script, in no layer, never cached and never run in
CI, with a comment above it that says why: it needs a checkout of a
private repository, and serves a stage. It builds in `target/cloud`, a
folder of its own (`root:targets`).

New libraries, each already in the lock through `weir-attach`:

- `weir-attach`, at weir's `def4ff5`: the family's one crate for the
  attachment, the key and the signed calls (`a-host-has-no-runner`).
- `weir-bounded`, at the same revision: the `Halt` that `attach` takes.
- `ureq` 3, as a dev-dependency at the lock's version: the test's calls
  to the stand-in member's routes, as weir's own proof makes them.
- `getrandom` 0.3, as a dev-dependency at the lock's version: a message's
  id for each of those calls.

### 12. weir's crates move together to `def4ff5`

Each of weir's git crates moves to weir's main at `def4ff5`, which holds
`weir-attach`. The crates move together, as the workspace's comment on
them says, and `nix/packages/git-crates.nix` takes each crate's new
revision and hash in the same commit. `weir-attach` and `weir-bounded`
join `[workspace.dependencies]` and `crates/flume`'s dependencies.

## Risks / Trade-offs

- [F1, `flume-keeps-a-store-for-each-drive-its-host-serves`, also moves
  weir's pin, to `1170d08`, an ancestor of `def4ff5`.] → Whichever lands
  second takes `def4ff5` and the union of the git crates, in its
  rebase.
- [weir's crates changed between the pin and `def4ff5`.] → The task that
  moves the pin also makes flume's crates build and pass against them.
- [A host attaches to one account. `--new-key` leaves the earlier one.]
  → The refusal and the help say so, and the cloud keeps the earlier
  host's record.
- [The code is on the command line, so the shell's history holds it.] →
  It lapses in minutes and is spent once. The console's command gives it
  so. No answer, refusal or line of flume's holds it.
- [`flume:cloud` needs a checkout of the cloud and runs by hand.] → It
  is the task that proves the walk's second step, and the verify stage
  runs it.
- [deneb's file-event daemon is saturated, and sluice host may not start
  in flume's tools tests.] → The change touches no profile. A
  `check-tools` failure that comes only from sluice host's start is
  reported with its evidence, and no timeout is raised.

## Migration Plan

Nothing migrates. A host with no `host.toml` works as before. Rollback
is a revert: no host is attached before this lands.
