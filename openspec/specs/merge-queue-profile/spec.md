# merge-queue-profile Specification

## Purpose
The merge-queue seam, Part B.6, through sluice: a place's submission
made with no wait on its verdict, its outcomes read from sluice's inbox
at the settles that follow, one round stepped at each settle that finds
it undecided, and where the base lives.

## Requirements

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

### Requirement: A submit with no answer is told from a refusal

The profile SHALL answer a submit as unanswered, with the words that were said, where no sluice host answers on its socket, where sluice host gives no answer to the ask by its bound or before the connection ends, and where sluice's error document is of the kind `unanswered`. It SHALL answer every other failure as refused, an error of the kind `internal` among them, and SHALL never read an error's message to tell the two apart (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: A submit with no answer

- **WHEN** the unit test `a_submit_with_no_answer_is_unanswered_in_its_words` submits through a stand-in sluice host that closes the connection once it has the ask, through one that answers with an error of the kind `unanswered`, and with no sluice host on the socket
- **THEN** each submit is unanswered, in the socket's or sluice's words, and no `sluice` command ran

#### Scenario: A submit refused is told by its kind

- **WHEN** the unit test `a_submit_refused_is_never_read_as_unanswered` submits through a stand-in sluice host that answers with an error of the kind `internal`, or with an `error` line, whose words say that a push went unanswered
- **THEN** each submit is refused, in those words

### Requirement: What lets go of a place runs no release command

The profile SHALL give the place profile, beside the teardown, the step that lets go of a place: `sluice release --accept-failure`, which frees what sluice holds for the place and runs no release command of the policy (`a-place-is-made-ready-only-by-its-merge-queues-equipping`).

#### Scenario: A policy that names a toolchain and a release

- **WHEN** the walkthrough `a_place_of_commands_alone_runs_no_command_of_the_policy` launches and tidies a place of commands alone, and then one of an agent, where the policy's toolchain command and its release command each write a file
- **THEN** neither file is there after the first place, and both are after the second

### Requirement: Read, base and the place's data

The profile SHALL read each branch's newest entry as "One read for every
branch asked at once" says; answer where the base lives, on the remote
`.config/sluice.toml` lands it on and the host's own branch otherwise,
with no fetch; and give the place profile the readiness, `sluice
equip <base> --at <revision> --json` with the reading of its steps, the
teardown (`sluice release`) and the base's ref, reading no `[tests]` key
for a place (9, 11, 20, 126, C.1, C.6, core.3).

#### Scenario: A queue nothing drives

- **WHEN** a place's entry waits on `main` of a scratch repository with sluice's host process run as `sluice daemon` and no `sluice run` live, and read-submission reads it with no sluice command of the test's or flume's stepping `main`
- **THEN** it reads the entry open until sluice's host process decides it, and then reads the entry landed (99, 124, 125; sluice 135)

#### Scenario: A fetch that fails

- **WHEN** the base lands on a remote that refuses the host's fetcher
- **THEN** the profile answers the remote it lives on, the fetcher answers why, and the launch is refused naming it (9, core.7)

#### Scenario: What the policy says of a place

- **WHEN** the policy at main names the moon runner, the toolchain `devenv print-dev-env` and `origin` as main's remote, and a place on main is readied at the revision R its launch read
- **THEN** the place's data is one readiness step, `sluice equip main --at R --json`, with the profile's reading of it, `sluice release` as its teardown and `origin` as the base's remote, and names no toolchain and no `moon setup` (11, 20, C.1, C.6)

#### Scenario: The steps sluice equipped with

- **WHEN** `sluice equip` answers the steps `toolchain`, `proto install` and `moon --version` passed and `moon setup` failed with its words, exiting 1
- **THEN** the reading gives those four steps in that order, each with its outcome, the last with sluice's words cut as any step's are (12, 79, C.6)

#### Scenario: An answer with no steps

- **WHEN** `sluice equip` answers a refusal with its `error.message`, or nothing the profile can read, or cannot be run
- **THEN** the reading gives one failed step, `sluice equip`, with sluice's message, its errors, or why it could not run (12, C.6)

### Requirement: A base sluice lands not

The profile's base SHALL answer that sluice lands no such base where
`.config/sluice.toml` names no table for the base, its own or a
pattern's, or no revision of the base holds a policy, so the core reads
the base at origin; and SHALL answer that the base lives in the host's
own branch where the base's table names no remote, sluice landing it
there (126, C.1, C.6).

#### Scenario: A base the policy names no table for

- **WHEN** base is asked of `trial`, a branch made from main whose policy names a table for main alone
- **THEN** it answers that sluice lands no such base, and that main lives on the remote its table names (126, C.6)

### Requirement: sluice makes and removes a base place's branch

The sluice profile SHALL answer open by `sluice branch create <branch>
--from <base> --json` and close by `sluice branch delete <branch>
--into <base> --json`, each run in the repository with every
multiplexer's session stripped and `GIT_TERMINAL_PROMPT=0`: exit 0 its
answer, exit 1 a branch gone where sluice names that branch, exit 2 or
any other a refusal or a branch kept in its `error.message` (205, 206,
C.6; sluice 104, 105).

#### Scenario: A branch the policy names no table for

- **WHEN** flume opens `other/a` in a scratch repository whose policy names no table matching it
- **THEN** open answers refused with sluice's words, and no branch is made (205)

#### Scenario: A close sluice refuses

- **WHEN** flume closes `train/a` into `main` while a submission to `train/a` is still queued
- **THEN** close answers kept with sluice's words, and the branch stands (206)

### Requirement: sluice takes a base place's submission by name from the repository

The sluice profile SHALL submit a branch by name by one `submit` ask on sluice host's socket naming the repository as its folder, the base as its branch and the branch as its head, read as any submit's answer. It SHALL run no `sluice inbox` for it, reading its outcome from read-submission's entry whose `from.head` is the branch, with its words, files and `tested.on`. Its queue SHALL move by sluice's host process, with no round run by flume (99, 117, 124, 125, 133, 203, C.6; sluice 124, 135).

#### Scenario: A base place's branch over a scratch repository

- **WHEN** the pinned sluice, which takes `--head` without `--check` and records no worktree as the submitter of a branch submitted by name, lands `main` and `train/*` of a scratch repository with a stand-in origin, flume opens `train/a` from `main`, a fix cut from `train/a` is submitted to it and read until it is decided, and the base place's submission of `train/a` by name is read until it is decided, no sluice command of the test's or flume's stepping either queue
- **THEN** sluice made `train/a` at `main`'s revision on the stand-in origin, sluice's host process landed the fix on `train/a` and `train/a` on `main` with no worktree on it anywhere, flume read the landing from `sluice status` with no `sluice inbox` run for it, and closing it into `main` removed it there and on the host, no command of flume's pushing or moving a branch itself (14, 202 to 206, S110)

### Requirement: A submitted place with no agent lands by a watch's settles

Against the pinned sluice, a place submitted with no agent in it SHALL
land by sluice's host process and SHALL be read and tidied by the
settles of a caller keeping watch, with no other caller's act, no
`sluice wait` and no sluice command that moves a queue. Where that
host process ended first, the place SHALL stay submitted, flume starting
none, and SHALL land once the service manager starts it again (46, 124,
125, 208, C.6, S109; sluice 135;
the-service-manager-starts-each-resident).

#### Scenario: Settled by a watch, no agent

- **WHEN** a chore in a scratch repository delivers, its agent ends and it is submitted to the pinned sluice, whose host process runs as `sluice daemon`, its check held until the watch's first settle has read it open, and the test then runs `flume settle --every 1m` until it lands
- **THEN** no settle ran a `sluice step`, `run`, `daemon` or `wait`, the chore landed with no agent started after its code stage, and the settle after the landing tidied it (124, 208, S109)

#### Scenario: A host process started again by its service manager

- **WHEN** a chore is submitted to the pinned sluice with its check held, sluice's host process is ended while the check waits, the test then releases the check and runs `flume settle --every 1m`, then starts sluice's host process again as a service manager does, and runs `flume settle --every 1m` until the chore lands
- **THEN** the settle with no sluice host on its socket read sluice as could not read, naming the socket, ran no sluice command and left the chore submitted; once the host process ran again, with another pid, the chore landed and was tidied, and no settle ran a `sluice step`, `inbox`, `confirm` or `submit` (124, 208, S109; sluice 135; residents-ask-each-other-by-socket; the-service-manager-starts-each-resident)

### Requirement: sluice forecasts a base place's branch

The sluice profile SHALL answer forecast by asking sluice host's socket
`forecast` of the base, the branch its head and the repository its
folder and worktree, starting no program: code 0 with `conflict` null
as clear, code 2 with `conflict` as in conflict, and any other answer,
or no sluice host on the socket, as could not read with its words. The
forecast SHALL submit nothing and leave no entry in sluice's records
(203, 210, C.6; sluice 64; core.6; `flumes-reads-start-no-git-process`).

#### Scenario: A base place's branch forecast over a scratch repository

- **WHEN** the pinned sluice lands `main` and `train/*` of a scratch repository with a stand-in origin, flume opens `train/a` from `main`, a fix lands a change to `README.md` on `train/a`, and flume forecasts `train/a` onto `main`; then a change to `README.md` lands on `main` and flume forecasts again
- **THEN** the first forecast answers clear with `main`'s revision; the second answers in conflict on `README.md` with `main`'s new revision and no entry ahead; and `sluice status main --all --json` gives no submission of `train/a` after either (203, 210; sluice 64)

#### Scenario: A forecast starts no program

- **WHEN** the unit test `the_forecast_is_asked_of_sluice_host_on_its_socket_and_starts_no_sluice` gives the profile a `sluice` that is no program, and a stand-in sluice host on its socket answers a forecast in conflict on `README.md`, then the stand-in is gone and the profile forecasts again
- **THEN** the first forecast answers in conflict on `README.md` with the answer's head and base, the stand-in read the ask `forecast` naming the base, the branch as head and the repository as folder and worktree, and the second forecast could not read, naming the socket

### Requirement: sluice's forecast is read as a conflicting submission's words are

The head and the base's revision SHALL be the answer's `head` and
`onto`, the files contested its `conflict.paths`, and each entry ahead
it meets one of `conflict.with[]` named by its `id` and where it was
submitted from. The words SHALL be sluice's text form followed by the
files contested and the base's revision, as a conflicting submission's
words carry them (112, 210, C.6; sluice 65).

#### Scenario: A conflict's words

- **WHEN** the profile reads an answer with `conflict` naming `README.md` and no entry ahead, `head` `aaa111` and `onto` `c0ffee`
- **THEN** it gives the conflict with `README.md`, head `aaa111`, the base's revision `c0ffee` and no entry ahead, its words naming `README.md` and `c0ffee` in the lines a conflicting submission's words carry (112, 210)

### Requirement: A submit's decided answer is confirmed

Where sluice answers a submit with a decided entry's record, the profile
SHALL answer it with the key of the record's `delivery` where it is
owed, and SHALL confirm nothing itself: the core confirms it by that key
once it has acted on it, and until then an inbox gives it too (101, 112,
133, C.6; sluice 51; sluice record 0102).

#### Scenario: A decided answer is confirmed

- **WHEN** sluice answers the place's submit with its entry's record in conflict with an entry queued ahead
- **THEN** submit answers the conflict with the key `<id>:conflict`, the inbox collected after it gives that entry's conflict under that key, and once it is confirmed by that key the inbox gives nothing (112, 133)

### Requirement: Outcomes collected from sluice's inbox until confirmed

The profile SHALL collect a place's pending outcomes from sluice's
inbox, asked as the requirement "The inbox asked of sluice host" says,
never with `--confirm`, each with its entry's `id` and its `delivery`'s
key where owed, given again until confirmed: landed with its commit, or
failed or in conflict with sluice's `notice` as its words, a conflict's
base revision its `tested.on`; and SHALL read a withdrawal from
read-submission (99, 101, 133, C.6; sluice 51).

#### Scenario: A conflict's base revision

- **WHEN** sluice records a place's entry in conflict, tested on a base revision
- **THEN** the outcome's base is the record's `tested.on`, its words sluice's `notice`, and nothing is parsed from the notice (112)

#### Scenario: A failed entry given until it is confirmed

- **WHEN** sluice fails a submitted place's entry and the inbox is collected twice, the outcome confirmed by its key, and the inbox collected again
- **THEN** the first two collects give the failure with sluice's notice, its entry's id and the key `<id>:failed`, the confirm answers confirmed, the third collect gives nothing, and a second confirm of the key answers confirmed (101, 133)

#### Scenario: Seam scenarios against sluice

- **WHEN** the merge-queue seam's scenarios run against the profile on scratch repositories landing through the pinned sluice
- **THEN** each passes: landed is said only of an entry sluice landed, and nothing of the place is removed (101, 113)

### Requirement: An outcome confirmed by sluice host

The profile SHALL confirm an outcome by one `confirm` ask on sluice
host's socket, as `sluice confirm <key> --json` in the place asks it,
starting no sluice process and bounding its wait for each line, never
the whole answer. Code 0 and code 1, nothing owed, SHALL read as
confirmed, and any other answer, or none, as unread in its words, left
owed for the next inbox (101, 133, C.6; sluice 51;
residents-ask-each-other-by-socket;
sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change).

#### Scenario: A confirm asked of sluice host

- **WHEN** a stand-in sluice host on the profile's socket answers a confirm of `6:landed` with a line saying it waits, then code 0, and the seam's `sluice` is no program
- **THEN** the outcome is confirmed, the host was asked `confirm` of `6:landed` with the place's folder as its folder and worktree, the JSON answer and the caller's `SLUICE_AGENT`, and no sluice command ran (133)

#### Scenario: A confirm sluice host refuses, or that no sluice host answers

- **WHEN** the stand-in answers a confirm with code 1, then another with code 2 and sluice's error document, and then no sluice host answers on the profile's socket
- **THEN** code 1 is confirmed, code 2 is unread in sluice's words, no sluice host is unread naming the socket, and no sluice command ran (133)

#### Scenario: A failed submission's outcome confirmed once flume acted on it

- **WHEN** the gate fails a fix's first submission through the pinned sluice, flume sends the place back to code, and the place is settled again
- **THEN** sluice reads the failed entry's delivery `done`, and the second settle sends nothing back again (112, 133)

### Requirement: A refused outcome is held

The profile SHALL read an inbox's `refused` record, a landing the forge
refused that sluice holds, as held with its `notice` whole as its words,
or what a record with none says, owed under its key until confirmed as
any outcome is (112, 133, C.6 at boomdrivedev/blueprints `8b73d11` and
`fc4323b`; sluice 152; core.58).

#### Scenario: A refused outcome

- **WHEN** a stand-in sluice host answers the inbox with sluice `44e33d4`'s documents, a `refused` outcome of #7 under `7:refused` beside a `landed` one of #6 under `6:landed`, and `7:refused` is then confirmed
- **THEN** the inbox gives the landing and the outcome held with its `notice` whole, each with its entry's id and key, asks the inbox with no `--confirm` and confirms nothing, and the confirm asks sluice host `confirm` of `7:refused` on its socket (112, 133, C.6)

### Requirement: An outcome the profile cannot read is left owed

An outcome in a state the profile does not read, or whose outcome it
cannot read, SHALL be left owed, unconfirmed, and passed over by its
branch with words naming it (133, C.6 at boomdrivedev/blueprints
`fc4323b`; core.58).

#### Scenario: An outcome in a state flume does not read

- **WHEN** the stand-in's inbox holds a `landed` outcome under `6:landed` and one in the state `parked` under `8:parked` on `main`
- **THEN** the inbox gives the landing under `6:landed`, passes `main` over with words naming #8 and `parked`, and confirms nothing, leaving `8:parked` owed (133; core.58)

### Requirement: One read for every branch asked at once

The profile SHALL read the newest entry of each branch asked from sluice
host's socket, asking `overview` and `status <base> --all` for each base
the overview names, once for every branch of one repository asked at
once, and SHALL run no sluice command to read it; it SHALL keep each
base's records with the version the overview gave them, and ask that
base's status again only once the version moved (99, C.6;
flume-reads-sluices-records-on-sluice-hosts-socket).

