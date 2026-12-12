## ADDED Requirements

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
