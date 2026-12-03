## MODIFIED Requirements

### Requirement: Submitted through sluice with no wait

The sluice profile SHALL submit by `sluice submit <base> --drive <drive>
--no-wait --json` in the place, `<drive>` the place's drive, `local`
among them, its environment stripped of every multiplexer's session,
`HERDR_*`, `REX_*`, `ZELLIJ*`, `TMUX` and `TMUX_PANE`, never with
`--check` and never through `wt submit`, answering with the entry once
sluice holds it, or the refusal with sluice's words (111, 113, 117,
C.6, core.6; `a-submissions-drive-is-the-one-its-caller-names`).

#### Scenario: A submission from a herdr pane's hook

- **WHEN** the profile submits from a process whose environment carries `HERDR_*` words
- **THEN** sluice's entry names the place's worktree as its submitter and no session, and the answer comes before any verdict

#### Scenario: A submission from a Rex block

- **WHEN** the profile submits from a process whose environment carries `REX_SERVER`, `REX_SESSION` and `REX_BLOCK`
- **THEN** sluice's entry names the place's worktree as its submitter and no session, and the answer comes before any verdict (C.6)

#### Scenario: A submission names its place's drive

- **WHEN** the profile submits a place of the drive `drv-a`, and then a place of `local`, through a stand-in `sluice` that says `sluice 0.115.1` and logs every command it is asked
- **THEN** the stand-in logged `submit main --drive drv-a --no-wait --json`, then `submit main --drive local --no-wait --json`

### Requirement: No work is handed to a sluice too old to merge it by itself

Before each submit, a place's from its worktree and a base place's by
name, the sluice profile SHALL read the sluice it runs by `sluice
--version`. Where that names a release before 0.114.0, the first that
takes a submission's drive, or names no release, the profile SHALL run
no `sluice submit` and SHALL answer the submit refused, its words naming
what sluice said and the release flume needs (111, 112, 203, C.6;
sluice 135; record 0080).

#### Scenario: A sluice before its host process

- **WHEN** the profile submits a place from its worktree, and then a base place's branch by name, through a stand-in `sluice` first on its `PATH` that says `sluice 0.95.1` and logs every other command it is asked
- **THEN** each submit is refused, its words naming `sluice 0.95.1` and `0.114.0`, and the stand-in logged no `submit` (C.6; sluice 135)

#### Scenario: A sluice that takes no drive

- **WHEN** the profile submits a place through a stand-in `sluice` that says, in turn, `sluice 0.97.0` and `sluice 0.113.0`
- **THEN** each submit is refused, its words naming what the stand-in said and `0.114.0`, and the stand-in logged no `submit`

#### Scenario: A sluice that names no release

- **WHEN** the profile submits a place through a stand-in `sluice` that says, in turn, `sluice 0.0.0`, `sluice 0.114.0-rc.1`, `sluice`, and nothing with exit 64
- **THEN** each submit is refused, its words naming what the stand-in said, or that it said nothing, and `0.114.0`, and the stand-in logged no `submit` (C.6)

#### Scenario: A sluice with its host process

- **WHEN** the profile submits a place of `local` through a stand-in `sluice` that says, in turn, `sluice 0.114.0`, `sluice 0.115.1` and `sluice 1.0.0`, and answers each submit with an entry
- **THEN** each submit runs `sluice submit main --drive local --no-wait --json` after the version read and answers the entry submitted (111, C.6)

#### Scenario: The pinned sluice is handed the work

- **WHEN** a base place's branch of `local` is submitted by name through a `sluice` that logs each command it is asked and runs the pinned sluice, over a scratch repository
- **THEN** the first command it was asked is `--version`, the next is `submit main --head train/a --drive local --no-wait --json`, and the branch lands (203, C.6)
