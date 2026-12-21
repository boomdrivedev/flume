## ADDED Requirements

### Requirement: Status names each start a stream's count holds

Status SHALL give each stream's live starts, each with its place, its
stage, its number and the label it started under, from the same read
as the stream's agents running, which SHALL be their number. The
person's form SHALL name each start under its label's line, a label the
stream gives no share on a line of its own, and the rest under `no
label`. An ended agent SHALL hold no start in any list (56, 70, 180).

#### Scenario: A stream's count lists its starts

- **WHEN** the engine scenario `a_streams_count_lists_its_starts` runs six agents in `work`, bounded at six and owing `operation` one, two of them deploys labelled `operation` by the selector of `match = { kind = "deploy" }` and four research places of no label
- **THEN** `work` gives six running and six starts, the two deploys under `operation` and the four research places with no label, in the JSON form's `starts`; and the unit test `a_streams_starts_under_its_labels` gives the person's form as six names, two under `label operation` and four under `no label: 4 agents running`, and a label the stream gives no share as `label nightly, which the stream gives no share` (56, 70, 180)

#### Scenario: Quiet ends hold nothing

- **WHEN** the engine scenario `quiet_ends_hold_nothing` ends three fixes' code short for quiet in `work`, one agent let go when its kept-open hour passes and its place then held, one stopped while kept open and its place then held, and one let go and its place then dropped, while a fourth fix works on
- **THEN** `work` gives one running and the fourth fix's start alone, a stop of each held place is refused for having no live agent, and status gives neither an agent (43, 56, 70)

## MODIFIED Requirements

### Requirement: A place's stream is chosen once, at its launch, and kept

A place's stream SHALL be the launch's, else the host's selectors' in
their one order, else its attached drive's own, else `default`. No
record another place wrote SHALL choose it, and a place flume launches
for another place SHALL take its stream by the same order, copying
none. It SHALL be fixed at the launch and kept with where it came from,
and no edit of the selectors SHALL change it. A launch naming none of
the host's streams SHALL be refused naming it, leaving nothing made (4,
8, 143).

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

#### Scenario: A talk of a base intent a fix started

- **WHEN** the engine scenario `a_talk_of_a_base_intent_a_fix_started` has the host's selectors give `stream = "talks"` by `match = { kind = "research" }` and `stream = "build"` by `match = { repository = "/r" }`, launches a fix of `/r` on `main` naming no stream and no intent, and then a research place of the same base intent naming no stream
- **THEN** the fix runs in `build`, from `host-repository`, and the research place in `talks`, from `host-kind` (143, 147)

#### Scenario: A talk after one launched into build

- **WHEN** the engine scenario `a_talk_after_one_launched_into_build`, with the same selectors, launches a research place of `/r`'s base intent with `--stream build`, and then a second naming no stream
- **THEN** the first runs in `build`, from `launch`, and the second in `talks`, from `host-kind` (143, 147)

#### Scenario: A talk within the hour after a tidy

- **WHEN** the engine scenario `a_talk_within_the_hour_after_a_tidy`, with the same selectors, lands and tidies the base intent's last place, a fix in `build`, and fifteen minutes after launches a research place of the intent naming no stream
- **THEN** the research place runs in `talks`, from `host-kind` (143, 147)

#### Scenario: A fix and a place for notes take the host's order

- **WHEN** the engine scenarios `a_forecast_conflict_launches_mend` and `the_place_launched_for_a_send` launch a fix whose base place runs in `east` and a place for notes whose earlier place ran in `east`, the host's selectors giving each one's kind another stream
- **THEN** each runs in its selector's stream, from `host-kind`, and neither in `east` (143, 203)

#### Scenario: A place of an attached drive

- **WHEN** the engine scenario `a_place_of_an_attached_drive` attaches the host to the drive `drv-a`, named `vpp`, declares no stream, and launches one fix naming `drv-a` and one naming no drive
- **THEN** the fix of `drv-a` runs in `vpp`, from `drive`, and the other in `default`, from `default`; status gives each with where it came from in the JSON form, and the unit test `a_drives_stream_line` gives the person's form as `stream vpp (from drive)` (143)

#### Scenario: The host's word over the drive's

- **WHEN** the engine scenario `the_hosts_word_over_the_drives` attaches the host to `drv-a`, named `vpp`, has the host's selector for the fix's repository give `stream = "work"`, and launches a fix naming `drv-a`
- **THEN** the fix runs in `work`, from `host-repository` (143)

#### Scenario: A live control's move of the place

- **WHEN** a live control's move asks `personal` for a place of `/r` that runs in `work` from `host-repository`, over the fakes
- **THEN** the move is answered not done, and the place's later stages run in `work`, from `host-repository` (8, 143)
