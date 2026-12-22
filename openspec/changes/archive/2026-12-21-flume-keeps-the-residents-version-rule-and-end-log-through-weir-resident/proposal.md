# Proposal

## Why

flume host keeps no record of the newest flume that has run as it, so
an older flume host starts over a newer one's state. It writes no line
of why it ends, only `stopped` on a signal and nothing on an error. And
flume reads a version as three release numbers alone. So a flume
installed at a prerelease, such as a bolt's or a beta's `0.45.3-pre.2`,
has no version, and the flake's `withVersion` refuses to make that
package at all (`nix/packages/flume.nix:64`). The family keeps these
rules in weir-resident, one implementation for every resident
(`an-older-client-never-ends-a-newer-resident@354bd512a4c9`,
`a-resident-writes-why-it-ends@7a87b4533fd9`,
`one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership@2fc68fc854a9`,
`a-tool-reads-its-version-from-the-package-that-installed-it@cce86692bd49`).
flume calls none of it yet.

## What Changes

- flume takes weir's crates at weir's version v0.2.2, `d9d6029e`. All of
  them move together, as they do today. Its weir-resident holds the
  version rule (`version.rs`, `Version::parse` and its property test,
  SemVer with a prerelease below its release) and the run (`run.rs`).
- `flume host` starts its run through weir-resident's `Run::start` once
  it holds its lock. Where the newest version that has run as flume host
  is newer than its own, or it has no version and a record is there, it
  starts no resident. It says why in one line, naming the newer version
  and the record's file, and exits non-zero. Otherwise it raises the
  record to its own version.
- `flume host` ends its run through `Run::end`. It writes one line to its
  log of why it ends: the signal on a SIGTERM or a SIGINT, or the error
  in its words. A run that ended with no line has the next start write
  so. The `stopped` line goes.
- A running flume reads `flume.version` through weir-resident's
  `Version::parse`. A SemVer version with no build metadata is a
  version, a prerelease among them.
- Every version that flume compares goes through weir-resident's
  `Version` and its order. That covers `flume mcp`'s gate against flume
  host's version, the sluice profile's least version for a submit, the
  sluice fetcher's least version for a head, and the boom profile's
  least version. `crates/flume/src/release.rs` goes. A prerelease past
  a least version passes. `0.0.0` is a version older than every other
  version.
- The flake's `withVersion` takes any SemVer version with no build
  metadata, a prerelease among them, and refuses any other text, naming
  it. The package gains `passthru.tests.prerelease`, which builds the
  package at `0.45.3-pre.2` and checks the file it writes. `nix:build`
  builds it beside `.#default`.
- No client of flume asks flume host to end or to hand over. Its socket
  takes no such ask, so an older flume never ends a newer flume host.
- The install page and the command reference say the same.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: a running flume's version is a SemVer version read by
  weir-resident, a prerelease among them. flume host keeps the record of
  the newest version that has run, and an older flume starts no flume
  host.
- `command-line`: `flume host` writes one line of why it ends, and says
  how the last run ended where that run wrote none.
- `flake`: `withVersion` takes a prerelease, and the package builds at
  one.
- `claude-code-plugin`: `flume mcp`'s gate compares its version with
  flume host's by SemVer precedence, a prerelease below its release.
- `merge-queue-profile`: the least sluice for a submit is read as a
  SemVer version, so a prerelease past it is handed the work.
- `fetcher-profile`: the least sluice host for a head is read the same
  way.
- `claims-profile`: the least boom is read the same way.

## Impact

- Code: `crates/flume/src/resident.rs` (`host`), `crates/flume/src/version.rs`,
  `crates/flume/src/commands/mcp.rs`,
  `crates/flume/src/profiles/merge_queue/sluice/mod.rs`,
  `crates/flume/src/profiles/fetcher/sluice/mod.rs`,
  `crates/flume/src/profiles/claims/boom/mod.rs`, and
  `crates/flume/src/release.rs`, which is removed with its `mod` line in
  `lib.rs`.
- Dependencies: `Cargo.toml`'s weir revisions and their comment,
  `Cargo.lock`, `nix/packages/git-crates.nix`'s revisions and hash.
- Flake: `nix/packages/flume.nix`, `nix/tests/packages.nix`,
  `nix/moon.yml`'s `build`.
- State: flume's state folder gains `resident/newest`, weir's record of
  the newest version that has run, and `resident/run`, the mark of the
  running flume host.
- Docs: `site/src/content/docs/install.mdx` and
  `site/src/content/docs/reference/commands.md`.
