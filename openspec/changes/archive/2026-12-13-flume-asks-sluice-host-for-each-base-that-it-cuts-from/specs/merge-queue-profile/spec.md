## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Where sluice lands a base is read with no call

The sluice profile SHALL say where a base lives from the policy as the host's copy holds it, with no git process, no call to a remote and no `sluice` command: the remote its table names, the host's own branch where it names none, that sluice lands no such base, or why the policy could not be read (`sluice-host-alone-fetches-and-only-when-an-act-asks`, point 10).

#### Scenario: Where each base lives, with no call

- **WHEN** the unit test `where_a_base_lives_is_read_with_no_call` reads where `main`, landed on `origin`, `local`, landed in the host's refs, and `trial`, named by no table, live, in a clone whose `origin` counts each `upload-pack`, and the profile's `sluice` is no program
- **THEN** `main` lives on `origin`, `local` in the host's own branch, and sluice lands no `trial`, `origin` answers no call, and no program ran
