# Tasks

## 1. The licenses and the manifests

- [x] 1.1 `LICENSE` becomes `LICENSE-MIT` under the line `Copyright (c) 2026 MadSwan LLC`, and `LICENSE-APACHE` holds the Apache License, Version 2.0, each byte for byte boom's; `treefmt.nix` excludes both by name (design: Context). Check: `sluice exec <base> -- moon run root:format`.
- [x] 1.2 The Cargo workspace's `license` is `MIT OR Apache-2.0`, which each crate takes with `license.workspace = true`; the `meta.license` of `nix/packages/flume.nix` lists `mit` and `asl20`; `plugins/claude/.claude-plugin/plugin.json` and `site/package.json` state `MIT OR Apache-2.0`. Check: `sluice exec <base> -- moon run nix:typecheck`.

## 2. The licenses of flume's crates

- [x] 2.1 `devenv.nix` puts cargo-deny 0.20.2 in the shell, asserted of nixpkgs' build, and `check-toolchain.sh` holds it to that version. Check: `sluice exec <base> -- moon run root:toolchain`.
- [x] 2.2 `deny.toml` lists the licenses that leave flume free, boom's with BSL-1.0 and CC0-1.0, reads every target and every feature, and clarifies LiveStore's crates to Apache-2.0 by their repository's `LICENSE`; `root:lint` runs `cargo deny --locked --workspace --config deny.toml check licenses`, its inputs `deny.toml`, `Cargo.toml`, `Cargo.lock` and each crate's `Cargo.toml`, tagged `check-fast` and `check-static` (design 1 to 4). Check: `sluice exec <base> -- moon run root:lint`.
- [x] 2.3 `check-licenses-cases.sh` runs cargo-deny with the tree's `deny.toml` over scratch workspaces whose crate takes a path crate under MIT, under MIT OR GPL-3.0, under GPL-3.0, with no license, under LGPL-2.1 by a feature alone, and under AGPL-3.0 for another platform alone, and `root:lint-cases` runs it, tagged `check-fast` (design 5). Check: `sluice exec <base> -- moon run root:lint-cases`.
- [x] 2.4 The delta of `the-gate` names `root:lint` among the root's checks and adds the requirement that no dependency binds flume's license. Check: `sluice exec <base> -- moon run root:changes`.

## 3. The words

- [x] 3.1 The README's license section names the two licenses and MadSwan LLC, and its table names `LICENSE-MIT`, `LICENSE-APACHE`, `deny.toml` and `CONTRIBUTING.md`; `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and `git commit -s`; CLAUDE.md, `.moon/workspace.yml` and the comments of `moon.yml` name `root:lint` and its cases. Check: `sluice exec <base> -- moon run root:layers`.
