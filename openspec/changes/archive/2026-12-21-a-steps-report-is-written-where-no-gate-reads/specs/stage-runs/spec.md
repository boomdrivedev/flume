## ADDED Requirements

### Requirement: A report is read in the place's own folder

A `report:{{state}}/<path>` deliverable SHALL be read at `<path>` under the place's own folder, outside the place's tree, and the prompt's `{{report}}` SHALL name that path. A place launched before this rule, whose stage delivers a report inside its tree, SHALL read the report there, as its launch read its kind (24, 128; `a-steps-report-is-written-where-no-gate-reads`, `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: A report in the place's own folder

- **WHEN** a stage that delivers `report:{{state}}/notes.md` is launched, and its agent writes the file at the path its prompt's `{{report}}` names and goes quiet
- **THEN** that path lies under the place's own folder and outside the place, and the stage delivers with that report (24, 25, 128)

#### Scenario: A place launched before, its report inside it

- **WHEN** a place held with a stage that delivers `report:notes.md`, as an earlier flume launched it, is settled, and its agent writes `notes.md` in the place and goes quiet
- **THEN** the stage delivers with the report at `notes.md` inside the place (21, 24)

## MODIFIED Requirements

### Requirement: A stage ends at its deliverable, read at one head

A stage that is not a conversation SHALL end only when its deliverable exists in its form, made since the stage's last ask, every fact of it read at one head of the place's branch, or when its agent stops short (24, 25, 39). A delivered stage SHALL end once its agent is quiet (40).

#### Scenario: Waiting on own work

- **WHEN** a code stage's agent ticks the last task, then waits twelve fake minutes on own work it started
- **THEN** the stage is neither ended nor sent back nor stuck until own work ends and the agent is quiet (S3)

#### Scenario: Tasks ticked over four commits

- **WHEN** a code stage's agent ticks two of five tasks, then all five, over four commits
- **THEN** status shows two of five, then five of five, and the stage delivers only at the head that ticks the fifth (S2, 24)

#### Scenario: Facts never paired across heads

- **WHEN** the head moves between the change's read and the newest commit's read in one settle
- **THEN** the settle reads every fact again at the new head and never pairs the two (25)

#### Scenario: Answered, a file changed, quiet

- **WHEN** the conformance scenario "an answered code agent that changes a file and goes quiet is kept at work" has a fix's code agent commit, stop short needing an answer at that head, take the answer in its session kept open, change `lock.rs` and go quiet
- **THEN** code is not delivered and reads begun under its first start, and the stop check sends the agent back naming a commit past the head at its answer; once it commits and the fake place holds nothing uncommitted, code delivers at the new head (25, 110, 198)

#### Scenario: A report written before the answer

- **WHEN** the conformance scenario "a report written before an answer is owed again after it" has a stage that delivers `report:{{state}}/notes.md` write the report, stop short needing an answer, take the answer in its session and go quiet, writing nothing
- **THEN** the stage is not delivered and the stop check names the report since the answer; once the agent writes it again, uncommitted, the stage delivers (24, 25, 110)
