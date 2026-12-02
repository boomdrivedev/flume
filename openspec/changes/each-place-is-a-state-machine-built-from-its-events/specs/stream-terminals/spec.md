## MODIFIED Requirements

### Requirement: No terminal decides whether flume runs attended

The terminals the host binds, its own and each declared stream's that a
profile carries, SHALL settle nothing and decide nothing of whether
flume runs attended: while no caller keeps watch, every command that
acts on places SHALL send each place where something is pending a
settle in that place's own task before it acts, which runs there beside
the act, under every terminal alike; a wait settles nothing
(`flume-host-decides-each-places-events-in-turn`).

#### Scenario: One stream under another terminal

- **WHEN** a caller keeps watch, the host's terminal is `fake`, `trial`'s is `other`, and a caller drops a place on `work`
- **THEN** the drop settles nothing first, and `trial`'s places move at the caller's settles

#### Scenario: Two terminals and no watch

- **WHEN** no caller keeps watch, the host's terminal is `fake` and `trial`'s is `other`
- **THEN** a caller's drop sends a settle to each place where something is pending, under `fake` and under `other` alike, before it acts, and each such place is settled once the drop is answered
