## MODIFIED Requirements

### Requirement: change@6 runs its change through propose, apply and verify

A place of flume's own change@6 SHALL run propose, then apply as one
session of one agent for every task of the change, whatever its task
groups, then verify, and SHALL be submitted once verify delivers the
change archived
(flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands).

#### Scenario: A bare change runs change@6 through

- **WHEN** a repository whose lock records `flume/change@6` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@6`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent, and the place is submitted once, after verify delivers

## ADDED Requirements

### Requirement: change@7 runs its change through as change@6 does

A place of flume's own change@7 SHALL run propose, apply and verify,
go back and wait past its bound, and be submitted once verify delivers
the change archived, as a place of change@6 does
(`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`).

#### Scenario: A bare change runs change@7 through

- **WHEN** a repository that locks nothing launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@7`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A change@7 verify finding goes back to apply

- **WHEN** verify's agent of a change@7 place stops short having found work
- **THEN** the region `main` enters apply again, its session `main.apply#2/1` is prompted with the found words, and propose is not entered again
