## MODIFIED Requirements

### Requirement: A declared thing with no line is not yet made

A stage SHALL NOT be read delivered while a thing its declaration says
it makes has no line, and the stop check SHALL send the agent back
naming each such thing beside the deliverable (44, 110, 129). A line
SHALL count when written since the stage's last ask, as its
deliverable's facts count, and the stage's end SHALL carry every line
written since the stage started, at the first of its starts since it
last delivered (25, 129).

#### Scenario: Commits and no line

- **WHEN** a code stage that declares `preview` commits and goes quiet with no line for `preview`
- **THEN** the stage is not delivered, and the stop check's words name `preview` and the way to stop short

#### Scenario: The line written

- **WHEN** the agent then writes the line for `preview` and goes quiet
- **THEN** the stage is delivered at its head

#### Scenario: A line an earlier start wrote

- **WHEN** a code stage that declares `preview` has its agent commit and write the line for `preview`, then stop short needing an answer, its agent let go, and the retry's agent makes no commit, writes no line and goes quiet
- **THEN** the stage is delivered, and its end carries the line the first start wrote (25, 49, 129)

#### Scenario: A line written before an answer

- **WHEN** the conformance scenario "a line written before an answer is owed again after it" has a code stage that declares `preview` commit, write the line for `preview`, stop short needing an answer, take the answer in its session, commit again and go quiet with no new line
- **THEN** the stage is not delivered and the stop check names `preview`; once the agent writes the line again, the stage delivers, and its end carries both lines (25, 110, 129, 198)
