# place-line Specification

## Purpose
A place's one line: its kind and name, its kind's version, its current
stage with a repeating stage's group and how many times it started, its
change's tasks ticked, and its state in one word; read from the place's
held state, the change at its head and its agent's own record alone,
never the terminal or the merge queue, so it can be asked at every
render of an agent's pane; and the same words in status, the status
line, the sidebar and the popup.

## Requirements

### Requirement: A place's line holds its parts

The core SHALL give every place one line: `<kind>--<name>`, `<kind>@<version>`, its current stage as its label gives it, a repeating stage's group with it, `run <n>` for that stage's starts, `tasks <t>/<n>` for its change's tasks at the head, and its state, joined by ` · `, a part it has none of left out; and the same line less its name and kind as its short form (48, 56, 139, 142).

#### Scenario: A change@2 place at its code stage's first group

- **WHEN** a change@2 place named parser runs its code stage's first repetition, its change holding two task groups and three tasks, none ticked, its agent started
- **THEN** its line is `change--parser · change@2 · code 1/2 · run 1 · tasks 0/3 · working` and its short form `code 1/2 · run 1 · tasks 0/3 · working` (142)

#### Scenario: A fix with no change

- **WHEN** a fix place named parser runs its code stage's second start, its agent started
- **THEN** its line is `fix--parser · fix@1 · code · run 2 · working`, with no tasks part (48)

#### Scenario: A landed place

- **WHEN** a fix place named parser landed and was tidied, kept for an end pending
- **THEN** its line is `fix--parser · fix@1 · landed`, with no stage, run or tasks part (63)

### Requirement: A place whose answer is being taken says so

While a take on the answer to the stop-short a place waits on holds,
the line's state SHALL be `answer being taken`, read after `stalled`
and before `hibernating` (42, 75).

#### Scenario: An answer being taken

- **WHEN** a place's construct stopped short needing an answer, and a take on its answer holds
- **THEN** its line's state is `answer being taken`, and once the take is let go, `waiting on an answer` (42, 75)

### Requirement: A line asked alone reads only what it holds

A line asked alone SHALL read the place's held state, the change at the place's head where its kind has a change, and the live agent's asking mark from its profile where its profile builds asking, and nothing else: no terminal operation, no merge-queue operation and no host reading. It SHALL write nothing and start nothing, and a change it cannot read SHALL leave the tasks and the group out (57, 58).

#### Scenario: Nothing called and nothing written

- **WHEN** a place's line is asked alone over the fakes while its code agent works
- **THEN** the fake terminal and the fake merge queue record no call, and the fake store's version of the place is unchanged (57)

#### Scenario: A change that cannot be read

- **WHEN** a change@2 place's line is asked while the fake change cannot read its change
- **THEN** the line is given with no tasks part and the stage's name alone (58)

### Requirement: A session that is not its stage's agent says so

Where the line is asked for a session whose identity is not the current stage's live start, its full form SHALL end `· this session is not its agent`, and its short form SHALL not (35, 140).

#### Scenario: A repetition's earlier agent

- **WHEN** a change@2 place's code stage moved to its second repetition while its first repetition's agent is still quiet, and the line is asked with the first agent's identity
- **THEN** the line names `code 2/2` and ends `· this session is not its agent` (140)

### Requirement: The line alone and in status agree

A place's line in status SHALL be the line asked alone at the same state, so the command line, the MCP status, the sidebar and the popup give one place's line in the same words (60; S14).

#### Scenario: Asked two ways

- **WHEN** status and the line alone are asked of one place over the same fakes
- **THEN** status's line equals the line asked alone (S14)

### Requirement: A place waiting on its session