#### Scenario: Every branch asked at once

- **WHEN** read-submission is asked at once of `fix/one` and `fix/two`, each submitted to the pinned sluice's main, and `fix/none`, submitted nowhere
- **THEN** the answer gives `fix/one` and `fix/two` each its own entry and `fix/none` none, and no sluice command ran for it (99, C.6)

#### Scenario: Records kept until their version moves

- **WHEN** a stand-in sluice host answers the overview and each base's status from fixtures, read-submission is asked twice, and then main's records' version moves and it is asked again
- **THEN** the overview is asked at each read, each base's status at the first, and main's alone at the third

### Requirement: read-submission reads a refused record as held

read-submission SHALL read a `refused` record of the status of a base
as held, with its `refused.words`. One that carries no `refused`, as
sluice `44e33d4` prints it, SHALL still be held, its words saying
sluice's record gives none, and never unread. No words SHALL be read
through a wait (99, C.6 at `04e5a1a`; core.6, core.13, core.58).

#### Scenario: A refused record with its words

- **WHEN** a stand-in sluice host answers the status of main with a `refused` record of the place's branch carrying `refused {words, at}`, as sluice `44e33d4`'s `report` prints it
- **THEN** read-submission gives the submission held with those words, and the stand-in's log holds no `wait` and no `status` of a number (99, C.6)

