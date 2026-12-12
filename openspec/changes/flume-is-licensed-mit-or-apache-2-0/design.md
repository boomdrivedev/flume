# Design

## Context

The claims this change rests on:

- `each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`: the two
  license files, each manifest's `MIT OR Apache-2.0`, the README's
  license section.
- `each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`: the line
  `Copyright (c) <year> MadSwan LLC` in `LICENSE-MIT`, with the year of
  the repository's first commit, 2026-10-17's `fc9180ebb`.
- `a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2`:
  `CONTRIBUTING.md`.
- `a-tools-dependencies-leave-its-license-free@76620f367e51` and
  `the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`: the
  gate reads each dependency's license with cargo-deny.
- `one-task-per-check@1c550fb50c1d`, `tools-at-their-pinned-versions`
  and `each-tracked-file-has-a-formatter`: where the check runs, which
  cargo-deny it runs and the license files' place in treefmt.

`root:layers` lets `check-static` stand only on a task named `format`,
`lint`, `typecheck` or `schema-generated`, and the gate requires
`check-static` alone (`.config/sluice.toml`, the user's word of
2026-12-03).

## Goals / Non-Goals

**Goals:**

- The tree and every manifest say MIT OR Apache-2.0, and its copyright
  line names MadSwan LLC.
- Each branch's gate fails a crate of flume's build that has no license
  or only a license that would bind flume's.

**Non-Goals:**

- The licenses of the site's packages, which build pages and are not in
  flume's binary.
- The licenses of the flake's inputs, each tool's own.
- Signing off the commits of flume's own sessions: the sign-off is for a
  contribution from outside MadSwan LLC, as boom's CONTRIBUTING.md has it.

## Decisions

1. **One task, `root:lint`, reads the whole workspace's crates.** boom
   adds cargo-deny to each crate's `lint` script after clippy. flume's
   crates' `lint` runs clippy alone, one command, and seven crates would
   run seven reads of one graph, so one task that bundles two checks
   would break `one-task-per-check`. boomdrive's change makes a task of
   its own, `root:licenses`; in flume a task of that name could carry no
   `check-static` without a new rule in `root:layers` and the spec. The
   root's `Cargo.toml`, `Cargo.lock` and `deny.toml` are what the check
   reads, so the root project's `lint` holds it: one command, named as
   `root:layers` already allows, its inputs the root's files and each
   crate's manifest, so a candidate that changes one runs it.

2. **cargo fetches a crate its cache lacks.** `root:lint` runs
   `cargo deny --locked`, with no `--offline`, as
   `events:schema-generated` runs cargo since
   `2026-12-07-schema-generated-passes-on-a-cold-cargo-cache`: on a cold
   cache an `--offline` read refuses, and `--locked` keeps it from
   writing `Cargo.lock`. Its read of every target takes crates that no
   build on the host takes, such as Windows' crates.

3. **The list is boom's, with BSL-1.0 and CC0-1.0.** flume's graph holds
   both: `xxhash-rust`, which `notify` takes, under the Boost Software
   License 1.0, and `notify` under CC0-1.0. Each is permissive and asks
   nothing of a binary that links it, so each leaves flume free. Every
   license on the list is in flume's graph, so cargo-deny's default
   warning for an unused license stays, where boom's one list for two
   graphs allows it.

4. **LiveStore's crates are clarified as boom clarifies them.** At the
   revision `Cargo.lock` names, the one boom's lock names,
   `afterthought/livestore-contrib`'s crates name no license, and the
   repository's `LICENSE` is Apache-2.0.

5. **The cases prove the list against crates off it.** Each scenario is
   one that a task proves (`openspec/config.yaml`), so
   `root:lint-cases` (`check-licenses-cases.sh`) runs cargo-deny, with
   the tree's `deny.toml`, over scratch workspaces whose crate takes a
   path crate under MIT, under MIT OR GPL-3.0, under GPL-3.0, with no
   license, under LGPL-2.1 by a feature alone, and under AGPL-3.0 for
   another platform alone. It needs no network.

## Risks / Trade-offs

- A dependency that a new version adds under a license off the list
  fails the gate of the change that takes it in. That is the check's
  point: the change adds the license to the list, with its reason, or
  drops the crate.
- A clarification holds while LiveStore's `LICENSE` is there:
  cargo-deny 0.20.2 compares no hash.
