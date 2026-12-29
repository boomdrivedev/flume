# running-through Specification

## Purpose
A kind's course from launch to landing with no caller's word: each
delivery starting the next stage as the host's room allows, the last
stage's delivery submitting a landing kind's place, the fix round a
failed submission or found work sends the place to and its bound, and
the two stop-shorts, one needing an answer and one finding work.

## Requirements

### Requirement: Delivery starts the next stage and the last submits

A stage's delivery SHALL start the place's next stage as the host's room allows, and the last stage's delivery SHALL submit a place whose kind lands, with no caller's word unless the kind has the stage wait for one (40, 47, 111, 131).

#### Scenario: A change runs through

- **WHEN** a change is launched over the fakes, and construct, code and verify each deliver and go quiet
- **THEN** each next stage starts in the settle its agent's going quiet runs, the place is submitted after verify, and no caller acts between (S35, S2)

### Requirement: The fix round

A failed or conflicting submission SHALL start the stage the kind's last
stage names for a failed submission, that last stage where it names
none, with a fresh agent and the outcome's words; found work from the
kind's last stage SHALL start it with the findings as its words where it
is a stage before that last stage. The stages after it SHALL run again
in order and the place SHALL be submitted again (23, 48, 112, 131).

#### Scenario: A blamed test, then a landing

- **WHEN** the fake merge queue fails a change's first submission with its words and lands its second
- **THEN** code starts with the words, code and verify deliver again, the place is submitted again and its work is over (S35)

#### Scenario: Verify finds work

- **WHEN** a change's verify agent stops short having found work
- **THEN** code starts at once with the findings as its words, and verify runs again after it (S35, 48, 131)

#### Scenario: A fix's failed submission

- **WHEN** the fake merge queue fails a fix's submission with its words, the fix's code naming `code` for a failed submission
- **THEN** code starts again with a fresh agent and the words, the place's goings-back are one, and once code delivers the place is submitted again (23, 112, 131)

### Requirement: A conflict's fix takes the base in

A conflict's words SHALL carry the base's revision the merge queue
tested against, so the fix round's agent merges it into the place's
branch and commits before anything else; flume SHALL merge, rebase or
commit nothing itself (14, 112, core.5).

#### Scenario: A conflict

- **WHEN** the fake merge queue's inbox gives the place's submission in conflict with the files contested
- **THEN** the fix round starts with the outcome's words naming the files and the base's revision tested against, and the fakes record no merge, rebase or commit of flume's (112, core.5)

### Requirement: Goings-back count together toward the kind's bound

Every going-back, by submission and by finding, SHALL count toward one
count against the last stage's `max_send_backs`, three where none is
set; a place at its bound SHALL start nothing more and wait on its
caller, status saying so with the words (23, 112, 130, 131).

#### Scenario: A finding then a failure past the bound

- **WHEN** a kind allows one going-back, verify finds work once, and the next submission fails
- **THEN** the second sends nothing back, the place waits for its caller's retry or drop, and status gives the move and the merge queue's words

### Requirement: Found work no stage before it can do again needs an answer

Found work from any stage but the kind's last, and from a last stage
that is the stage the kind names for a failed submission, or names none,
SHALL be taken as needing an answer: the stage SHALL end short with the
agent's words and the kind it said, no stage SHALL start, no going-back
SHALL be counted, and the place SHALL wait on its answer, its agent kept
open for it as for a question, status saying it waits on an answer and
that the agent found work, with its words (41, 42, 131, 198).

#### Scenario: Construct says it found work

- **WHEN** a construct agent stops short with `found work`
- **THEN** no stage starts, the place waits on an answer with its agent kept open for it, and status says the agent found work with its words

#### Scenario: Found work from the last stage keeps no agent open

- **WHEN** a verify agent, the kind's last stage, stops short having found work
- **THEN** its agent is kept open for nothing, it is ended once quiet, and the kind's fix round starts with the findings (131)

#### Scenario: A fix's code finds work

- **WHEN** a fix's code agent, its stage naming `code` for a failed submission, stops short having found work, and the place is settled after its agent goes quiet
- **THEN** no agent starts, code stands ended short having found work with its agent kept open for the answer, the place's goings-back are none, status gives the move as a retry of code waiting on an answer with the findings, the place's line reads `waiting on an answer`, and the end delivered is `code found work` with the findings (131, 42, 56, 198)

#### Scenario: A last stage that names no stage for a failed submission

- **WHEN** a repository's kind of one stage, `review`, naming no stage for a failed submission, has its agent stop short having found work
- **THEN** no agent starts, the place waits on a retry of review for an answer with the words, and its goings-back are none (23, 131)

### Requirement: flume's own kinds send a change back to code

flume's own declaration SHALL hold fix@1, chore@1 and change@1 as C.2
gives them, change@1's last stage naming `code` for a failed submission
(22, C.2).

#### Scenario: A change's submission fails

- **WHEN** a place of flume's own change@1 has its submission failed
- **THEN** the stage started is code, never verify (22, S35)

### Requirement: change@3 codes its change with one agent

A place of flume's own change@3, or of change@4 after it, SHALL run its
construct, then its code stage as one start of one agent for every task
of the change, whatever its task groups, then its verify, and SHALL be
submitted once verify delivers the change archived; status SHALL give
its code stage as `code` with no group (22, 30, 154, S119; record 0064).