#### Scenario: A refused record without its words

- **WHEN** the stand-in answers with a `refused` record of the place's branch and one of the base place's branch `train/x` by `from.head`, each carrying no `refused`, as sluice `44e33d4`'s `status --all` prints them
- **THEN** read-submission gives each held, with words saying sluice's record gives none of the forge's words, neither unread nor passed over, and the log holds no `wait` (99, 203, C.6; core.58)

### Requirement: A settle runs no round of sluice's queue

The sluice profile's step SHALL run no sluice command and SHALL answer
that the base's queue moves on its own, whichever of sluice's ways runs
it. Of an open submission the profile SHALL ask sluice only its reads,
the inbox and read-submission, and the confirm of each outcome it acted
on, each on sluice host's socket, and SHALL start no sluice process (124,
125, C.6; sluice 135; sluice record 0093 as amended; core.6;
residents-ask-each-other-by-socket).

#### Scenario: A step over a stand-in sluice

- **WHEN** the profile's step is asked of `main` with a stand-in `sluice` first on its `PATH` that leaves a mark whenever it runs
- **THEN** it answers that `main`'s queue moves on its own, and the stand-in left no mark (125, C.6)

#### Scenario: A queue the settles never step

- **WHEN** a place's entry is submitted to `main` of a scratch repository through the pinned sluice, sluice's host process runs as `sluice daemon` and no `sluice run` is live, and the profile's step, read-submission and inbox are asked as a settle asks them until the entry is decided
- **THEN** sluice's host process lands the entry, each step answers that the queue moves on its own, and the profile ran no sluice command (124, 125, C.6; sluice 135)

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

