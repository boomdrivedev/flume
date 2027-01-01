# host-queue Specification

## Purpose
The host's bound on agents running: every start of a stage takes the
host's room or waits for it, what waits starts by the priority its
caller gave, and status shows the agents running, the bound, the room
and the queue.

## Requirements

### Requirement: Priority is the caller's

A launch SHALL carry the place's priority, zero where it gives none, and
a caller SHALL change it after, which reorders only what has not
started; a change of a place whose work is over SHALL be refused naming
it. flume SHALL assign or change no priority itself (7, 70).

#### Scenario: Priority raised while running

- **WHEN** a caller raises the priority of a place whose stage runs
- **THEN** the running agent is unchanged, the place's next start orders by the new priority, and status gives it

### Requirement: Status shows the host's queue

Status SHALL give, for the host, the agents running, the bound, the room
and the places waiting for room in the order they would start, each
with its stage, stream, priority, since when and the one reason that
holds it, and for each stream the same; a place waiting for room SHALL
read as waiting on the host, never on its caller, and never short of a
room that it has (56, 70, 130, 143).

#### Scenario: Status of a full host

- **WHEN** status is asked on a host of two with two agents running and one place waiting
- **THEN** it gives two running, a bound of two, no room, and the waiting place with its stream, its priority, since when and the host's room at its bound of two

#### Scenario: A host with no bound

- **WHEN** the host's configuration states no bound and five places are launched
- **THEN** every first stage starts, and status gives five running and judges no room

#### Scenario: Waiting on a stream's room

- **WHEN** a place waits because its stream is at its bound while the host has room
- **THEN** status reads it waiting on the host, naming its stream's bound, never on its caller and never stalled (70, 130)

### Requirement: A stage starts only within the host's room

A stage that may start SHALL start only while the agents running on
the host, every caller's counted together, are under the host's bound,
its stream's are under the stream's less what the stream's other labels
hold reserved and do not use, and an account of its pool is usable;
otherwise it SHALL wait for room. The count and the start SHALL be
taken under one host-wide lock. A host that states no bound of its own
and no stream's bound SHALL have no queue (70, 75, 143, 145, 181).

#### Scenario: A third launch on a host of two

- **WHEN** the host states two agents and three fixes are launched over the fakes
- **THEN** two code stages start, the third launch is taken and its stage waits for room, and no launch is refused

#### Scenario: Two settles at once

- **WHEN** one agent ends and two settles run at once with two stages waiting for room on a host of two
- **THEN** exactly one stage starts

#### Scenario: Two streams under the host's bound

- **WHEN** the host states six agents, `work` four at priority 10 and `personal` three, and five work and three personal places are launched
- **THEN** four work agents and two personal agents start, one work place waits for its stream's room and one personal place for the host's, and when a work agent ends the waiting work place starts first (S53)

#### Scenario: A stream's bound on a host with no bound

- **WHEN** the host states no bound of its own, `work` states one agent, and two work places and a place in `default` are launched
- **THEN** one work agent and the default place's agent start, the second work place waits for its stream's room, and when the work agent ends it starts (70, 143)

#### Scenario: An agent another label holds reserved

- **WHEN** `work` has two agents, one running, and its label `operation`, running none, holds one reserved, and a place of no label is launched on `work`
- **THEN** its stage waits for room, and an operation place launched then starts (70, 181)

### Requirement: What waits starts by priority, a label below what it is owed first

Every settle SHALL start the stages waiting for room by their stream's
priority, then, within a stream, a label's below what it is owed first,
then their place's priority, then the order they came to wait, as many
as there is room for, passing over one whose stream has no room or
whose pool has no usable account without holding the host's room for
it, and SHALL end no agent for one (31, 46, 70, 143, 181).

#### Scenario: Nine units on a host of four

- **WHEN** nine changes are launched on a host of four, one waiting place's priority is raised, and an agent ends
- **THEN** four constructs start, five wait in order, and the raised place's construct starts at the next room (S37)

