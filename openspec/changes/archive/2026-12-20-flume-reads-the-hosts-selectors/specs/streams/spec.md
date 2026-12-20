## MODIFIED Requirements

### Requirement: A place's stream is chosen once, at its launch, and kept

A place's stream SHALL be the launch's, else the host's selectors' in
their one order, else its attached drive's own, else `default`. No
record another place wrote, its intent's affinity among them, SHALL
choose it. It SHALL be
fixed at the launch and kept with where it came from, and nothing after
the launch, a live control's move among them, SHALL change it. A launch
naming none of the host's streams SHALL be refused naming it, leaving
nothing made (4, 8, 143).

#### Scenario: Each source in its order

- **WHEN** the host's selectors give `stream = "work"` for `match = { repository = "/r" }` and `stream = "personal"` for `match = { kind = "chore" }`, and chore@1 is launched in `/r` naming no stream
- **THEN** the place runs in `personal`, from `host-kind`, since the kind's selector comes before the repository's (143)

#### Scenario: The launch's stream

- **WHEN** the same launch names `--stream work`
- **THEN** the place runs in `work`, from `launch` (143)

#### Scenario: An undeclared stream

- **WHEN** the engine scenario `an_undeclared_stream` attaches the host to `drv-a`, named `vpp`, and a launch of `drv-a` names `--stream nightly`, which the host does not declare and no attached drive's stream is named
- **THEN** the launch is refused naming `nightly`, and nothing is made (4)

#### Scenario: A selector's undeclared stream

- **WHEN** the host's selector of `match = { kind = "chore" }` gives `stream = "nightly"`, which the host does not declare, and chore@1 is launched naming no stream
- **THEN** the launch is refused naming `nightly` and the selector `{ kind = "chore" }`, and nothing is made (4)

#### Scenario: The stream fixed at the launch

- **WHEN** the host's selectors move `/r` to `personal` while a place of `/r` runs in `work`
- **THEN** the place's later stages still run in `work`, and a place launched after runs in `personal` (8, 143)

#### Scenario: A later place of an intent

- **WHEN** an earlier place of an intent was launched with `--stream personal`, and a later launch of the intent in `/r`, whose selector gives `stream = "work"`, names no stream
- **THEN** the later place runs in `work`, from `host-repository`, and no affinity is read for its stream (143)

#### Scenario: A place of an attached drive

- **WHEN** the engine scenario `a_place_of_an_attached_drive` attaches the host to the drive `drv-a`, named `vpp`, declares no stream, and launches one fix naming `drv-a` and one naming no drive
- **THEN** the fix of `drv-a` runs in `vpp`, from `drive`, and the other in `default`, from `default`; status gives each with where it came from in the JSON form, and the unit test `a_drives_stream_line` gives the person's form as `stream vpp (from drive)` (143)

#### Scenario: The host's word over the drive's

- **WHEN** the engine scenario `the_hosts_word_over_the_drives` attaches the host to `drv-a`, named `vpp`, has the host's selector for the fix's repository give `stream = "work"`, and launches a fix naming `drv-a`
- **THEN** the fix runs in `work`, from `host-repository` (143)

#### Scenario: A live control's move of the place

- **WHEN** a live control's move asks `personal` for a place of `/r` that runs in `work` from `host-repository`, over the fakes
- **THEN** the move is answered not done, and the place's later stages run in `work`, from `host-repository` (8, 143)
