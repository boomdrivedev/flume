## MODIFIED Requirements

### Requirement: change@5 codes its change with one agent

A place of flume's own change@5 SHALL run its construct, then its code
stage as one start of one agent for every task of the change, whatever
its task groups, then its verify, and SHALL be submitted once verify
delivers the change archived; status SHALL give its code stage as `code`
with no group (22, 30, 154, C.2).

#### Scenario: A bare change runs change@5 through

- **WHEN** a repository whose lock records `flume/change@5` launches `change`, its construct writes a change of four task groups, its code agent ticks every task and goes quiet, and its verify archives the change
- **THEN** the place runs `flume/change@5`, its code stage has one start, status gives the stage as `code` with no group count while it runs, and the place is submitted once verify delivers (22, 154)

## ADDED Requirements

### Requirement: change@6 runs its change through propose, apply and verify

A place of flume's own change@6 SHALL run propose, then apply as one
session of one agent for every task of the change, whatever its task
groups, then verify, and SHALL be submitted once verify delivers the
change archived
(flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands).

#### Scenario: A bare change runs change@6 through

- **WHEN** a repository that locks nothing launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@6`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent, and the place is submitted once, after verify delivers

### Requirement: change@6 goes back to apply within one bound

A place of change@6 SHALL go back to apply with the words where verify
finds work or its submission fails or conflicts, and to propose where
apply finds work, each while its cause went back fewer than three
times; past that bound the place SHALL wait in one decision, which its
caller answers `retry` to run the stage again
(a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).

#### Scenario: A verify finding goes back to apply

- **WHEN** verify's agent of a change@6 place stops short having found work
- **THEN** the region `main` enters apply again, its session `main.apply#2/1` is prompted with the found words, and propose is not entered again

#### Scenario: An apply finding goes back to propose

- **WHEN** apply's agent of a change@6 place stops short having found work
- **THEN** the region `main` enters propose again, its session `main.propose#2/1` prompted with the found words

#### Scenario: A failed submission goes back to apply

- **WHEN** the merge queue fails a change@6 place's first submission
- **THEN** the region `main` enters apply again, its session prompted with the merge queue's words, and the place is submitted again once verify delivers

#### Scenario: A finding past the bound waits in one decision

- **WHEN** verify's agent of a change@6 place finds work after verify was sent back three times
- **THEN** the region `main` stands at the decision `waiting`, the place waits on its caller naming the decision and its answer `retry`, and the caller's `retry` naming `main` enters apply again

#### Scenario: A failed submission past the bound waits in one decision

- **WHEN** the merge queue fails a change@6 place's fourth submission
- **THEN** the region `main` stands at the decision `waiting`, apply is not entered, and the caller's `retry` naming `main` enters apply again

#### Scenario: A propose stopped waits to propose again

- **WHEN** propose of a change@6 place ends stopped
- **THEN** the region `main` stands at the decision `waiting-to-propose`, and the caller's `retry` naming `main` enters propose again