### Requirement: Whether sluice lands a base, read with no fetch

The sluice profile SHALL say whether sluice lands a base, with no fetch
and no sluice command. It SHALL read `.config/sluice.toml` at the base
and at each remote's copy of it. Where no revision holds the policy, its
words SHALL name `.config/sluice.toml`. Where the policy names no table
for the base under `[branches]`, its words SHALL say so (126, core.15).

#### Scenario: No policy, then a policy for another branch, then one for main

- **WHEN** status names a repository that binds sluice, first with no `.config/sluice.toml`, then with one for another branch only, then with one for `main`
- **THEN** the merge queue's words name `.config/sluice.toml` at `main`, then say that it names no table for `main`, and then the merge queue is ready

### Requirement: The inbox asked of sluice host

The profile SHALL read a place's inbox by asking sluice host's socket
the `inbox` read that `sluice inbox --json` in the place asks, its
folder and worktree the place's and its caller the `SLUICE_AGENT` the
command would carry, starting no sluice process; where sluice host
gives no answer, the inbox SHALL read as could not read, for the next
settle to ask again (133, S109; sluice 135;
flume-reads-sluices-records-on-sluice-hosts-socket;
residents-ask-each-other-by-socket).

#### Scenario: The inbox asked of sluice host

- **WHEN** a stand-in sluice host on the profile's socket answers the inbox with a `landed` outcome of #6 under `6:landed`, and the seam's `sluice` is no program
- **THEN** the inbox gives the landing under `6:landed`, and the host was asked `inbox` with the place's folder as its folder and worktree, the JSON answer and the caller's `SLUICE_AGENT`, confirming nothing (133)

#### Scenario: No sluice host answers

- **WHEN** no sluice host answers on the profile's socket, and then a stand-in sluice host takes the inbox ask and closes the connection with no answer, the seam's `sluice` no program and each command it would start logged
- **THEN** each inbox is unread, the first naming the socket and the second saying sluice host closed the connection before its answer, and no sluice command ran (133, S109; residents-ask-each-other-by-socket; the-service-manager-starts-each-resident)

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

### Requirement: sluice's checks are `sluice exec <base>`

The sluice profile SHALL give a place's checks as `sluice exec <base>`,
the place's base as its one argument and no command after it, which
runs under sluice's bound the checks the base's policy requires for the
projects the worktree's head affects. It SHALL form the command with no
`sluice` command run and no ask of sluice host
(`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`).

#### Scenario: A place on a bolt

- **WHEN** the profile gives the checks of a place whose base is `bolt/a-piece`, through a stand-in sluice host that logs every ask
- **THEN** the answer is `sluice exec bolt/a-piece`, with nothing after it, the stand-in logged no ask, and no `sluice` command ran

### Requirement: The base as the copy holds it

The profile SHALL give a base where `.config/sluice.toml` lands it as
the host's copy holds it, with no call to a remote: `<remote>/<base>`
where it lands the base on a remote, the local base where it lands it
locally, and that sluice lands no such base otherwise. A tracking ref
the copy lacks SHALL be refused, naming it
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 126, C.1).

#### Scenario: Bolts read with no call

