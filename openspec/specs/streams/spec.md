# streams Specification

## Purpose
The host's named streams of work: each with its own bound, priority and
pool, a place's stream resolved once at its launch from the launch or
the host's configuration, and the queue taking stages by the stream's
priority before the place's.

## Requirements

### Requirement: A host declares its streams

The host's configuration SHALL declare streams by name, each with its
bound on agents running, the host's bound alone holding it where it
gives none, its priority, a whole number, a stream of higher priority
starting first, zero where it gives none, and its pool. The stream
`default` SHALL always stand, held by the host's bound alone unless a
`[streams.default]` table states its own. The host's bound SHALL cap
every stream's agents together (70, 143, C.7).

#### Scenario: Two streams declared

- **WHEN** the host's configuration gives `[host] max_agents = 8`, `[streams.work]` with `max_agents = 5`, `priority = 10` and `pool = "work"`, and `[streams.personal]` with `max_agents = 3`
- **THEN** the host reads three streams, `work`, `personal` and `default`, `personal` at priority zero and `default` bounded by the host's eight alone (143, C.7)

#### Scenario: No streams

- **WHEN** the host's configuration declares no stream
- **THEN** every place runs in `default`, bounded by `[host] max_agents` alone (70)

### Requirement: Status gives each place's stream and each stream's queue

Status SHALL give each place's stream and where it came from, and for
each stream of the host its agents running, its bound, its room and the
stages waiting in it in the order they would start (56, 143).

#### Scenario: A stream's part of status

- **WHEN** status is asked of a host running three agents in `work`, bounded at four, with one place waiting in it
- **THEN** the host's `streams` give `work` with three running, a bound of four, a room of one, and the waiting place, and the place's own status names `work` and where it came from (56)

### Requirement: A stream names its multiplexer, its view, its terminal app and its title

`[host]` SHALL take `multiplexer`, `view` and `terminal_app`, and
`[streams.<stream>]` the same three and `title`, a stream's over the
host's. Neither naming a multiplexer or a terminal app SHALL be the
printed command, neither naming a view `terminal`, and a stream naming
no title its name (105, 143, 186, 190, C.7).

#### Scenario: The keys and none

- **WHEN** the host's configuration gives `[host] multiplexer = "herdr"` and `terminal_app = "ghostty"`, `[streams.office]` with `terminal_app = "terminal"` and `title = "Office Herdr"`, and `[streams.personal]` with none
- **THEN** `office` reads `herdr` from `host`, the view `terminal` from `neither`, `terminal` from `stream` and `Office Herdr` from `stream`, and `personal` reads `herdr` and `ghostty` from `host`, the view `terminal` from `neither` and the title `personal` from `stream-name` (143, 186, 190)

### Requirement: The three settings' values

