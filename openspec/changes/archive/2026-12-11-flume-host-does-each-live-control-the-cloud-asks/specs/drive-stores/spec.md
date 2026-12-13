# Spec Delta

## ADDED Requirements

### Requirement: A live control's answer is held against the store

The store SHALL take one answer of a stream's control from each host, by the host's id or none, and one answer of a place's control, from any host. An answer the store holds SHALL commit nothing. The store SHALL refuse an answer of a control it does not hold, naming the control. A refusal SHALL take nothing of its batch.

#### Scenario: Answers of a stream's control and a place's

- **WHEN** the drive store scenario commits a `pause`, its answer done naming `hst-a`, its answer naming `hst-b`, and its answer not done naming `hst-a` again; then a `reprioritise`, its answer done naming `hst-a`, and its answer naming `hst-b`; then an answer of a control the store does not hold
- **THEN** the store gives the pause with the two first answers, and the reprioritise with its first answer alone; and the last commit is refused, naming the control, over the fake and over the LiveStore profile

## MODIFIED Requirements

### Requirement: Status and the store agree on a place's stream, priority and waits

For every place whose document stands and whose launch the store holds in version 3, status and the store SHALL give the same stream, the same priority, and the same stages that wait for room now.

#### Scenario: Through a waiting place's life over the fakes

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3, a second fix waits for room, a caller raises its priority, and the first fix lands so the second's code stage starts, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places, their streams, priorities and open waits among them

#### Scenario: A place a live control moves

- **WHEN** over the fakes, the fake drive store speaking versions 1, 2 and 3, a live control moves a fix that waits for room in `work` to `personal`, and flume host does it
- **THEN** status's places read for the store equal the fake store's places, each giving the fix the stream `personal`
