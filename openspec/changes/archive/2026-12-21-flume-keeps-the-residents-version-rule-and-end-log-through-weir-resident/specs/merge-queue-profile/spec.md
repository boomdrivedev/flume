## MODIFIED Requirements

### Requirement: No work is handed to a sluice too old to merge it by itself

Before each submit, a place's from its worktree and a base place's by name, the sluice profile SHALL read sluice's version from the `version` of sluice host's hello. Where that names a version before 0.114.0, the first that takes a submission's drive, by SemVer precedence, or names no version, the profile SHALL ask no `submit` and SHALL answer the submit refused, its words naming what sluice host named and the version flume needs (111, 112, 203, C.6; sluice 135; record 0080).

#### Scenario: A sluice before its host process

- **WHEN** the profile submits a place from its worktree, and then a base place's branch by name, through a stand-in sluice host whose hello names `0.95.1` and which logs every ask
- **THEN** each submit is refused, its words naming `0.95.1` and `0.114.0`, and the stand-in logged no `submit` (C.6; sluice 135)

#### Scenario: A sluice that takes no drive

- **WHEN** the profile submits a place through a stand-in sluice host whose hello names, in turn, `0.97.0`, `0.113.0`, `0.0.0` and `0.114.0-rc.1`
- **THEN** each submit is refused, its words naming what the stand-in named and `0.114.0`, and the stand-in logged no `submit`

#### Scenario: A sluice that names no release

- **WHEN** the profile submits a place through a stand-in sluice host whose hello names, in turn, `dev`, `0.114.0+build.1` and an empty version, and then gives no version
- **THEN** each submit is refused, its words naming what the stand-in named, or that it named no version, and `0.114.0`, and the stand-in logged no `submit` (C.6)

#### Scenario: A sluice with its host process

- **WHEN** the profile submits a place of `local` through a stand-in sluice host whose hello names, in turn, `0.114.0`, `0.122.0`, `0.122.0-bolt.a-bolt.1` and `1.0.0`, and which answers each submit with an entry
- **THEN** each submit asks `submit` of `main` with `local`, `no_wait` and `json` after the hello, answers the entry submitted, and runs no `sluice` command (111, C.6)

#### Scenario: The pinned sluice is handed the work

- **WHEN** a base place's branch of `local` is submitted by name through the pinned sluice host over a scratch repository, the profile's `sluice` a program that logs each command it is asked and runs the pinned sluice
- **THEN** the program logged no `--version` and no `submit`, sluice's entry is of `train/a` by name to `main`, and the branch lands (203, C.6)