#### Scenario: A bare change runs change@3 through

- **WHEN** a repository whose lock records `flume/change@3` launches `change`, its construct writes a change of four task groups, its code agent ticks every task and goes quiet, and its verify archives the change
- **THEN** the place runs `flume/change@3`, its code stage has one start, status gives the stage as `code` with no group count while it runs, and the place is submitted once verify delivers (22, 154, 155, S119)

### Requirement: The retry that answers a found

A caller's retry of a stage that ended short having found work and
waits on an answer SHALL be its answer and SHALL count no going-back:
while the stage's agent is kept open for it, the retry SHALL hand that
agent the findings with the answer in its session, the stage carrying
on under the same start; otherwise it SHALL start the stage with a
fresh agent whose prompt carries the findings with the answer (42, 48,
49, 198).

#### Scenario: The retry that answers a fix's found in its session

- **WHEN** a fix's code agent stopped short having found work and is kept open for its answer, and the caller retries code with an answer
- **THEN** that agent is handed the findings and then the answer, code is begun again under its first start with one agent opened, the goings-back stay none, and once code delivers the place is submitted and lands (42, 48, 49, 198)

#### Scenario: The retry that answers a fix's found

- **WHEN** a fix's code agent stopped short having found work and is no longer kept open, and the caller retries code with an answer
- **THEN** code starts once with a fresh agent whose prompt holds the findings and then the answer, the goings-back stay none, and once code delivers the place is submitted and lands (42, 48, 49, 198)

### Requirement: change@5 codes its change with one agent

A place of flume's own change@5 SHALL run its construct, then its code
stage as one start of one agent for every task of the change, whatever
its task groups, then its verify, and SHALL be submitted once verify
delivers the change archived; status SHALL give its code stage as `code`
with no group (22, 30, 154, C.2).

#### Scenario: A bare change runs change@5 through

- **WHEN** a repository whose lock records `flume/change@5` launches `change`, its construct writes a change of four task groups, its code agent ticks every task and goes quiet, and its verify archives the change
- **THEN** the place runs `flume/change@5`, its code stage has one start, status gives the stage as `code` with no group count while it runs, and the place is submitted once verify delivers (22, 154)

### Requirement: change@6 runs its change through propose, apply and verify

A place of flume's own change@6 SHALL run propose, then apply as one
session of one agent for every task of the change, whatever its task
groups, then verify, and SHALL be submitted once verify delivers the
change archived
(flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands).

#### Scenario: A bare change runs change@6 through

- **WHEN** a repository whose lock records `flume/change@6` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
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

### Requirement: change@6's conflicting submission goes back to apply

A change@6 place whose submission conflicts SHALL go back to apply with the merge queue's words, the files contested and the base's revision it tested against, and status SHALL give the submission sent back once more at each going-back. Past three the place SHALL wait in one decision. A run over again SHALL wait on no word of the earlier conflict (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: A conflicting submission goes back to apply

- **WHEN** the merge queue conflicts each of a change@6 place's first four submissions on one file
- **THEN** after each of the first three the region `main` enters apply again, its session prompted with the merge queue's words, the file and the base's revision, and status gives the submission sent back once more; after the fourth the region stands at the decision `waiting`, the submission sent back three times, and the caller's `retry` naming `main` enters apply again

#### Scenario: A run over again holds no earlier conflict

- **WHEN** a change@6 place gone back to apply on a conflict reaches `landing` again
- **THEN** the place's submission waits on no word of the conflict, and is submitted again with no caller's word

### Requirement: change@7 runs its change through as change@6 does

A place of flume's own change@7, or of change@8 to change@15 after it,
SHALL run propose, apply and verify, go back and wait past its bound,
and be submitted once verify delivers the change archived, as a place
of change@6 does
(`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`).

#### Scenario: A bare change runs change@7 through

- **WHEN** a repository whose lock records `flume/change@7` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@7`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A bare change runs change@9 through

- **WHEN** a repository whose lock records `flume/change@9` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@9`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A bare change runs change@10 through

- **WHEN** a repository whose lock records `flume/change@10` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@10`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A bare change runs change@11 through

- **WHEN** a repository whose lock records `flume/change@11` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@11`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A bare change runs change@12 through

- **WHEN** a repository whose lock records `flume/change@12` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@12`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A bare change runs change@13 through

- **WHEN** a repository whose lock records `flume/change@13` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@13`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A bare change runs change@14 through

- **WHEN** a repository whose lock records `flume/change@14` launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@14`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A bare change runs change@15 through

- **WHEN** a repository that locks nothing launches `change`, propose writes a change of four task groups, apply's agent ticks every task and goes quiet, and verify archives the change
- **THEN** the place runs `flume/change@15`, the sessions `main.propose#1/1`, `main.apply#1/1` and `main.verify#1/1` each start once with one agent in `full` from the kind, verify's prompt holds the fake merge queue's checks, and the place is submitted once, after verify delivers

#### Scenario: A change@7 verify finding goes back to apply

- **WHEN** verify's agent of a change@7 place stops short having found work
- **THEN** the region `main` enters apply again, its session `main.apply#2/1` is prompted with the found words, and propose is not entered again
