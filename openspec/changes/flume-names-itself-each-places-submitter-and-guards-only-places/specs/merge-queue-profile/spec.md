# Spec Delta

## MODIFIED Requirements

### Requirement: Submitted through sluice with no wait

The sluice profile SHALL submit a place from its worktree by one `submit` ask on sluice host's socket, naming the worktree as its folder, the base as its branch, the place's drive, `no_wait` and `json`, and no caller's environment. It SHALL start no `sluice` command for it, and SHALL answer with the entry once sluice holds it, or the refusal with sluice's words (111, 113, 117, C.6, core.6; `a-submissions-drive-is-the-one-its-caller-names`, `a-worktree-names-its-one-submitter`).

#### Scenario: A submission from a herdr pane's hook

- **WHEN** the profile submits from a process whose environment carries `HERDR_*` words
- **THEN** sluice's entry names the place's worktree as its submitter and no session, the answer comes before any verdict, and no `sluice` command ran for the submit

#### Scenario: A submission from a Rex block

- **WHEN** the profile submits from a process whose environment carries `REX_SERVER`, `REX_SESSION` and `REX_BLOCK`
- **THEN** sluice's entry names the place's worktree as its submitter and no session, the answer comes before any verdict, and no `sluice` command ran for the submit (C.6)

#### Scenario: A submission names its place's drive

- **WHEN** the profile submits a place of the drive `drv-a`, and then a place of `local`, through a stand-in sluice host whose hello names `0.122.0` and which logs every ask
- **THEN** the stand-in logged a `submit` ask naming the place's worktree as its folder, `main`, `drv-a`, `no_wait` and `json`, then the same ask naming `local`, neither with a `caller`, and no `sluice` command ran

### Requirement: sluice takes a base place's submission by name from the repository

The sluice profile SHALL submit a branch by name by one `submit` ask on sluice host's socket naming the repository as its folder, the base as its branch and the branch as its head, read as any submit's answer. It SHALL run no `sluice inbox` for it, reading its outcome from read-submission's entry whose `from.head` is the branch, with its words, files and `tested.on`. Its queue SHALL move by sluice's host process, with no round run by flume (99, 117, 124, 125, 133, 203, C.6; sluice 124, 135).

#### Scenario: A base place's branch over a scratch repository

- **WHEN** the pinned sluice, which takes `--head` without `--check` and records no worktree as the submitter of a branch submitted by name, lands `main` and `train/*` of a scratch repository with a stand-in origin, flume opens `train/a` from `main`, a fix cut from `train/a` is submitted to it and read until it is decided, and the base place's submission of `train/a` by name is read until it is decided, no sluice command of the test's or flume's stepping either queue
- **THEN** sluice made `train/a` at `main`'s revision on the stand-in origin, sluice's host process landed the fix on `train/a` and `train/a` on `main` with no worktree on it anywhere, flume read the landing from `sluice status` with no `sluice inbox` run for it, and closing it into `main` removed it there and on the host, no command of flume's pushing or moving a branch itself (14, 202 to 206, S110)

### Requirement: No work is handed to a sluice too old to merge it by itself

Before each submit, a place's from its worktree and a base place's by name, the sluice profile SHALL read sluice's release from the `version` of sluice host's hello. Where that names a release before 0.114.0, the first that takes a submission's drive, or names no release, the profile SHALL ask no `submit` and SHALL answer the submit refused, its words naming what sluice host named and the release flume needs (111, 112, 203, C.6; sluice 135; record 0080).

#### Scenario: A sluice before its host process

- **WHEN** the profile submits a place from its worktree, and then a base place's branch by name, through a stand-in sluice host whose hello names `0.95.1` and which logs every ask
- **THEN** each submit is refused, its words naming `0.95.1` and `0.114.0`, and the stand-in logged no `submit` (C.6; sluice 135)

#### Scenario: A sluice that takes no drive

- **WHEN** the profile submits a place through a stand-in sluice host whose hello names, in turn, `0.97.0` and `0.113.0`
- **THEN** each submit is refused, its words naming what the stand-in named and `0.114.0`, and the stand-in logged no `submit`

#### Scenario: A sluice that names no release

- **WHEN** the profile submits a place through a stand-in sluice host whose hello names, in turn, `0.0.0`, `0.114.0-rc.1` and an empty version, and then gives no version
- **THEN** each submit is refused, its words naming what the stand-in named, or that it named no version, and `0.114.0`, and the stand-in logged no `submit` (C.6)

#### Scenario: A sluice with its host process

