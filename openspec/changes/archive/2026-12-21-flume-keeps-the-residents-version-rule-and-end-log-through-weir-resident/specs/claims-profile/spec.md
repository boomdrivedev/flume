## MODIFIED Requirements

### Requirement: The boom the profile needs

The boom profile SHALL need boom 0.38.0 or later by SemVer precedence, the first to give `boom wait`. It SHALL read boom's version from `boom.version` beside the `boom` it runs, resolved through every link, and else from a `boom --version` line `boom <version>`. Where it finds an older boom or none, it SHALL refuse a place's origin, naming the version it found, or that it found none, and the version it needs (`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: An older boom

- **WHEN** the stand-in boom answers `boom --version` with `boom 0.29.3`
- **THEN** the profile refuses the place's origin naming 0.29.3 and 0.38.0

#### Scenario: A boom whose package names its version

- **WHEN** the stand-in boom answers `boom --version` with `boom revision <commit>, built by rustc 1.91.0 for aarch64-apple-darwin`, and `boom.version` beside it holds `0.40.0`
- **THEN** the profile names the place's origin, and asks boom no `--version` (`the_boom_profile_reads_booms_version_from_its_package` in `crates/flume/tests/profiles/claims_boom.rs`)

#### Scenario: A boom of a prerelease

- **WHEN** the unit test `booms_package_names_its_version_before_boom_version` reads a boom whose package names, in turn, `0.40.0-pre.1`, `0.38.0-pre.1` and `0.0.0`, and a boom of no package whose `boom --version` names `boom 0.38.0-rc.1`
- **THEN** the first is taken, each of the others is refused naming what it named and 0.38.0, and boom is asked `--version` for the last alone (`crates/flume/src/profiles/claims/boom/mod.rs`)

#### Scenario: A boom of no version

- **WHEN** the stand-in boom answers `boom --version` with a line that names its revision, and no `boom.version` is beside it
- **THEN** the profile refuses the place's origin, saying boom names no version and naming 0.38.0
