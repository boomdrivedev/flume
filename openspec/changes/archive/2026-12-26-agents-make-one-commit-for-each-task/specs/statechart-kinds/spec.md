# Spec Delta

## MODIFIED Requirements

### Requirement: A tick that fired settles the place again

Where a settle's tick of a statechart place wrote transitions, the
settle SHALL settle the place again in the same command, a new read at
the head and one tick, until a tick fires nothing or the settle's bound
of steps is spent, whether an agent's going quiet, the host's watch or
a caller's command runs it (46, 176).

#### Scenario: A sibling sees a move at the next tick

- **WHEN** two regions run side by side and one reads the other by `{ region = { name, in } }` as the other moves
- **THEN** the reader moves at the tick after the one the other moved in, which the same settle takes (176)

#### Scenario: A stage's end carries the place into the next entry in one settle

- **WHEN** change@14's apply session stops short with found work, its verify session does, or its propose session delivers, and its agent's going quiet settles the place once
- **THEN** that settle ends the stage, moves the region `main` to the stage the kind enters next and starts that stage's next entry's sessions, a found work's words in their prompt (22, 46, 176)

#### Scenario: A statechart that fires at every tick

- **WHEN** a statechart's transitions fire at every tick
- **THEN** one settle of its place ticks it more than once, ends within the settle's bound of steps, and leaves the place live with no failure (46, 176)
