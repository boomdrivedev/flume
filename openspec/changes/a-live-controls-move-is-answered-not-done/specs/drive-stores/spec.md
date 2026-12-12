## REMOVED Requirements

### Requirement: Status and the store agree on a place's stream, priority and waits

**Reason**: Its scenario "A place a live control moves" names a move done, and no live control changes a place's stream (`a-launch-fixes-what-its-place-runs`); a MODIFIED block keeps every scenario name it had, so the requirement is removed and added.

**Migration**: "Status and the store agree on a place's launch stream, priority and waits" holds the agreement, its scenario in its words.

## ADDED Requirements

### Requirement: Status and the store agree on a place's launch stream, priority and waits

For every place whose document stands and whose launch the store holds in version 3, status and the store SHALL give the same stream, the one its launch fixed, the same priority, and the same stages that wait for room now.

#### Scenario: Through a waiting place's life over the fakes

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3, a second fix waits for room, a caller raises its priority, and the first fix lands so the second's code stage starts, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places, their streams, priorities and open waits among them
