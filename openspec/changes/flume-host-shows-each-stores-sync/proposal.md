# flume host shows each store's sync

## Why

A drive's store can stop syncing with the cloud, and nothing on the host
shows it. Finding 3 of boomdrive-cloud's review of flume's store
(`design/research/2026-12-07-flume-store-pattern-review.html`) found that
nothing in weir-resident or flume reads whether a store's socket is up,
how many events wait to go, or the last error, and that flume host shows
none of it. When the cloud refuses a push, the copy keeps its events,
and the person sees the refusal and its reason with the store's sync, on
a host in the tool's own report
(`a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`, which
supersedes the brief's source
`a-copy-takes-back-an-event-the-cloud-refuses-and-shows-it@96e078f794e3`).

weir now answers a store's sync health
(`a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`,
proposed; weir's spec `store-sync-health`), landed on weir's main at
2e92243f. flume's weir crates stand at 5d17713, which lacks it.

## What Changes

- Every weir crate of `Cargo.toml`, `Cargo.lock` and
  `nix/packages/git-crates.nix` moves from 5d17713 to weir's main
  2e92243f, where weir-resident answers an open store's sync health.
  Between the two revisions, weir changes weir-resident alone, and its
  API only adds. LiveStore's crates stay at fc59ceea.
- The drive store seam gives its store's sync, read with no call to the
  network: none, for a store whose events leave the host for no backend,
  or the cloud's, with whether its socket is open, how many of its events
  wait to go, its sync's last error with when it happened, and the
  cloud's refusal that stops its asks for a sync token. A store that is
  not open answers why. The seam names no tool.
- The LiveStore profile gives each part of weir-resident's health of its
  open store. The fake drive store gives the sync that a test sets, none
  until it sets one. Each other implementation of the seam gives its own
  answer.
- flume host's answer to a `read` ask, which `flume store` prints, gives
  each open store's sync beside its places, read at the ask. A store that
  is not open stays in `closed`, with why.
- The site's reference for `flume store` and for the socket's `read` ask
  gives the sync.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `seam-contracts`: the drive store seam gives its store's sync.
- `drive-store-profile`: the LiveStore profile gives each part of
  weir-resident's health of its store.
- `command-line`: flume host's stores' document, and `flume store`, give
  each open store's sync.

## Impact

- `Cargo.toml`, `Cargo.lock`, `nix/packages/git-crates.nix`.
- `crates/flume-seams/src/drive.rs`, with the types of a store's sync.
- `crates/flume/src/profiles/drive/livestore.rs`,
  `crates/flume-fakes/src/drive.rs`, `crates/flume/src/resident.rs`,
  `crates/flume/src/served.rs`, and the conformance suite's drive store
  scenarios in `crates/flume-conformance/src/seams/drive.rs`.
- `crates/flume/tests/profiles/drive_livestore.rs` and
  `crates/flume/tests/commands.rs`.
- `site/src/content/docs/reference/commands.md`.
- The document of a `read` ask gains one field for each open store. Its
  form only gains fields, so the socket's protocol stays 4
  (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`).