- **WHEN** the profile submits a place of `local` through a stand-in sluice host whose hello names, in turn, `0.114.0`, `0.122.0` and `1.0.0`, and which answers each submit with an entry
- **THEN** each submit asks `submit` of `main` with `local`, `no_wait` and `json` after the hello, answers the entry submitted, and runs no `sluice` command (111, C.6)

#### Scenario: The pinned sluice is handed the work

- **WHEN** a base place's branch of `local` is submitted by name through the pinned sluice host over a scratch repository, the profile's `sluice` a program that logs each command it is asked and runs the pinned sluice
- **THEN** the program logged no `--version` and no `submit`, sluice's entry is of `train/a` by name to `main`, and the branch lands (203, C.6)

### Requirement: sluice takes a base into a base place's branch by name

The sluice profile SHALL answer take by one `submit` ask on sluice host's socket naming the repository as its folder, the base place's branch as its branch and the base as its head, read as any submit's answer; and read-taken from sluice's records of the branch, the newest entry whose `from.head` is the base, with its words, its files and its `head` as the revision a conflict is found at, running no `sluice inbox` for it (99, 112, 117, 124, 125, 212, C.6; sluice 124).

#### Scenario: A take asked of sluice host

- **WHEN** the profile takes `main` into `train/x` through a stand-in sluice host that answers the submit with entry 12 waiting and logs every ask
- **THEN** the stand-in logged one `submit` ask naming the repository as its folder, `train/x` as its branch, `main` as its head, `local`, `no_wait` and `json`, no `sluice` command ran, and take answers entry 12 waiting with `main` as its branch and `train/x` as its target

#### Scenario: A base taken into a base place's branch over a scratch repository

- **WHEN** the pinned sluice lands `main` and `train/*` of a scratch repository with a stand-in origin, flume opens `train/a` from `main`, a change lands on `main`, and flume takes `main` into `train/a` and reads it until it is decided, no sluice command of the test's or flume's stepping the queue
- **THEN** sluice's host process landed the take on `train/a` with no worktree on it anywhere, `train/a` on the stand-in origin holds `main`'s new revision, flume read the landing from sluice's records of `train/a` with no `sluice inbox` run for it, and read-submission of `train/a` gives no submission (14, 202, 212)

#### Scenario: A take in conflict over a scratch repository

- **WHEN** the pinned sluice lands `main` and `train/*`, a fix lands a change to `README.md` on `train/a`, another change to `README.md` lands on `main`, and flume takes `main` into `train/a` and reads it until it is decided
- **THEN** read-taken gives it in conflict on `README.md` at `main`'s revision, the entry's `head`, with sluice's words, and `train/a` stands where it stood (112, 212)

## ADDED Requirements

### Requirement: sluice host takes flume host's claim of a place's worktree and its release

The sluice profile SHALL claim a place's worktree by one `claim` ask on sluice host's socket, naming the place's location as its worktree, its branch, and the socket that flume host serves. It SHALL release that claim by one `release-claim` ask naming the worktree and the same socket. Each SHALL answer taken on sluice host's `ok`, and refused with sluice host's words on its `error` or where no sluice host answers (`a-worktree-names-its-one-submitter`).

#### Scenario: A claim and its release name flume host's socket

- **WHEN** the unit test `a_claim_and_its_release_name_flume_hosts_socket` claims a place's worktree on `fix/one` and then releases it, through a stand-in sluice host that answers `ok` and logs every ask
- **THEN** the stand-in logged a `claim` naming the place's location, `fix/one` and the socket the profile was built with as flume host's, then a `release-claim` naming the same worktree and socket, and each was answered taken

#### Scenario: A claim refused in sluice host's words

- **WHEN** the unit test `a_claim_sluice_host_refuses_is_refused_in_its_words` claims a worktree through a stand-in sluice host that answers each ask with an `error`, and then through a socket that no sluice host serves
- **THEN** the first is refused in the stand-in's words, and the second is refused naming the socket

### Requirement: A submit sluice refuses as claimed is refused in sluice's words

Where sluice host answers a submit with sluice's `claimed` refusal, its code 7 and an error document of kind `claimed`, the sluice profile SHALL answer the submit refused with sluice's message, which names the worktree, its branch and the submitter's socket (`a-worktree-names-its-one-submitter`).

#### Scenario: A claimed refusal

- **WHEN** the unit test `a_submit_sluice_refuses_as_claimed_is_refused_in_its_words` submits a place through a stand-in sluice host that answers the submit with code 7 and sluice's `claimed` document naming the worktree, `fix/one` and a socket
- **THEN** the submit is refused, its words sluice's message naming the worktree, `fix/one` and the socket
