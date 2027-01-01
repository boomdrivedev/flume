# Spec Delta

## MODIFIED Requirements

### Requirement: A stage ends at its deliverable, read at one head

A stage that is not a conversation SHALL end only when its deliverable exists in its form, made since the stage's last ask, every fact of it read at one head of the place's branch, or when its agent stops short (24, 25, 39). A delivered stage SHALL end once its agent is quiet (40). One whose agent has yet to confirm an amendment's message SHALL first wait for the confirm, for the stage's quiet limit at most, counted from the message.

#### Scenario: Waiting on own work

- **WHEN** a code stage's agent ticks the last task, then waits twelve fake minutes on own work it started
- **THEN** the stage is neither ended nor sent back nor stuck until own work ends and the agent is quiet (S3)

#### Scenario: Tasks ticked over four commits

- **WHEN** a code stage's agent ticks two of five tasks, then all five, over four commits
- **THEN** status shows two of five, then five of five, and the stage delivers only at the head that ticks the fifth (S2, 24)

#### Scenario: Facts never paired across heads

- **WHEN** the head moves between the change's read and the newest commit's read in one settle
- **THEN** the settle takes every fact at the head that it read first and never pairs the two, and the next settle reads every fact at the new head (25)

#### Scenario: Answered, a file changed, quiet

- **WHEN** the conformance scenario "an answered code agent that changes a file and goes quiet is kept at work" has a fix's code agent commit, stop short needing an answer at that head, take the answer in its session kept open, change `lock.rs` and go quiet
- **THEN** code is not delivered and reads begun under its first start, and the stop check sends the agent back naming a commit past the head at its answer; once it commits and the fake place holds nothing uncommitted, code delivers at the new head (25, 110, 198)

#### Scenario: A report written before the answer

- **WHEN** the conformance scenario "a report written before an answer is owed again after it" has a stage that delivers `report:{{state}}/notes.md` write the report, stop short needing an answer, take the answer in its session and go quiet, writing nothing
- **THEN** the stage is not delivered and the stop check names the report since the answer; once the agent writes it again, uncommitted, the stage delivers (24, 25, 110)

#### Scenario: An amendment that the delivered stage's agent has yet to confirm

- **WHEN** the engine scenario `amendments: a delivered stage waits for its agent to confirm one` amends a place whose code agent just delivered and is quiet, and the agent then reads its inbox, commits a change and confirms
- **THEN** the agent is not ended before its confirm, the stage delivers at the new head, and the agent is ended once it is quiet again

#### Scenario: An agent that never confirms

- **WHEN** the engine scenario `amendments: a delivered stage waits no longer than its quiet limit` has that agent stay quiet and confirm nothing past the stage's quiet limit
- **THEN** the stage ends delivered; where another agent stage follows, its agent gets the amendment in its prompt, and otherwise the place waits on its caller
