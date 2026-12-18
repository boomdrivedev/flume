## ADDED Requirements

### Requirement: A place of a simple kind runs one stage at a time

A place of a simple kind SHALL have at most one stage run working, starting or waiting for room at a time, a run that waits for room counting as that run. A start beside it SHALL be refused, the refusal naming that run's stage, run number and state, and a wait for room that is not that run SHALL end (30, 70).

#### Scenario: A second wait beside the place's run

- **WHEN** the conformance scenario "a place left with a second stage waiting for room beside its current one" frees the host's room for a place of the stages `a` then `b`, `a` its current stage and both waiting for room
- **THEN** one agent opens, `a`'s, and `b` reads not reached with no wait, its start refused and its words gone (30, 70)