#### Scenario: A full stream holds no other's room

- **WHEN** `work` at priority 10 is at its bound with a place waiting, `personal` at priority zero has a place waiting, and the host has room
- **THEN** the personal place starts, and the work place keeps its turn for its stream's next room (70, 143)

#### Scenario: The stream's priority before the place's

- **WHEN** a personal place at priority 50 and a work place at priority zero wait, `work` ranking above `personal`, and one agent's room opens
- **THEN** the work place starts (70, 143)

#### Scenario: A pool with nothing usable

- **WHEN** a stage's pool has every account spent and a stage of another pool waits behind it
- **THEN** the stage behind starts, and the first keeps its turn until an account of its pool is usable (70, 145)

#### Scenario: A label below what it is owed before a place's priority

- **WHEN** in `work` an operation place at priority zero, its label running none of the one it is owed, and a construction place at priority 50, its label running more than it is owed, wait, and one agent's room opens
- **THEN** the operation place starts (70, 181)

### Requirement: A paused stream starts no agent of its drive's places

While a stream is paused for a drive, no agent of that drive's places in the stream SHALL start: a stage due to start SHALL wait for room, naming the stream and the control that paused it, read as waiting on the host and never on its caller. The wait SHALL hold none of the host's or the stream's room. Agents running SHALL run on. Once the stream is resumed, the stage SHALL start as room allows.

#### Scenario: A paused stream on a host with room

- **WHEN** a live control pauses `work` for `local` over the fakes, on a host with room, and a fix of `local` is launched in `work`
- **THEN** its code stage waits for room, its want naming `work` and the control, status reads it waiting on the host, and a fix of an attached drive launched in `work` starts its code stage

#### Scenario: Resumed

- **WHEN** a live control then resumes `work`, and the host settles
- **THEN** the fix's code stage starts

### Requirement: A stage waiting for room gives the first reason that holds it

Each stage waiting for room SHALL give the first of these that holds
it: a process that runs its conversation, with each process or what
flume could not read; a source of its context, with why; its
stream, paused for its drive; no room under its stream's bound, past
its other labels' reserved share or under the host's bound, with that bound; no usable account of its pool, with the
soonest time one is free; else its turn, with how many stages ahead of
it can start (70, 143, 145, 181).

#### Scenario: Its turn

- **WHEN** the engine scenario `a_stage_waits_its_turn` has the host bounded at one with one agent running and three fixes' code stages waiting, and the host's configuration raises the bound to four with no settle between
- **THEN** status gives the three in the order they start, each waiting its turn with 0, 1 and 2 stages ahead of it, none of them short of the host's room, and the next settle starts all three (70)

#### Scenario: A pause before room

- **WHEN** the engine scenario `a_pause_before_room` has `work` bounded at one and running one, a live control pauses `work` for `local`, and a fix of `local` comes to wait in `work`
- **THEN** its entry gives the pause, naming `work`, `local` and the control, and not the stream's room (70, 180)

#### Scenario: Room before an account

- **WHEN** the engine scenario `room_before_an_account` has the host bounded at one and running one, and every account of a waiting stage's pool spent
- **THEN** its entry gives the host's room at its bound of one, and not its pool (70, 145)

#### Scenario: A process of its conversation

- **WHEN** the engine scenario `a_talk_waits_on_its_conversations_process` retries a lost talk while the fake agent reads its session live as process 4242, on a host with room
- **THEN** its entry gives its conversation with process 4242, and not the host's room or its turn (49, 70, 207)

#### Scenario: Each reason in the person's form

- **WHEN** the unit test `each_reason_in_the_persons_form` forms an entry of the queue for each reason
- **THEN** each line gives `waiting for room:`, the place, its stage, its stream, its label and its priority, then `waits:` and its reason: `its conversation, which process 4242 still runs`, `the text of its context that boom gives, which flume could not read: <words>`, `a pause, the live control <id> paused the stream work for the drive local's places`, `room, the stream work at its bound of 5`, `room, the stream work's room left, held reserved for operation`, `room, the host at its bound of 4`, `an account, none of the pool work usable, the soonest free at <time>`, or `its turn, 2 stages ahead of it can start`, and with none ahead `its turn, no stage ahead of it, so the next settle starts it` (70)

