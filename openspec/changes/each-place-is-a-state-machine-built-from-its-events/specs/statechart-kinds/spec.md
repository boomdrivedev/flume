## MODIFIED Requirements

### Requirement: Each settle ticks a statechart place once

A settle of a place of a statechart kind SHALL step its sessions, read the place's branch's head once, serve every evidence at it, tick its statechart once, commit the tick's engine state as an event, begin each effect the tick planned with an event and commit its outcome, and step the sessions those effects started. flume SHALL move no region itself.

#### Scenario: One tick over one head

- **WHEN** a statechart place is settled twice with nothing changed between
- **THEN** the first settle's tick fires what it fires, and the second fires nothing, performs no effect and commits no event, since every effect's proof is present

#### Scenario: A tick's events

- **WHEN** a statechart place is launched and its first tick enters its one stage
- **THEN** the place's events hold one `ChartTicked`, holding the session the stage's entry adds, and after it one `EffectBegun` of that session's start

#### Scenario: A sibling sees a move at the next settle

- **WHEN** two regions run side by side and one reads the other by `{ region = { name, in } }` as the other moves
- **THEN** the reader moves at the settle after the one the other moved in
