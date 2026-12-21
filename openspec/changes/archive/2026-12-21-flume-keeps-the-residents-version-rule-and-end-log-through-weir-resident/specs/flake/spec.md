## MODIFIED Requirements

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

## ADDED Requirements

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