### Requirement: Status gives the starts behind each count of room

Status SHALL give, with the host's, each stream's, each label's and each account's agents running, the starts that make that count. Each start SHALL carry its place, stage, identity, its stage's state, its stream, label and account, and its observation. Each count SHALL be the number of its starts, from one reading of the host's starts, whatever each start's close (56, 70; `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`, `a-start-holds-room-only-while-its-agent-lives`).

#### Scenario: Six starts behind a stream's six

- **WHEN** the engine scenario `host queue: status gives the six starts behind a stream's six` runs a stream `build` bounded at six with six live starts, two under the label `operation` and four under none, on the accounts `work-1` and `work-2` of its pool
- **THEN** status gives the host and `build` six running with those six starts, `operation` two with its two, and each account the starts on it, each start with its place, stage, identity, state, stream, label, account and its observation living (56, 70)

#### Scenario: A closed start whose agent still runs

- **WHEN** the engine scenario `host queue: a delivered start whose exit is not heard is among its stream's starts` runs a fix that delivers while the fake terminal holds its agent's exit back, and then sends that exit
- **THEN** status gives the start among its stream's starts with its state delivered and its observation living, and after the exit no count gives it (70)

### Requirement: The person's form names the starts behind each count

The person's form SHALL give, under each stream, each start that holds its room under its label's line, those of a label the stream gives no share under a line that says so, and under a line of its own those with no label, each by its place and stage with its account and its observation; and each account's line SHALL name the starts on it by place and stage (56, 70).

#### Scenario: A stream's starts by label

- **WHEN** the unit test `a_streams_starts_are_given_under_their_labels` gives the person's form of a stream `build` with six starts, two under `operation`, four under none, and its pool's accounts `work-1` and `work-2`
- **THEN** the two are named under `label operation`, the four under `no label: 4 agents running`, each with its account and its observation, and each account's line names its starts

### Requirement: A stage whose start asks another tool says so meanwhile

While flume host asks a source of a stage's context, or the claim store, for what the stage's start is given, status SHALL give that as what the stage waits on, ahead of every other reason, naming the source, when it was asked, and that it has not answered yet. This SHALL hold whether or not the stage waits for room, and its entry in the queue SHALL give the same (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: While a command runs

- **WHEN** the engine scenario "stage context: a slow command holds up no other start" holds the command of a first stage's start and reads its place's status
- **THEN** the stage waits on the source `boom`, which has not answered yet, since the ask

#### Scenario: While the claim store is silent

- **WHEN** the unit test `a_silent_claim_store_holds_no_message_to_a_talk_and_no_other_start` holds the resume of a talk at the fake claim store and reads the queue in status
- **THEN** the talk's entry says that the store has not answered yet

### Requirement: A stage that waits on a source of its context says so

A stage waiting for room whose context has a source that could not be asked SHALL give that as its reason, naming the source, with why and with the command's words. The reason SHALL come after a process that runs the stage's conversation, and ahead of every other reason that holds a waiting stage. Such a stage SHALL count as ahead of no other (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: A source before room

- **WHEN** the engine scenario "stage context: an unasked source comes before room" has a stage wait on a source that fails, and another place's agent then takes the host's last room
- **THEN** its entry gives the source with the command's words, and not the host's room, and a third stage that waits has no stage ahead of it

#### Scenario: The person's form

- **WHEN** the unit test `an_unasked_source_in_the_persons_form` forms an entry whose command's words stand on two lines
- **THEN** its line ends `waits: the text of its context that boom, set in .config/flume.toml, gives, which flume could not read: <words>`, the words on one line
