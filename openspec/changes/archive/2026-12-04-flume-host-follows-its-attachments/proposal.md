# flume host follows its attachments

## Why

flume host opened each drive's store once, with the `host.toml` that
named the drive at that moment, and kept it as it was until flume host
stopped. weir-resident fixes a store's backend while the store is open.
So a drive's store went on syncing after the last `host.toml` that
named the drive was moved aside, and a drive that a `host.toml` named
after its store opened never synced, until flume host was restarted.
On deneb, 2026-12-05 about 01:40Z, an account's `host.toml` was moved
to `host.toml.detached`, and flume host held its drive's `/sync`
connection to the cloud until `launchctl kickstart -k` restarted it.
That breaks the accepted
`a-store-syncs-with-its-object-while-host-toml-names-its-drive`: a
store syncs only while a `host.toml` names its drive.

## What Changes

- **Each run reads the attachments again.** At each run of flume host's
  lead, and at each ask that names a drive, flume host reads the
  accounts' `host.toml` files again for each store it serves and each
  store it opened.
- **A store whose sync changed opens again.** Where the files give a
  store another `host.toml` or another backend than it opened with,
  flume host shuts the store and opens it again with what they give
  now, its events kept. A drive's sync stops once no `host.toml` names
  the drive, and starts once one does, with no restart.
- **A run with nothing changed opens nothing again.** A store whose
  file and backend are as the files give them stays as it is.

## Capabilities

### Modified Capabilities

- `drive-stores`: flume host's store of a drive follows the
  attachments at each run of its lead and at each ask that names the
  drive, with no restart.

## Impact

- `crates/flume/src/host/attach.rs`: `Accounts::attaching` gives the
  file that attaches a drive's store and the backend it gives, read
  once.
- `crates/flume/src/profiles/drive/livestore.rs`: the open store can be
  shut, so that it opens again at once.
- `crates/flume/src/resident.rs`: the lead keeps the file each store
  opened with, and opens a store again where the files give it another
  sync.
- The site: the references to flume host and to flume's stores say
  that a drive's sync follows the files with no restart.
- Boom: a new version of
  `flume-host-serves-each-drive-an-attachment-or-a-held-place-names`.