- **WHEN** a clone whose `origin` counts each `upload-pack`, its policy landing `train/*` on `origin`, has each of five bolts read as the copy holds it 100 times
- **THEN** each read gives the bolt's head at `origin/train/<bolt>` as the clone's fetch left it, and `origin` answers no call

#### Scenario: A bolt the copy lacks

- **WHEN** a bolt that origin gained after the clone's last fetch is read as the copy holds it
- **THEN** the read answers that sluice lands no such base, the copy holding no policy at the bolt's revision, and `origin` answers no call

### Requirement: The age of each copy, from sluice host

The profile SHALL give the age of each remote's copy of a repository
as the `copies` list of sluice host's `sluice/overview@1` gives it:
each remote, when its last answered fetch began and ended, and the
words of a refusal that stands. An overview with no `copies` SHALL be
answered as could not be read, naming it
(`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: The copies of a repository

- **WHEN** the stand-in sluice host's overview gives `copies` naming `origin`, begun at `2026-12-12T10:00:00Z`, ended at `2026-12-12T10:00:02Z`, with no refusal
- **THEN** the profile gives that one copy, and asked sluice host `overview` once

#### Scenario: An overview with no copies

- **WHEN** the stand-in sluice host's overview gives no `copies`
- **THEN** the profile answers could not read, naming `copies`

### Requirement: A repository's submissions and copies from one overview

The profile SHALL read a repository's submissions and its copies,
asked together, from one ask of sluice host's overview, and with no
branch asked SHALL ask no base's records
(`sluice-host-alone-fetches-and-only-when-an-act-asks`,
`flume-reads-sluices-records-on-sluice-hosts-socket`).

#### Scenario: A repository read once

- **WHEN** the stand-in sluice host's overview names `main` and `train/x` and gives `copies`, and the profile reads the repository for `fix/one`, then another repository for no branch
- **THEN** the first read gives what read-submission and copies give, asking `overview` once and then `status` of `main` and of `train/x`, and the second gives no submission and the one copy, asking `overview` alone

### Requirement: sluice's refresh is `sluice refresh`

The sluice profile SHALL give a place's refresh as `sluice refresh`, the command that has sluice host, the host's one fetcher of the repository, bring each remote's copy up, run in the place's worktree. It SHALL form it as text, asking sluice host nothing and running no `sluice` command (`the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch`, `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`).

#### Scenario: A place's refresh

- **WHEN** the unit test `a_places_refresh_is_sluice_refresh` asks the profile for the refresh of a place on `bolt/a-piece` over a stand-in sluice host that logs every ask
- **THEN** the answer is `sluice refresh`, the stand-in logged no ask, and no `sluice` command ran

### Requirement: Where sluice lands a base is read with no call

The sluice profile SHALL say where a base lives from the policy as the host's copy holds it, with no git process, no call to a remote and no `sluice` command: the remote its table names, the host's own branch where it names none, that sluice lands no such base, or why the policy could not be read (`sluice-host-alone-fetches-and-only-when-an-act-asks`, point 10).

#### Scenario: Where each base lives, with no call

- **WHEN** the unit test `where_a_base_lives_is_read_with_no_call` reads where `main`, landed on `origin`, `local`, landed in the host's refs, and `trial`, named by no table, live, in a clone whose `origin` counts each `upload-pack`, and the profile's `sluice` is no program
- **THEN** `main` lives on `origin`, `local` in the host's own branch, and sluice lands no `trial`, `origin` answers no call, and no program ran

### Requirement: Where a branch that the copy lacks lives is read from its base

The sluice profile SHALL say where a branch that the host's copy holds no ref of lives by the policy of the base that it is opened from, with no call to a remote (`a-launch-granted-again-starts-from-its-base`).

#### Scenario: A branch of no ref

- **WHEN** the unit test `where_a_base_lives_is_read_with_no_call` asks where `train/spring` and `gone`, branches of no ref, live when opened from `main`, whose policy lands `train/*` on `origin`
- **THEN** `train/spring` lives on `origin`, and sluice lands no `gone`

### Requirement: sluice's conflict names its entries, and an entry is read by its id

The sluice profile SHALL read a conflict record's entries from its
`conflict.with[]`, each by its `id` and what submitted it, its
`from.head`, else its `from.worktree`, on read-submission, read-taken,
a submit's decided answer and the inbox's outcomes. It SHALL answer
read-entry from sluice host's status of the branch, kept by its version
as read-taken keeps it: the record whose `id` is the one asked, none
where there is none (112, 203, C.6; sluice 65).

#### Scenario: A record contested by entries ahead

- **WHEN** the unit test `a_conflict_records_entries_are_read_with_what_submitted_each` reads a record in `conflict` whose `conflict.with[]` names entry 7 from the worktree `unit/x` and entry 9 from the head `unit/y`, and one whose `with[]` is empty
- **THEN** the first gives the conflict with entry `7` from `unit/x` and entry `9` from `unit/y`, its words naming both, and the second gives none (112, 203)

#### Scenario: An entry read by its id from sluice host's status

- **WHEN** the unit test `an_entry_is_read_by_its_id_from_sluice_hosts_status` asks read-entry of entry 7 of `main` through a stand-in sluice host whose status of `main` holds entry 7 landed as `e5e5` from the head `bolt/x`, then of entry 8, which it holds not
- **THEN** the first gives entry 7 landed with commit `e5e5`, its branch `bolt/x`, the second gives none, and no `sluice` command ran (203, C.6)

### Requirement: A take is read by its id as the newest take is

The sluice profile SHALL answer read-take from the records read-taken
reads, the entry's `head` the revision its conflict is found at. It SHALL
give none only where those records hold a later number than the one
asked. Otherwise it SHALL say it could not read the take, since sluice's
fetch of a branch's records can put back those from before the entry's
own write (99, 203, 212).

#### Scenario: A take found in conflict as sluice took it in

- **WHEN** the unit test `a_take_is_read_by_its_id_as_the_newest_is_and_gone_only_past_a_later_entry` reads entry 443 of `train/x`, a take of `main` in `conflict` whose record has no `tested`, by read-taken and by read-take
- **THEN** both give its conflict at the entry's `head`, and read-entry gives it with no revision (203, 212)

#### Scenario: A take the records lack

- **WHEN** the same test reads by read-take entry 442, which the records of `train/x` lack while they hold 443, then entry 444 of `train/x`, of a branch at version 0 with no entry and of a branch the overview does not name
- **THEN** the first gives none, and each other could not be read, naming #444 (212)

### Requirement: A repository's read for status ends at its bound

The profile's read of a repository for status SHALL end at the moment it is given, whatever number of lines and asks it takes. Every other ask SHALL wait 60 seconds at most for each line, the whole of a change's answer unbounded (`sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change`). Each ask SHALL bound its connect as it bounds a line, so a sluice host that takes no connection holds none.

#### Scenario: An overview not answered

- **WHEN** the unit test `a_repositorys_read_ends_at_its_bound` reads a repository, its bound 300 milliseconds away, from a stand-in sluice host that answers the hello and not the overview, then from one that answers the overview and not a base's status, then from a socket whose backlog is full
- **THEN** each read ends within a second, its words naming sluice host, and the bound wherever it waited: at the full backlog too on Linux, where macOS refuses the connect at once

### Requirement: The profile keeps a repository's last whole read

The profile SHALL keep, in its process, each repository's last read that sluice host answered whole, a settle's among them: the overview with the records of every base it names, and when it was read. A read for status that sluice host does not answer whole in time SHALL give that read, with its time and why, never a part of one read beside a part of another. A read of the copies alone SHALL give the last overview (`a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`).

#### Scenario: Last read by a settle, then silence

- **WHEN** the unit test `a_repository_is_given_as_last_read_whole` reads a branch's submission as a settle does, has the stand-in sluice host answer a new overview but none of its bases' status, and reads the repository for status
- **THEN** the read gives the submission and the copies of the first read, with the first read's time and words that name the status not answered, and once the stand-in answers again the read is the new one with no such time

### Requirement: A halt ends each ask of sluice host

The profile SHALL take its process's halt. Once the halt is set, each ask of sluice host's socket that waits, for its connect, its hello, a line or a write, SHALL end within a second as a halted call, and each later ask SHALL end so before it connects. The subscription SHALL end at the resident's stop wherever it waits, its connect and its hello among them. A process with no halt to give SHALL ask as before (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: Each ask halted

- **WHEN** the unit test `a_halt_ends_each_ask_of_sluice_host` makes a read, a submit, a claim, a confirm and a forecast of a stand-in sluice host that answers the hello alone, and sets the halt
- **THEN** each call ends halted within a second, and a read made after the halt ends halted and the stand-in logs no connection for it

#### Scenario: The subscription stopped at its hello

- **WHEN** the unit test `a_stop_ends_the_subscription_at_its_hello` holds a subscription to a stand-in that takes the connection and answers nothing, and stops it
- **THEN** the hold ends within a second

### Requirement: A merge queue that answers no hello counts as away

The subscription SHALL count the merge queue as reached once it answers flume's
hello, and as away where nothing takes the connection or no answer to the hello
comes within its bound: one that hangs answers no ask of a settle either
(`flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: A merge queue that takes connections and says nothing

- **WHEN** the unit test `a_hello_with_no_answer_counts_the_merge_queue_as_away` holds a subscription to a stand-in that takes the connection and answers nothing, and then to one that answers the hello
- **THEN** the merge queue counts as away after the first, and as reached after the second

### Requirement: sluice's submit ask carries the priority

The sluice profile SHALL name the priority it is given as `priority` in the `submit` ask of a place, of a base place by name and of a take, zero included, and SHALL change none (`a-submission-carries-its-places-priority`).

#### Scenario: Three submits

- **WHEN** the unit test `a_submit_names_its_places_priority` submits a place at 5, a base place by name at 0 and a take at -3 through a stand-in sluice host that logs every ask
- **THEN** the asks hold `priority` 5, 0 and -3

### Requirement: An entry's head and priority are read from sluice's record

The sluice profile SHALL give a submission's head and priority from its record's `head` and `priority`, wherever it reads one, and none for each that the record does not hold (`a-submission-carries-its-places-priority`).

#### Scenario: A record with both, and an old one

- **WHEN** the unit test `a_record_gives_its_head_and_priority` reads a record with `head` and `priority` 4, and one with neither
- **THEN** the first gives both, and the second gives none of either

### Requirement: A pull request is read by sluice's status of it

The sluice profile SHALL read a request by one `submit` ask with `status` and `json`, which submits nothing. A state of `closed`, `landed`, `failed` or `conflict`, a `draft` of true, or a `not_found` error SHALL be not held, with words naming it. Any other state SHALL be held, and any other answer SHALL be one that could not be read (`residents-ask-each-other-by-socket`).

#### Scenario: Each answer

- **WHEN** the unit test `a_request_is_read_by_sluices_status_of_it` has a stand-in sluice host answer the ask with an open request, a draft, a closed one, a `not_found` error and an internal error
- **THEN** the first is held, the next three are not held with words naming the pull request and why, the last could not be read, and each ask held `status` true and no `no_wait`

#### Scenario: Another pull request

- **WHEN** the same test has the stand-in answer with another pull request's number
- **THEN** the request asked for is not held, with words naming both

### Requirement: The hold on a branch is read from sluice's status of it

The sluice profile SHALL give a waiting submission its hold from the `key_held` of its branch's status: `check`, `file` and `since`, where `ids` or `told` names the entry. It SHALL give none where neither names it, where `key_held` is absent or null, or where a field of it cannot be read, and the submission SHALL then read as it does with no hold (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `flume-reads-sluices-records-on-sluice-hosts-socket`).

#### Scenario: Each entry of a held branch

- **WHEN** the unit test `a_held_branchs_entries_give_its_check_and_file` reads, from a stand-in sluice host, a status whose `key_held` has entry 5 in `ids`, 6 in `told` alone and 7 in neither
- **THEN** 5 and 6 give the hold with its check, file and since when, 7 gives none, and all three read waiting

#### Scenario: An older or a broken status

- **WHEN** the same test reads a `key_held` with no `told`, one that is null and one with no `file`
- **THEN** the first gives the hold for the entries in `ids`, and the other two give each submission with no hold

### Requirement: sluice's notice of a hold is given with its check and file

The sluice profile SHALL give an inbox's record that waits under a delivery key `<id>:held-<start>` as the notice of a hold, owed under that key, with the check and the file of the branch's `key_held` that began at `<start>`. It SHALL parse nothing from the notice's words (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A notice and a landing

- **WHEN** the unit test `a_holds_notice_is_given_with_its_check_and_file` has a stand-in sluice host answer the inbox with #5 `landed` under `5:landed` and #6 `waiting` under `6:held-20261222T101500Z`, and the branch's status with that hold, and then confirms the second key
- **THEN** the inbox gives the landing and the notice with its check, file and since when, passes no branch over, and the confirm asks sluice host `confirm` of `6:held-20261222T101500Z`

### Requirement: A notice whose hold the status does not give

Where the branch's status was read and gives no hold that began at the notice's start, the hold has ended, and the profile SHALL leave the notice out of the inbox's answer. Where the status could not be read, it SHALL leave the notice owed and pass its branch over with words (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Ended, and unread

- **WHEN** the unit test `a_notice_whose_hold_ended_is_left_out` has the stand-in answer the inbox with #6 waiting under a hold's key, first beside a status with no `key_held`, then beside one that sluice host refuses
- **THEN** the first inbox gives no outcome and passes nothing over, the second passes the branch over with words naming #6, and neither confirms anything

### Requirement: A submit says whose submission it is

Each submit of a place SHALL name the submission it asks for: the place by its id in the stores; its launch, by its lease's launch and number, or else by the id its caller gave, if any; and the submission's number in its place. The number SHALL be the one that `SubmissionQueued` holds for it, and a submission asked again with no answer recorded SHALL carry the same one (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: Whose the submissions of three places are

- **WHEN** the engine's scenario "launch offers: a submit names its place by the store's id, and its launch" submits a place under lease 3 of `launch-a`, one launched with the id `unit-7f3a`, and one with none
- **THEN** each submit names the place's id in the store and the number 1, the first with the launch and its lease, the second with its id and no lease, and the third with neither

#### Scenario: Asked twice, its first answer lost

- **WHEN** the test `a_submission_asked_twice_carries_one_number` has a place's first submission refused, ends flume host while the merge queue has the second and gave no answer, and starts flume host again
- **THEN** the submits carry the numbers 1, 2 and 2, and `SubmissionQueued` holds 2

### Requirement: sluice's submit ask names the submission as launch

The sluice profile SHALL name the submission in the `submit` ask of a place, and of a base place by name, as `launch`, an object of `launch_id`, `place_id`, `lease_number`, `launch_event_number` and `submission_number`. `launch_id` SHALL be null where the place has none, `lease_number` where it has no lease, and `launch_event_number` always. A take is no submission of its place, so its ask SHALL hold no `launch`.

#### Scenario: By hand, under a lease, and a take

- **WHEN** the unit test `a_submit_names_whose_submission_it_is_and_a_take_none` submits a place of no launch id, one with an id and a base place by name under a lease, and takes a base in, through a stand-in sluice host that logs every ask
- **THEN** each submit's `launch` holds the five fields, with null for each that the place lacks, and the take's ask holds no `launch`

### Requirement: A place follows the entry that the answer names

A place SHALL take as its submission the entry that the answer to its submit names, an earlier one that is given back among them. The sluice profile SHALL read the commit that the submission has from the answer's `head_revision`. An answer with neither `submission_id` nor `head_revision` SHALL be read as one of the head asked for.

#### Scenario: The entry that the answer names

- **WHEN** the unit test `a_submit_follows_the_entry_that_the_answer_names` has a stand-in sluice host answer with entry 4 under an earlier `submission_id`, at the head asked for, at another, and with neither field, to a submit and to a take
- **THEN** each answer gives entry 4, and the second submit's alone is another commit's

### Requirement: A number used for another commit is passed over

Where the merge queue has a submission's number for another commit than the branch's head, flume SHALL ask again under the next number, and `SubmissionQueued` SHALL hold the number that was taken. After 20 such numbers the place SHALL wait on its caller with words that say so. An open entry that a cut-off submit made of an earlier commit SHALL not be the place's submission, and a landed one SHALL end the place's work only where its base holds each change of the branch.

#### Scenario: A commit made after a submit that a stop cut off

- **WHEN** the test `a_commit_after_a_cut_off_submit_is_submitted_under_the_next_number` stops flume host after the merge queue made a submit's entry, adds a commit to the branch, and starts flume host again, once with the entry queued and once with it landed
- **THEN** the submits carry the numbers 1, 1 and 2, the place's submission has the new commit, `SubmissionQueued` holds 2, and the place is live

### Requirement: A cut-off submit's entry waits for a head that cannot be read

While the branch's head cannot be read, flume SHALL submit nothing and end nothing for an entry that a cut-off submit made, and SHALL read both again at the next settle. A branch that is gone has no later commit, and its landed entry SHALL end the place: a base place's branch that its remote no longer holds, or of which no ref is left, and any other place's that somebody removed.

#### Scenario: The head unread after a submit that a stop cut off

- **WHEN** the engine's scenario "submit: the landing of a submit that a stop cut off" adds a commit after such a submit, whose entry has landed, and settles three times while git gives no head of the branch, then once it does
- **THEN** the place stays live with nothing submitted while the head is unread, flume's log says once what it waits on, and the next settle submits the new commit

#### Scenario: A base place's branch gone after its landing

- **WHEN** the engine's scenario "submit: a base place's landing after a submit that a stop cut off" settles three times while the branch cannot be read, then once with the branch gone: from its remote, from every ref of the host's copy, or from the repository that alone had it
- **THEN** the base place stays live while the branch cannot be read, and the next settle ends it landed with no other submit

#### Scenario: A place's branch removed after a submit that a stop cut off

- **WHEN** the engine's scenario "submit: the landing of a submit that a stop cut off ends the place" removes the branch of a place whose cut-off submit made an entry that has landed, and settles once
- **THEN** the place ends landed with no other submit

### Requirement: sluice's submit ask carries the subject

The sluice profile SHALL name the subject that a submission is given as the one line of `subject` in its `submit` ask, as given, for a place's worktree and for a base place's branch by name alike. It SHALL leave `subject` out where it is given none, as for a base place launched with no title and for a take (`a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict`).

#### Scenario: A subject, and none

- **WHEN** the unit test `a_submit_names_its_subject_and_a_take_none` submits a place under `feat: a place keeps its launch`, submits a base place by name under `chore(bolt): people sign in with a passkey`, submits a base place by name with no subject and takes its base, through a stand-in sluice host that logs every ask
- **THEN** the first two asks hold `"subject": ["feat: a place keeps its launch"]` and `"subject": ["chore(bolt): people sign in with a passkey"]`, and the others hold no `subject`

#### Scenario: The landing's line in the pinned sluice

- **WHEN** the tools test `a_landing_names_its_places_subject` lands a place submitted under `feat: a place keeps its launch` through the pinned sluice
- **THEN** the first line of the landing commit holds that subject

#### Scenario: A base place's line in the pinned sluice

- **WHEN** the tools test `a_base_places_branch_over_a_scratch_repository` lands `train/a` on main, submitted by name under `chore(bolt): people sign in with a passkey`, through the pinned sluice
- **THEN** the first line of the landing commit on main holds that subject

### Requirement: sluice withdraws a submission by its number on its base

The profile SHALL ask withdraw of sluice host on its socket, as `sluice withdraw <id> --branch <base> --as operator --json` run in the repository asks it, and start no `sluice`. It SHALL read the state `withdrawn` as withdrawn, and an answer that is `asked` as asked. Where sluice refuses, it SHALL read the entry by its id: one that left the queue is decided, and any other answer is refused, in sluice's words.

#### Scenario: The ask and its answers

- **WHEN** the unit test `a_withdraw_is_asked_of_sluice_host_on_its_socket` withdraws entry 7 of `main` through a stand-in sluice host that answers in turn `withdrawn`, `withdrawn` with `already`, and `landing` with `asked`
- **THEN** each ask is `withdraw` with the repository's folder, the number 7, `main`, `operator` and `json`, with no caller; the answers are withdrawn, withdrawn and asked; and no `sluice` was started

#### Scenario: Refusals

- **WHEN** the unit test `a_withdraw_sluice_refuses_is_read_from_its_record` has the stand-in host refuse the withdraw with code 2, once where its record gives entry 7 landed and once where it gives it waiting, and asks once where no sluice host answers
- **THEN** the first is decided, the second is refused in sluice's words, and the third is refused naming the withdraw

### Requirement: What the subscription heard answers a settle

The sluice profile SHALL keep the last overview that its subscription heard of each repository, and SHALL give what it holds of a branch from it. Where no base of it names the branch, the profile SHALL answer none and ask sluice host nothing. Else it SHALL ask only `status <base> --all`, once for each version of a base. Where the subscription ended or does not follow the repository, nothing SHALL be heard (`flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: Heard, moved and ended

- **WHEN** the unit test `a_heard_overview_answers_a_settle` has a stand-in sluice host send an overview of 700 bases with `fix/one` queued on `main`, asks what is heard of `fix/one` twice and of `fix/none`, sends one where `main`'s version moved, asks again, and ends the subscription
- **THEN** the stand-in logs `status` of `main` once for each of the two versions and no `overview`, `fix/none` reads as none with no ask, and after the end nothing is heard

### Requirement: An overview from before flume's own ask is not heard

After a submit, a take, a withdrawal, a push again, an open or a close, whatever sluice host answered, the profile SHALL hear nothing of that repository until sluice host answered an `overview` that flume asked for since. Of two overviews, the one whose versions are later SHALL stand.

#### Scenario: A late overview after a submit

- **WHEN** the unit test `an_overview_from_before_a_submit_is_not_heard` submits `fix/one` to a stand-in sluice host, sends on the subscription an overview from before the submit, reads the branch, and sends that overview once more
- **THEN** the read asks `overview` and gives the new entry, the overview sent again changes nothing, and the next read hears the entry with no `overview` asked
