## ADDED Requirements

### Requirement: A launch gives its place the drive it names

A launch MAY name a drive. Where an attachment of the host names that drive, the place SHALL take it. Where no attachment names it, or the launch names none, the place SHALL take the drive `local` (`a-places-drive-is-the-one-its-launch-names`). The core SHALL read the attached drives from the host at the launch.

#### Scenario: A drive that an attachment names

- **WHEN** a fix is launched over the fakes naming the drive `drv-a`, on a fake host whose attachments name `drv-a` and `drv-b`
- **THEN** the place's drive is `drv-a`, and the answer's place names it

#### Scenario: A drive that no attachment names

- **WHEN** a fix is launched over the fakes naming the drive `drv-z`, on a fake host whose attachments name `drv-a`
- **THEN** the place's drive is `local`, and the answer's place names `local`

#### Scenario: No drive

- **WHEN** a fix is launched over the fakes naming no drive, on a fake host whose attachments name `drv-a`
- **THEN** the place's drive is `local`

### Requirement: A place keeps its drive

A place SHALL keep the drive its launch gave it for its whole life, in its document beside its trace, and nothing after the launch SHALL change it. A document of a place of `local` SHALL hold no drive, and SHALL read as `local`.

#### Scenario: The drive after a restart

- **WHEN** a fix is launched over the fakes naming an attached drive, the fake host's attachments then name no drive, and a core built afresh over the same held state starts its next stage
- **THEN** the stage's `StageStarted` is committed in the fake store of the place's drive

#### Scenario: A place of local

- **WHEN** a fix is launched over the fakes naming no drive
- **THEN** its document holds no drive, and status gives its drive as `local`
