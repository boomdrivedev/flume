## MODIFIED Requirements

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

- **WHEN** CI runs `nix:build` on Linux and on macOS
- **THEN** `nix build .#default` builds flume for that runner's system

## ADDED Requirements

### Requirement: The package hands its build the flake's revision

The package SHALL hand its build the flake's revision, or its dirty
revision for a tree with changes, as `FLUME_REVISION`, and SHALL hand
it no version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: The revision each system's package hands its build

- **WHEN** `nix:test` reads the package of each system
- **THEN** it hands its build `FLUME_REVISION`, the flake's revision, and no `FLUME_VERSION`

### Requirement: withVersion writes the version beside the binary

Each system's package SHALL give `withVersion`, which takes three release
numbers and gives the package `flume` at that version: each file of the
package, `bin/flume` the same bytes, and `bin/flume.version` holding the
version. It SHALL compile nothing. A version that is not three release
numbers SHALL fail its evaluation, naming it
(`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: A version's tag

- **WHEN** `nix:test` evaluates `packages.<system>.flume.withVersion "98.76.54"` for each system
- **THEN** its `pname` is `flume`, its `version` is `98.76.54`, its `src` is the package's, its build copies the package's files and writes `98.76.54` to `bin/flume.version`, and it builds nothing of flume's

#### Scenario: Not a version

- **WHEN** `nix:test` evaluates `packages.<system>.flume.withVersion "0.88"`
- **THEN** the evaluation fails, naming `0.88`
