## ADDED Requirements

### Requirement: An account past its stream's threshold takes no new start of the stream's agents

Where a stage's stream states a threshold, an account of its pool whose
reading holds it past that threshold, as a reading holds an account past
its pool's threshold, SHALL take no new start of the stream's agents,
under any strategy, from an intent's affinity or for a lost
conversation, until that hold ends. The pool's threshold SHALL still
hold each stream's starts, and no running agent SHALL be ended or moved
for the stream's threshold (`a-stream-may-hold-its-own-threshold-below-its-pools`).

#### Scenario: Past the stream's threshold

- **WHEN** a fill-first pool `weyland` stating a threshold of 90 holds work-1 and work-2, the stream `vpp` takes it stating `threshold = 60` and the stream `weyland` takes it stating none, and work-1's fresh reading gives its `five_hour` window 65% used, resetting at 17:00; then a place in `vpp` and a place in `weyland` each start a stage
- **THEN** the stage in `vpp` starts on work-2, and the stage in `weyland` starts on work-1

#### Scenario: Under the stream's threshold

- **WHEN** as above, but work-1's reading gives its `five_hour` window 59% used
- **THEN** the stage in `vpp` starts on work-1

#### Scenario: The pool's threshold still holds

- **WHEN** `vpp` states `threshold = 95` on the pool `weyland`, stating 90, and work-1's fresh reading gives a window 92% used
- **THEN** a stage in `vpp` starts on work-2, and status gives `vpp`'s threshold as 95 with no account past it

#### Scenario: Its agents run on and its intent moves

- **WHEN** two agents of places in `vpp` run on work-1, work-1's reading then gives its `five_hour` window 62% used, resetting at 17:00, and an intent in `vpp` whose affinity is work-1 starts its next stage
- **THEN** the two agents work on and neither is ended or moved, the stage starts on work-2, and status says the intent moved because work-1 was past its threshold in `five_hour` until 17:00; after 17:00, no newer reading written, a place of another intent in `vpp` starts on work-1

### Requirement: A stage held by its stream's threshold waits on the host

Where no account of a stage's pool is usable for its stream, the stage
SHALL wait for room on the host and not on its caller, status giving as
the pool's soonest time the earliest at which an account of the stage's
program is neither spent nor past the pool's threshold or the stream's.
It SHALL hold back no stage of another stream that an account of the
pool can start (`a-stream-may-hold-its-own-threshold-below-its-pools`).

#### Scenario: Every account past the stream's threshold

- **WHEN** `vpp`, at priority 20 and stating `threshold = 60`, and `weyland`, at priority 10 and stating none, take a fill-first pool stating a threshold of 90; work-1's fresh reading gives its `five_hour` window 65% used, resetting at 17:00, and work-2's 70% used, resetting at 16:00; and a stage in `vpp` and then a stage in `weyland` are due to start
- **THEN** the stage in `vpp` waits for room on the host and not on its caller, status giving 16:00 as the pool's soonest time; the stage in `weyland` starts on work-1, though the stage in `vpp` stands before it; and the first settle after 16:00 starts the stage in `vpp` on work-2
