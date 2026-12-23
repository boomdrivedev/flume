## ADDED Requirements

### Requirement: An answer moves its start's last ask

A start's last ask SHALL be the newest answer it took, else its stage's count. An answer handed to the agent kept open, or that resumes a hibernated stage, SHALL write its ask, the branch's head, the time and the lines of `made.jsonl`, on its take before a word is typed, and the write that records it SHALL move the start's last ask there. A retry's start SHALL carry no ask, and a resume its start's (25, 49, 198).

#### Scenario: An answer taken in the session

- **WHEN** the conformance scenario "an answer taken in its session moves the start's last ask" has a fix's code agent commit, stop short needing an answer, and take a retry's answer in its session while kept open
- **THEN** code's first start's last ask holds the head of the agent's commit, the time the answer was claimed and the lines of `made.jsonl` then (25, 198)

#### Scenario: A commit made before the answer is recorded

- **WHEN** the conformance scenario "a commit made once the agent took its answer counts though its take's command ended" has a construct agent kept open receive an answer's words, its take's command end, and the agent commit its change, planning complete, before the next settle records the answer from the take
- **THEN** that settle records the answer, the start's last ask holds the head before the commit, and construct delivers at the commit once its agent is quiet (25, 198)

#### Scenario: An answer that resumes a hibernated stage

- **WHEN** the conformance scenario "an answer that resumes a hibernated code counts from the answer" has a code stage that hibernates commit, stop short needing an answer, hibernate at its time kept open, and resume on an answer, and the resumed agent makes no commit and goes quiet
- **THEN** code is not delivered, the resumed start's last ask is the answer's, and the stop check names a commit past the head at the answer (25, 110, 198)

#### Scenario: An answer given as a retry once its agent was let go

- **WHEN** the conformance scenario "end: an answered stop-short delivers what its start committed, and the place is submitted (S131)" retries a fix's code with the answer after its asking agent was let go
- **THEN** the retry's start holds no ask, and its fresh agent, making no commit, delivers code at the first start's commit (25, 49, S131)

### Requirement: A commits deliverable counts only on a tree that matches its head

A `commits` deliverable SHALL count only where the place's tree, read through its place seam in flume's own process, stands at the head its facts were read at and no file that git tracks differs from that head, staged or not. An untracked file SHALL hold nothing. A place read gone, unread or at another head SHALL NOT count. No other form SHALL read the tree (25, 110).

#### Scenario: A tracked file left changed

- **WHEN** the conformance scenario "a commits deliverable counts only once no tracked file differs from the head" has a fix's code agent commit, leave `lock.rs` changed and go quiet
- **THEN** code is not delivered and the stop check names `lock.rs`; once the fake place holds nothing uncommitted, code delivers at the commit's head (25, 110)

#### Scenario: An untracked file

- **WHEN** the same scenario has the agent commit and leave `notes.txt` untracked
- **THEN** code delivers at the commit's head (25)

#### Scenario: A change written with a tracked file changed

- **WHEN** the conformance scenario "a change written counts with a tracked file changed" has a construct agent commit the change, its planning complete, and leave `README.md` changed
- **THEN** construct delivers, since only `commits` reads the tree (24, 25)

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

- **WHEN** the conformance scenario "a report written before an answer is owed again after it" has a stage that delivers `report:notes.md` write the report, stop short needing an answer, take the answer in its session and go quiet, writing nothing
- **THEN** the stage is not delivered and the stop check names the report since the answer; once the agent writes it again, uncommitted, the stage delivers (24, 25, 110)

### Requirement: The stop check

When the agent seam asks whether an agent of a stage that is not a conversation may go quiet with its deliverable missing, nothing said, no own work and no question open, the core SHALL answer with words naming the deliverable as owed since the stage's last ask, the head at it where it is an answer, each file that git tracks and that differs from the head for `commits`, and the way to stop short (110, 115).

#### Scenario: An agent that would stop with nothing made

- **WHEN** a code stage's fake agent would go quiet with no commit and nothing said
- **THEN** it is sent back with words naming commits and the way to stop short, it commits, and the stage ends at its deliverable (S24)

#### Scenario: An answered agent that would stop with a file changed

- **WHEN** the conformance scenario "an answered code agent that changes a file and goes quiet is kept at work" asks the stop check for code's agent, answered in its session, with `lock.rs` changed and no commit past the head at its answer
- **THEN** the words name a commit on the place's branch since the answer it took, the head then, and the way to stop short (110, 198)

