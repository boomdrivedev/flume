## MODIFIED Requirements

### Requirement: A place's stream is chosen once, at its launch

A place's stream SHALL be the launch's, else its intent's affinity's,
else the one the host names for its repository and kind, for its
repository, or for its kind, in that order, else its drive's own
stream where an attachment of the host names its drive, else
`default`; it SHALL be fixed at the launch and kept with where it came
from. A launch naming a stream that is none of the host's streams
SHALL be refused naming it, leaving nothing made (4, 8, 143, 147).

#### Scenario: Each source in its order

- **WHEN** the host names `stream = "work"` for `[repos."/r"]` and `stream = "personal"` for `[kinds.chore]`, and chore@1 is launched in `/r` naming no stream and no intent with an affinity
- **THEN** the place runs in `work`, from `host-repository`, since the repository's word comes before the kind's (143)

#### Scenario: The launch's stream

- **WHEN** the same launch names `--stream personal`
- **THEN** the place runs in `personal`, from `launch` (143)

#### Scenario: An undeclared stream

- **WHEN** the engine scenario `an_undeclared_stream` attaches the host to `drv-a`, named `vpp`, and a launch of `drv-a` names `--stream nightly`, which the host does not declare and no attached drive's stream is named
- **THEN** the launch is refused naming `nightly`, and nothing is made (4)

#### Scenario: The stream fixed at the launch

- **WHEN** the host's configuration moves `/r` to `personal` while a place of `/r` runs in `work`
- **THEN** the place's later stages still run in `work`, and a place launched after runs in `personal` (8, 143)

#### Scenario: A later place of an intent

- **WHEN** an intent's affinity stands in `personal` and a launch of the intent in `/r`, whose host's word is `work`, names no stream
- **THEN** the place runs in `personal`, from `intent` (143, 147)

#### Scenario: A place of an attached drive

- **WHEN** the engine scenario `a_place_of_an_attached_drive` attaches the host to the drive `drv-a`, named `vpp`, declares no stream, and launches one fix naming `drv-a` and one naming no drive
- **THEN** the fix of `drv-a` runs in `vpp`, from `drive`, and the other in `default`, from `default`; status gives each with where it came from in the JSON form, and the unit test `a_drives_stream_line` gives the person's form as `stream vpp (from drive)` (143)

#### Scenario: The host's word over the drive's

- **WHEN** the engine scenario `the_hosts_word_over_the_drives` attaches the host to `drv-a`, named `vpp`, has the host name `stream = "work"` for the fix's repository, and launches a fix naming `drv-a`
- **THEN** the fix runs in `work`, from `host-repository` (143)

## ADDED Requirements

### Requirement: Each attached drive has a stream of its own

While an attachment of the host names a drive, the host's streams SHALL
hold a stream of that drive's own, named by the drive's name as the
attachment gives it. The drive's id SHALL name it where the drive has
no name, or where another drive that an attachment names has the same
name. Status, the list, an open by a session's name and the capacity
the host sends SHALL read it as one of the host's streams
(`an-attached-drives-places-run-in-a-stream-of-the-drives-own`).

#### Scenario: Two drives, each its stream

- **WHEN** the engine scenario `each_attached_drive_has_its_stream` attaches the host to `drv-a`, named `vpp`, and `drv-b`, named `atlas`, and the host declares no stream
- **THEN** status's streams are `atlas`, `default` and `vpp`, and an open of the session `vpp` shows the session `vpp`, from `stream-name`, under the title `vpp`

#### Scenario: Two drives of one name

- **WHEN** the same scenario attaches the host to `drv-a` and `drv-b`, each named `vpp`, and to `drv-c`, which has no name
- **THEN** status's streams are `default`, `drv-a`, `drv-b` and `drv-c`

### Requirement: A drive's stream takes the host's settings unless the host declares it

Where the host's configuration declares a stream of the drive's
stream's name, the drive's stream SHALL be that stream, with its own
settings. Otherwise the drive's stream SHALL have no settings of its
own: the host's bound alone SHALL cap it, its priority SHALL be zero,
its pool, multiplexer, view and terminal app SHALL be the host's, its
title its name, and its agents SHALL open in the session named by
the stream
(`an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place`).

#### Scenario: A drive's stream that the host does not declare

- **WHEN** the engine scenario `a_drives_stream_takes_the_hosts_settings` gives `[host] agents = 4` and `pool = "work"`, attaches the host to `drv-a`, named `vpp`, and launches a fix naming `drv-a`
- **THEN** its agent opens in the session `vpp`, from `stream-name`, on an account of `work`, and status gives `vpp` at priority zero with no bound of its own, its multiplexer from `host` and its title `vpp` from `stream-name`

#### Scenario: The host declares the drive's stream

- **WHEN** the engine scenario `a_declared_drives_stream_keeps_its_settings` declares `[streams.vpp]` with `agents = 1`, attaches the host to `drv-a`, named `vpp`, and launches two fixes naming `drv-a`
- **THEN** both fixes run in `vpp`, from `drive`, one agent runs, and the other fix waits on the host naming `vpp`'s bound of one
