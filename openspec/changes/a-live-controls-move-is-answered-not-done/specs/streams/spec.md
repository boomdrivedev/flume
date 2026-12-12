## REMOVED Requirements

### Requirement: A place's stream is chosen once, at its launch

**Reason**: Its scenario "The stream a live control moves the place to" names a move done, and no live control changes a place's stream (`a-launch-fixes-what-its-place-runs`); a MODIFIED block keeps every scenario name it had, so the requirement is removed and added.

**Migration**: "A place's stream is chosen once, at its launch, and kept" holds the choice, its other scenarios in their words.

## ADDED Requirements

### Requirement: A place's stream is chosen once, at its launch, and kept

A place's stream SHALL be the launch's, else its intent's affinity's,
else the one the host names for its repository and kind, for its
repository, or for its kind, in that order, else `default`; it SHALL
be fixed at the launch and kept with where it came from, and nothing
after the launch, a live control's move among them, SHALL change it. A
launch naming a stream the host does not declare SHALL be refused
naming it, leaving nothing made (4, 8, 143, 147).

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

#### Scenario: A live control's move of the place

- **WHEN** a live control's move asks `personal` for a place of `/r` that runs in `work` from `host-repository`, over the fakes
- **THEN** the move is answered not done, and the place's later stages run in `work`, from `host-repository` (8, 143)
