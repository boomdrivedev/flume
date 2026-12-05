# Attaching again keeps the same host

## Why

An attach again after the cloud moved to a new address made the host a
new host of its account. On 2026-12-05 staging moved from its
workers.dev address to `staging.boomdrive.dev`, while the host's
`host.toml` still named the old address. `flume host attach` sent only
the keys kept for accounts of the new address, so it sent a key made
new. The cloud took it and recorded a new host. flume then refused to
write the file, since the file held the same account at the old
address. The code was spent, the cloud held a host whose key no store
kept, and the host stayed on the old address. Each attach again added
one more host to the account's page.

The accepted `flume-host-attach-makes-a-new-key-only-on-the-persons-ask`
decides the fix: flume reads the account from the code and sends the
key kept for that account, wherever its `host.toml` names the cloud.

## What Changes

- **The code names its account.** Before it sends anything, the attach
  reads the account's id from the code, `bda1.<account id>.<code
  id>.<secret>`. A code of any other form, or whose account names no
  folder, is refused, and nothing is sent.
- **One account's key is sent.** Where the code's account has a
  `host.toml` whose key the host keeps, the attach sends that key, at
  whatever address the file names, and the cloud is called once. It
  never sends the key kept for another account, and it no longer tries
  each account's key in turn.
- **A key made new only where the account holds none.** Where the
  code's account has no `host.toml`, or the host keeps no key of the
  file's host, the attach sends a key made new and keeps it only once
  the cloud takes it. `--new-key` sends a key made new at once, as
  before.
- **The file takes the address given.** Once the cloud takes the key,
  the account's `host.toml` is written with the cloud's origin that the
  person gave, in place of the one it named, and keeps each key of a
  tool's own. The attach no longer refuses a file that names the same
  account at another address.
- **A refused key stays kept.** Where the cloud refuses the kept key,
  the attach answers `refused` with the cloud's words and sends no
  other key, so no account's key is replaced without `--new-key`.
- **The answer's account is the code's.** Where the cloud's answer
  names another account than the code, the attach keeps no key and
  writes no file, and says so.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-attachment`: the attach reads the account from the code,
  refuses a code of another form before it sends anything, sends the
  key kept for that account wherever its `host.toml` names the cloud,
  sends no other account's key, and writes the account's `host.toml`
  with the address given.

## Impact

- `crates/flume/src/host/attach.rs`: the code's account read before the
  checks' end, the one key chosen by that account's `host.toml`, the
  turn through each account's key and its `another-account` and
  `taken` checks gone, and the refusal of a file at another address
  gone.
- `crates/flume/src/commands/mod.rs`: `flume host attach`'s help.
- `crates/flume/tests/commands.rs`: the process test's code takes the
  code's form.
- `site/src/content/docs/reference/commands.md`: the attach's checks
  and its key.
- No claim changes: the design rests on the accepted
  `flume-host-attach-makes-a-new-key-only-on-the-persons-ask`.
