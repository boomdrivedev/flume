## ADDED Requirements

### Requirement: A stage waiting for room gives the first reason that holds it

Each stage waiting for room SHALL give the first of these that holds
it: a process that runs its conversation, with each process or what
flume could not read; its stream, paused for its drive; no room under
its stream's bound, past its other labels' reserved share or under the
host's bound, with that bound; no usable account of its pool, with the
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
- **THEN** each line gives `waiting for room:`, the place, its stage, its stream, its label and its priority, then `waits:` and its reason: `its conversation, which process 4242 still runs`, `a pause, the live control <id> paused the stream work for the drive local's places`, `room, the stream work at its bound of 5`, `room, the stream work's room left, held reserved for operation`, `room, the host at its bound of 4`, `an account, none of the pool work usable, the soonest free at <time>`, or `its turn, 2 stages ahead of it can start`, and with none ahead `its turn, no stage ahead of it, so the next settle starts it` (70)

## MODIFIED Requirements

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
