## RENAMED Requirements

- FROM: `### Requirement: Status and the store agree on a place's launch stream, priority and waits`
- TO: `### Requirement: Status and the store agree on a place's stream, priority and waits`

## MODIFIED Requirements

### Requirement: Status and the store agree on a place's stream, priority and waits

For every place whose document stands and whose launch the store holds in version 3, status and the store SHALL give the same stream, the stream of its newest move that a host answered done, else the one its launch fixed, the same priority, and the same stages that wait for room now (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: Through a waiting place's life over the fakes

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3, a second fix waits for room, a caller raises its priority, and the first fix lands so the second's code stage starts, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places, their streams, priorities and open waits among them

#### Scenario: Through a move over the fakes

- **WHEN** the engine scenario `through_a_move_over_the_fakes`, on a host declaring `work` and `personal` whose fake drive store speaks versions 1, 2 and 3, launches a fix in `work`, and a live control moves it to `personal`, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places; after the move both give the fix the stream `personal`, and the store's launch of it keeps `work`
