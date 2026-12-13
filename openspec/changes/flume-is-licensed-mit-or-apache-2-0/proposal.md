# flume is licensed MIT OR Apache-2.0

## Why

Each tool of the family is licensed MIT OR Apache-2.0, and each user
chooses one of the two licenses
(`each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`). flume's tree
carries MIT alone: `LICENSE`, the Cargo workspace's `license`, the
flake's `meta.license` and the Claude Code plugin's manifest each say
MIT, and the copyright line names "agentplot", which is no legal person
and which `each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`
replaces with MadSwan LLC. No file says how a contribution comes in,
which `a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2` asks of
`CONTRIBUTING.md`. And no check reads the licenses of the crates that
flume's build takes, so a crate under GPL-3.0, or one with no license,
could bind flume's license unseen
(`a-tools-dependencies-leave-its-license-free@76620f367e51`).

boom made the change first, and this change follows it: the same two
license files, the same cargo-deny release and the same `deny.toml`,
with two more licenses that flume's graph holds and boom's does not. It
differs in where the check runs (design 1).

## What Changes

- `LICENSE` becomes `LICENSE-MIT`, under the line `Copyright (c) 2026
  MadSwan LLC`, 2026 the year of the tree's first commit, and
  `LICENSE-APACHE` holds the Apache License, Version 2.0, as the Apache
  Software Foundation gives it. Both are boom's files byte for byte.
  `treefmt.nix` excludes both by name.
- Each manifest states `MIT OR Apache-2.0`: the Cargo workspace's
  `license`, which each of the seven crates takes; the flake's package's
  `meta.license`, with `mit` and `asl20`; the Claude Code plugin's
  `plugin.json`; and `site/package.json`.
- The README's license section names the two licenses and MadSwan LLC.
  `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and
  `git commit -s`. CLAUDE.md says where the licenses are and which task
  reads the dependencies'.
- `root:lint` runs cargo-deny's licenses check over the workspace, for
  every target and every feature, against the list `deny.toml` holds.
  It fails a crate with no license or with only licenses off the list,
  and is tagged `check-static`, so each branch's gate runs it
  (`the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`).
  `root:lint-cases` runs cargo-deny with that `deny.toml` over scratch
  workspaces that take a crate on the list or off it.
- `devenv.nix` pins cargo-deny 0.20.2, nixpkgs' build, and
  `root:toolchain` holds it to that pin
  (`tools-at-their-pinned-versions`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: the root project's `lint` reads the license of each crate
  that the workspace's build resolves, and the gate fails a crate whose
  license would bind flume's.

## Impact

- `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`, `CONTRIBUTING.md`,
  `CLAUDE.md`.
- `Cargo.toml`, `nix/packages/flume.nix`,
  `plugins/claude/.claude-plugin/plugin.json`, `site/package.json`.
- `deny.toml`, `check-licenses-cases.sh`, `moon.yml`,
  `.moon/workspace.yml`, `devenv.nix`, `check-toolchain.sh`,
  `treefmt.nix`.
- No change to flume's behavior, its events, its socket or its module.
- The check reads the crates alone. The site's packages build pages and
  are not part of flume's binary, and the flake's inputs are each tool's
  own, whose gate reads its own dependencies.
- `.claude/skills/openspec-*`, OpenSpec's own skills as the pinned
  openspec writes them, keep the `license: MIT` OpenSpec gives them.