`multiplexer` and `terminal_app` SHALL be names and `title` a text, and
`view` SHALL be `terminal` or `app`, any other value refusing the
configuration; `[host] terminal`, the older name of `[host]
multiplexer`, SHALL refuse the configuration naming `multiplexer`
(186, 190, C.7;
`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: The word written before

- **WHEN** the host's configuration gives `[host] terminal = "herdr"`, and then `[host] terminal = "herdr"` and `multiplexer = "printed"` together
- **THEN** each is refused as `[host] terminal is now multiplexer` (C.7)

#### Scenario: A view no word names

- **WHEN** `[streams.work]` gives `view = "tab"`
- **THEN** the configuration is refused naming `streams.work`'s `view` and its two values (C.7)

#### Scenario: A title that is no text

- **WHEN** `[streams.work]` gives `title = 3`
- **THEN** the configuration is refused naming `streams.work`'s `title` (C.7)

### Requirement: Status gives each stream's display

Status SHALL give each stream's multiplexer, view, terminal app and
title, each with where it came from, and a stream's refusal where its
multiplexer or terminal app names no profile, in the JSON form and the
person's (56, 143, 186, 190; core.14).

#### Scenario: The display in status

- **WHEN** status is asked of a host whose `office` names its terminal app and title and whose `personal` names none
- **THEN** `office` gives its terminal app and title from `stream`, and `personal` the host's multiplexer and terminal app from `host`, the view from `neither` and its name as its title from `stream-name` (56, 143)

### Requirement: A stream's agents take the host's settings for the stream

A place's agents SHALL take the settings `[agents.streams.<stream>]`
gives for its stream, its own keys and the file it names, read as it
stands at each start, after the host's for the repository and kind and
for the kind and before the host's for every agent;
`[streams.<stream>]` SHALL keep its bound, priority and pool, and give
no setting (32, 143).

#### Scenario: Two streams' status lines

- **WHEN** the host's `[agents.programs.agent]` names a file giving `line = "host"` and `tui = "fullscreen"`, its `[agents.streams.work.programs.agent.settings]` gives `line = "work"`, and two fixes are launched, one in `work` and one in `default`
- **THEN** the fix in `work` is given `line = "work"` from `host-stream` and the file's `tui` from `host`, and the one in `default` the file's `line = "host"` and `tui`, each from `host` (S100, 143)

### Requirement: A bound on agents is a whole number from 1

The host's bound and each stream's SHALL each be a whole number of
agents from 1, the host's none where it gives none, and a bound of 0,
the host's or a stream's, SHALL refuse the configuration naming its
key (70, 143, C.7).

#### Scenario: A host's bound of zero

- **WHEN** the managed layer gives `[host] max_agents = 0`
- **THEN** reading the configuration is refused naming `[host] max_agents` and that it is a whole number from 1 (70, C.7)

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

- **WHEN** the engine scenario `a_drives_stream_takes_the_hosts_settings` gives `[host] max_agents = 4` and `pool = "work"`, attaches the host to `drv-a`, named `vpp`, and launches a fix naming `drv-a`
- **THEN** its agent opens in the session `vpp`, from `stream-name`, on an account of `work`, and status gives `vpp` at priority zero with no bound of its own, its multiplexer from `host` and its title `vpp` from `stream-name`

#### Scenario: Drives of any name

- **WHEN** the engine scenario `drives_of_any_name_beside_each_other` attaches the host to `drv-a`, named `Test bakery`, which the terminal knows by another name, and to `drv-b`, named `Test-bakery`, and launches a fix naming each
- **THEN** each fix's agent opens in the session of its drive's name, an open of each name shows it under that name as its title, and status gives the terminal's name for `Test bakery` alone

#### Scenario: The host declares the drive's stream

- **WHEN** the engine scenario `a_declared_drives_stream_keeps_its_settings` declares `[streams.vpp]` with `max_agents = 1`, attaches the host to `drv-a`, named `vpp`, and launches two fixes naming `drv-a`
- **THEN** both fixes run in `vpp`, from `drive`, one agent runs, and the other fix waits on the host naming `vpp`'s bound of one

### Requirement: A drive given another name keeps its running sessions

Where a drive gets another name while a place of it lives, the place SHALL keep its stream, and each agent of it, a later stage's among them, SHALL open in that stream's session. An open by that session's name SHALL show it, though the host no longer has the stream, until the place's work is over. A place launched after SHALL run in the stream of the new name (`each-place-runs-in-one-stream-that-the-host-declares`).

#### Scenario: A change across a new name

- **WHEN** the engine scenario `a_drive_given_another_name` launches a change on `vpp`, and names the drive `atlas` before its next stage
- **THEN** that stage's agent opens in `vpp`, an open of `vpp` shows it, a new fix opens in `atlas`, and once the change is dropped an open of `vpp` is refused

### Requirement: A stream states a threshold on its pool's accounts

`[streams.<stream>]` SHALL take `threshold`, a whole percent from 1 to
100 of any window of an account of the stream's pool, none where it
gives none, any other value refusing the configuration naming the key.
It SHALL be the managed layer's alone, a local layer setting it not
taken. A stream whose agents run under no account SHALL hold nothing by
it (`a-stream-may-hold-its-own-threshold-below-its-pools`,
`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).

#### Scenario: The values a threshold takes

- **WHEN** `[streams.vpp]` gives `threshold = 1`, then `threshold = 60`, then `threshold = 100`, and `[streams.weyland]` gives none
- **THEN** the host reads `vpp`'s threshold as 1, 60 and 100 in turn, and `weyland`'s as none

#### Scenario: A threshold refused

- **WHEN** `[streams.vpp]` gives `threshold = 0`, `threshold = 101`, `threshold = "60%"` or `threshold = 60.5`
- **THEN** each reading of the configuration is refused naming `[streams.vpp] threshold` and that it is not a whole percentage from 1 to 100

#### Scenario: A threshold set locally

- **WHEN** the managed layer gives `[streams.vpp] threshold = 60`, and the local layer gives `[streams.vpp] threshold = 80`
- **THEN** no key of the local layer is taken, `vpp` reads 60 from the managed layer, and status names `streams.vpp.threshold`

#### Scenario: A threshold with no pool

- **WHEN** `[streams.vpp]` gives `threshold = 60`, and neither `vpp` nor the host names a pool
- **THEN** the configuration is read, and every agent of `vpp` starts under no account

### Requirement: Status gives each stream's threshold and the accounts it holds past it

