# flake Specification

## Purpose
flume's flake: the package it gives for each system flume releases,
built from the tree at the tree's version and toolchain, each git crate
fetched by a hash taken at `Cargo.lock`'s revision, the inputs a taking
flake can follow, and the modules it gives for nix-darwin and NixOS
(record 0055).

## Requirements

### Requirement: The flake gives flume's package for each system it releases

The repository's root SHALL be a flake whose `packages.<system>` gives
`flume`, and `default` as the same derivation, for aarch64-darwin,
aarch64-linux and x86_64-linux and for no other system. The package
SHALL be built from the flake's own tree, with Rust at the version
`.prototools` names and the crates `Cargo.lock` names. It SHALL give no
version, and its main program SHALL be `flume` (record 0055).

#### Scenario: Every system's package evaluates

- **WHEN** `nix:typecheck` evaluates the flake's outputs against the locked inputs
- **THEN** `packages` gives exactly aarch64-darwin, aarch64-linux and x86_64-linux, each holding `flume` and `default`, each a derivation whose path evaluates, and `default` the same derivation as `flume`

#### Scenario: The package's version and toolchain are the tree's

- **WHEN** `nix:test` reads the package of each system
- **THEN** it gives no `version`, its Rust is the version `.prototools` names, and its `meta.mainProgram` is `flume`

#### Scenario: The package builds

- **WHEN** `nix:build` runs by hand on Linux and on macOS
- **THEN** `nix build .#default` builds flume for that host's system

### Requirement: Every git crate is fetched by a hash taken at Cargo.lock's revision

`nix/packages/git-crates.nix` SHALL give, for each git package of
`Cargo.lock` by `<name>-<version>`, the revision its hash was taken at
and the hash, and SHALL give nothing else. Each entry's revision SHALL
be the one `Cargo.lock` names for that package.

#### Scenario: A git crate's revision moves without its hash

- **WHEN** `nix:test` runs over a `Cargo.lock` whose weir revision is not the one `git-crates.nix` gives for `weir-kinds-0.0.0`
- **THEN** it fails naming `weir-kinds-0.0.0`, both revisions and that the hash moves with the revision

#### Scenario: A git crate with no entry

- **WHEN** `nix:test` runs over a `Cargo.lock` holding a git package `git-crates.nix` does not name
- **THEN** it fails naming the package

### Requirement: A taking flake can follow the flake's inputs

The flake SHALL name its nixpkgs input `nixpkgs` and its Rust toolchain's
input `rust-overlay`, with `rust-overlay`'s and `nix-darwin`'s `nixpkgs`
following the flake's. It SHALL make each package with its own
`nixpkgs` and `rust-overlay`, so a flake that makes them follow its own
gets the derivations its own inputs give. It SHALL carry no `nixConfig`.

#### Scenario: The inputs a taker follows

- **WHEN** `nix:test` reads `flake.nix`'s inputs and `flake.lock`
- **THEN** the inputs are exactly `nixpkgs`, `rust-overlay` and `nix-darwin`, `rust-overlay` and `nix-darwin` each following `nixpkgs`, and the flake has no `nixConfig`

### Requirement: The flake gives a module for each platform

The flake SHALL give `darwinModules.flume` and `nixosModules.flume`,
with `default` as the same module on each, and its outputs SHALL be
`packages`, `darwinModules` and `nixosModules` alone. Each module SHALL
carry a key that names it, so a configuration that imports it twice,
directly and through another flake's module, declares `services.flume`
once.

#### Scenario: The flake's outputs

- **WHEN** `nix:test` reads the flake's outputs
- **THEN** they are exactly `packages`, `darwinModules` and `nixosModules`, and each module set holds exactly `flume` and `default`, `default` the same module as `flume`

#### Scenario: A module imported twice

- **WHEN** `nix:test` evaluates a nix-darwin system, and a NixOS system, each importing the flake's module directly and again inside another module's `imports`, with `services.flume.enable` set
- **THEN** each evaluates, and `services.flume` is declared once

### Requirement: The package hands its build the flake's revision

The package SHALL hand its build the flake's revision, or its dirty
revision for a tree with changes, as `FLUME_REVISION`, and SHALL hand
it no version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: The revision each system's package hands its build

- **WHEN** `nix:test` reads the package of each system
- **THEN** it hands its build `FLUME_REVISION`, the flake's revision, and no `FLUME_VERSION`

### Requirement: withVersion writes the version beside the binary

Each system's package SHALL give `withVersion`, which takes a SemVer
version with no build metadata, a prerelease among them, and gives the
package `flume` at that version: each file of the package, `bin/flume`
the same bytes, and `bin/flume.version` holding the version. It SHALL
compile nothing. Any other text SHALL fail its evaluation, naming it
(`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: A version's tag

- **WHEN** `nix:test` evaluates `packages.<system>.flume.withVersion "98.76.54"` for each system
- **THEN** its `pname` is `flume`, its `version` is `98.76.54`, its `src` is the package's, its build copies the package's files and writes `98.76.54` to `bin/flume.version`, and it builds nothing of flume's

#### Scenario: A prerelease's tag

- **WHEN** `nix:test` evaluates `packages.<system>.flume.withVersion "0.45.3-pre.2"` for each system
- **THEN** its `pname` is `flume`, its `version` is `0.45.3-pre.2`, its build copies the package's files and writes `0.45.3-pre.2` to `bin/flume.version`, and it builds nothing of flume's

#### Scenario: Not a version

- **WHEN** `nix:test` evaluates `packages.<system>.flume.withVersion` of, in turn, `"0.88"`, `"v0.45.3"`, `"01.2.3"`, `"0.45.3-"` and `"0.45.3+build.1"`
- **THEN** each evaluation fails, naming the text

### Requirement: The package builds at a prerelease

Each system's package SHALL give `tests.prerelease`, which builds the
package at `0.45.3-pre.2` through `withVersion` and fails where its
`bin/flume.version` is not the one line `0.45.3-pre.2` or its
`bin/flume` is not the package's bytes. `nix:build` SHALL build it
beside `.#default`
(`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: The build of the host's system

- **WHEN** `nix:build` runs on the host's system
- **THEN** it builds `.#default` and `.#flume.tests.prerelease`, and the second's build passes

#### Scenario: The check is the package's

- **WHEN** `nix:test` evaluates `packages.<system>.flume.tests.prerelease` for each system
- **THEN** its build reads the files of `withVersion "0.45.3-pre.2"`, and it builds nothing of flume's
