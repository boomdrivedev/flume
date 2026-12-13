# Spec Delta

## MODIFIED Requirements

### Requirement: A place's stream is chosen once, at its launch

A place's stream SHALL be the launch's, else its intent's affinity's,
else the one the host names for its repository and kind, for its
repository, or for its kind, in that order, else `default`; it SHALL
be fixed at the launch and kept with where it came from, and only a
live control's move SHALL change it after. A launch
naming a stream the host does not declare SHALL be refused naming it,
leaving nothing made (4, 8, 143, 147).

#### Scenario: Each source in its order

- **WHEN** the host names `stream = "work"` for `[repos."/r"]` and `stream = "personal"` for `[kinds.chore]`, and chore@1 is launched in `/r` naming no stream and no intent with an affinity
- **THEN** the place runs in `work`, from `host-repository`, since the repository's word comes before the kind's (143)

#### Scenario: The launch's stream

- **WHEN** the same launch names `--stream personal`
- **THEN** the place runs in `personal`, from `launch` (143)

#### Scenario: An undeclared stream

- **WHEN** a launch names `--stream nightly` and the host declares no `nightly`
- **THEN** the launch is refused naming `nightly`, and nothing is made (4)

#### Scenario: The stream fixed at the launch

- **WHEN** the host's configuration moves `/r` to `personal` while a place of `/r` runs in `work`
- **THEN** the place's later stages still run in `work`, and a place launched after runs in `personal` (8, 143)

#### Scenario: A later place of an intent

- **WHEN** an intent's affinity stands in `personal` and a launch of the intent in `/r`, whose host's word is `work`, names no stream
- **THEN** the place runs in `personal`, from `intent` (143, 147)

#### Scenario: The stream a live control moves the place to

- **WHEN** a live control's move gives a place of `/r` that runs in `work` the stream `personal` over the fakes
- **THEN** the place's later stages run in `personal`, from `control`, and a place of `/r` launched after runs in `work` (143)

## ADDED Requirements

### Requirement: Status gives each stream's pauses and drains

Status SHALL give, for each stream, each drive for which a live control paused it or drains it, with the control's id and since when, in the JSON form and the person's. A stream that no control paused or drains SHALL give none.

#### Scenario: A paused stream in status

- **WHEN** a live control pauses `work` for `local` over the fakes, and status is asked
- **THEN** the host's `streams` give `work` paused for `local` by the control's id, with the time flume host did it, and `personal` gives none