Status SHALL give each stream's threshold, none where it states none,
and each account of its pool whose reading holds it past the stream's
threshold, with the window and until when, in the JSON form and the
person's. An account held past its pool's threshold alone SHALL be
given under its pool and not under the stream
(`a-stream-may-hold-its-own-threshold-below-its-pools`,
`status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: A stream's threshold in status

- **WHEN** status is asked of a host whose `vpp` states `threshold = 60` and whose `weyland` states none, both on the pool `weyland` stating a threshold of 90, work-1's fresh reading giving its `five_hour` window 65% used, resetting at 17:00, and work-2's 40% used
- **THEN** the JSON form gives `vpp` its `threshold` 60 and its `past` holding work-1 with `five_hour` and 17:00, and gives `weyland` neither; the person's form gives under `vpp` `threshold 60% on the pool weyland` and `work-1 past it in five_hour until <its reset>`; and the pool's work-1 gives no `past its threshold` line

### Requirement: Status gives each stream's pauses and drains

Status SHALL give, for each stream, each drive for which a live control paused it or drains it, with the control's id and since when, in the JSON form and the person's. A stream that no control paused or drains SHALL give none.

#### Scenario: A paused stream in status

- **WHEN** a live control pauses `work` for `local` over the fakes, and status is asked
- **THEN** the host's `streams` give `work` paused for `local` by the control's id, with the time flume host did it, and `personal` gives none

### Requirement: A place's stream is chosen at its launch, and only a move changes it

A place's stream SHALL be the launch's, else the host's selectors' in
their one order, else its attached drive's own, else `default`. No
record another place wrote SHALL choose it, and a place flume launches
for another place SHALL take its stream by the same order, copying
none. It SHALL be kept with where it came from, and changed by a live
control's move alone. A launch naming none of the host's streams SHALL
be refused naming it, leaving nothing made (4, 8, 143).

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

- **WHEN** the engine scenario `a_live_controls_move_of_the_place` has a live control's move ask `personal` for a place of `/r` that runs in `work` from `host-repository`, over the fakes, and then the host's selectors give `/r` the stream `east`
- **THEN** the move is answered done, and the place's later stages run in `personal`, from `move`, naming the control, and not in `east` (8, 143)

### Requirement: Status names each start a stream's count holds

Status SHALL give each stream's live starts, each with its place, its
stage, its number and the label it started under, from the same read
as the stream's agents running, which SHALL be their number. The
person's form SHALL name each start under its label's line, a label the
stream gives no share on a line of its own, and the rest under `no
label`. An ended agent SHALL hold no start in any list (56, 70, 180).

#### Scenario: A stream's count lists its starts

- **WHEN** the engine scenario `a_streams_count_lists_its_starts` runs six agents in `work`, bounded at six and owing `operation` one, two of them deploys labelled `operation` by the selector of `match = { kind = "deploy" }` and four research places of no label
- **THEN** `work` gives six running and six starts, the two deploys under `operation` and the four research places with no label, in the JSON form's `starts`; and the unit test `a_streams_starts_under_its_labels` gives the person's form as six names, two under `label operation` and four under `no label: 4 agents running`, each by its place's folder and its stage with its account and its observation, and a label the stream gives no share as `label nightly, which the stream gives no share` (56, 70, 180)

#### Scenario: Quiet ends hold nothing

- **WHEN** the engine scenario `quiet_ends_hold_nothing` ends three fixes' code short for quiet in `work`, one agent let go when its kept-open hour passes and its place then held, one stopped while kept open and its place then held, and one let go and its place then dropped, while a fourth fix works on
- **THEN** `work` gives one running and the fourth fix's start alone, a stop of each held place is refused for having no live agent, and status gives neither an agent (43, 56, 70)

### Requirement: Status gives what waits on its caller in each stream

Status SHALL give, for each stream, each stage of its live places that waits to start on its caller's word, as its kind says or on its place's failed readiness, with its place, stage, label, priority and `waits`, earliest first. The person's form SHALL give, under the stream, each stage that waits in it, its queue's and then these, each with `waits:` and its reason (56, 143).

#### Scenario: A stage that waits on its caller and one that waits for room

- **WHEN** the engine scenario `a_streams_stages_on_their_callers` has `work` bounded at one and running one, a place in `work` whose kind has its code stage wait for its caller and its code reached, and a second fix whose code waits for room in `work`
- **THEN** `work` gives the second fix in its `queue` with the stream's room at its bound of one, and the first in its `waiting_on_caller` with its `waits` on `caller` and since when, and `personal` gives neither (56, 143)

#### Scenario: A stream's waiting stages in the person's form

- **WHEN** the unit test `a_streams_waiting_stages_in_the_persons_form` forms `work` with one stage in its queue and one that its kind has wait for its caller
- **THEN** the stream's lines give `waiting for room:` with the first and `waits: room, the stream work at its bound of 1`, then `waiting on its caller:` with the second and `waits: its caller's retry, as its kind says` (56)
