# Spec Delta

## ADDED Requirements

### Requirement: Status gives what waits on its caller in each stream

Status SHALL give, for each stream, each stage of its live places that waits to start on its caller's word, as its kind says or on its place's failed readiness, with its place, stage, label, priority and `waits`, earliest first. The person's form SHALL give, under the stream, each stage that waits in it, its queue's and then these, each with `waits:` and its reason (56, 143).

#### Scenario: A stage that waits on its caller and one that waits for room

- **WHEN** the engine scenario `a_streams_stages_on_their_callers` has `work` bounded at one and running one, a place in `work` whose kind has its code stage wait for its caller and its code reached, and a second fix whose code waits for room in `work`
- **THEN** `work` gives the second fix in its `queue` with the stream's room at its bound of one, and the first in its `waiting_on_caller` with its `waits` on `caller` and since when, and `personal` gives neither (56, 143)

#### Scenario: A stream's waiting stages in the person's form

- **WHEN** the unit test `a_streams_waiting_stages_in_the_persons_form` forms `work` with one stage in its queue and one that its kind has wait for its caller
- **THEN** the stream's lines give `waiting for room:` with the first and `waits: room, the stream work at its bound of 1`, then `waiting on its caller:` with the second and `waits: its caller's retry, as its kind says` (56)

## REMOVED Requirements

### Requirement: Status gives each stage of a stream that waits on its caller

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "Status gives what waits on its caller in each stream".