Where a place's stage waits for room while a process runs the
conversation its start would carry, or flume cannot read whether one
does, the line's state SHALL be `waiting on its session` in the place
of `waiting for room` (49, 139, 207). It SHALL be so as flume last read
the session, which it reads again only once the host has room for the
stage (`a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: A lost talk retried while its session runs

- **WHEN** a lost talk is retried while its session is scripted live
- **THEN** its line's state is `waiting on its session`, still so once the session ends while the host has no room, and talk starts once the host has room (49, 70, 207)

### Requirement: The line reads asking from the held state where the profile reads none

Where the live agent's profile does not build asking, the line's state SHALL be `asking` where it would be for a profile's asking mark, while the last settle that read its stage's end read the agent asking. It SHALL read this from the place's held state, and from no terminal (`flumes-list-answers-at-once-from-the-held-state`).

#### Scenario: An agent whose terminal reads it asking

- **WHEN** a place's begun code agent reads the five from its terminal, and a settle reads it asking, then a later settle reads it working
- **THEN** its line's state is `asking` after the first settle and `working` after the second, and the line asked alone calls no terminal

### Requirement: A line says submitted only while the merge queue has the submission

A place's line SHALL say `submitted` only while its submit is unanswered, or while it has a submission with no verdict and no wait on its caller (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: Submitted, and not

- **WHEN** the unit test `a_line_says_submitted_only_while_the_merge_queue_has_it` reads the line of a place being submitted, of one with an open entry, of one with an open request, of one with a verdict and of one the merge queue holds nothing of
- **THEN** the first three say `submitted` and neither of the others does

### Requirement: The line says that a place waits on a finish

Where a place waits on its caller's finish of a manual stage that delivered, its line's state SHALL be `waiting on finish`, in the order's place of `waiting on done` (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A manual last stage of a kind that lands

- **WHEN** the manual last stage of a kind that lands delivers
- **THEN** its line's state is `waiting on finish`, and no longer so after the finish

### Requirement: The line gives a place's state in one word

The state SHALL be the first of: being made; landed, dropped, failed or done; stalled; hibernating; cut off; waiting for a retry; waiting on an answer; asking; lost; never begun; not ready; refused; stopped; past its bound; submission refused; landing refused; waiting on done; waiting for room; starting; asking, as its profile reads; stuck; in conversation; agent unread; working; submitted; else the stage's state (12, 27, 34, 38, 42, 45, 47, 48, 51, 63, 70, 90, 112, 114, 75, 118, 130, 212).

#### Scenario: A run that failed at its kind's end

- **WHEN** a command's run that failed took a place whose kind lands nothing to its kind's end
- **THEN** its line's state is `failed`, never `done`

#### Scenario: A stage that its kind has wait, then a stall

- **WHEN** a place's kind has its code stage wait for its caller, and five minutes later the place is stalled
- **THEN** its line's state is `waiting for a retry`, and then `stalled` (47, 130)

#### Scenario: A stop-short that needs an answer

- **WHEN** a place's construct stage stopped short needing an answer
- **THEN** its line's state is `waiting on an answer` (42)

#### Scenario: An agent asking a person

- **WHEN** a place's code agent has started and its profile's asking mark stands
- **THEN** its line's state is `asking`, and once the mark is cleared, `working` (90)

#### Scenario: Starting and waiting for room

- **WHEN** one place's code agent is opened and has not said it started, and another place's first stage waits for room on the host
- **THEN** the first's line's state is `starting` and the second's `waiting for room` (35, 70)

#### Scenario: Submitted, then landed

- **WHEN** a fix place's last stage delivered and flume submitted it, and a later settle reads its landing
- **THEN** its line's state is `submitted`, and after that settle `landed` (48, 63)

#### Scenario: A landing the forge refused

- **WHEN** a place's submission is read held, the forge having refused its landing, and five minutes pass
- **THEN** its line's state is `landing refused`, and then `stalled` (112, 130)

#### Scenario: Hibernating, then resumed

- **WHEN** a place's talk conversation hibernates, and its caller resumes it on a host with room
- **THEN** its line's state is `hibernating`, and once the resumed agent has its prompt, `in conversation` (109, 212, 213)

#### Scenario: Hibernated waiting on its answer

- **WHEN** a place's code agent, kept open for its answer, hibernated at the end of its time, and the place's stall bound has not passed
- **THEN** its line's state is `waiting on an answer` (42, 212)

#### Scenario: An agent flume cannot read

- **WHEN** a place's begun code agent's state cannot be read at the settles of an hour, and a later settle reads it waiting
- **THEN** its line's state is `agent unread`, and after that settle `working` (31, 90)
