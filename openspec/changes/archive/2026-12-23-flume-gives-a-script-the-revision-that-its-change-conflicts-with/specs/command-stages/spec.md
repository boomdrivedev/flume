# Spec Delta

## ADDED Requirements

### Requirement: A command's run after a conflict is given the revision tested against

While the place's newest submission stands in conflict, flume SHALL give each command stage's run, a retry's among them, `FLUME_CONFLICT_REVISION` in its environment: the base's revision that the merge queue tested against. A run started at any other time SHALL be given no such variable. flume SHALL merge, rebase and commit nothing itself (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`, `flume-never-keeps-a-place-current-with-its-base`).

#### Scenario: A conflict runs the move again

- **WHEN** update@1's state `passed` sends a conflict to `main.move`, its first move commits, and the merge queue finds the place's first submission in conflict
- **THEN** the fake terminal's run of `main.move#1/1` gives no `FLUME_CONFLICT_REVISION`, its run of `main.move#2/1` gives it the base's revision that the merge queue tested against, no agent opens, and the fakes record no merge, rebase or commit of flume's

#### Scenario: The move made again is submitted again

- **WHEN** the run of `main.move#2/1` commits on the place's branch and exits 0
- **THEN** the place is submitted a second time with no caller's act and no agent opened, and its goings-back are one

#### Scenario: A failed submission gives no revision

- **WHEN** update@1's state `passed` sends a failed submission and a conflict to `main.move`, the first submission conflicts and the second fails
- **THEN** the run of `main.move#2/1` gives `FLUME_CONFLICT_REVISION` and the run of `main.move#3/1` gives none

#### Scenario: A retry after a conflict

- **WHEN** the run of `main.move#2/1` failed past the move's bound, and the caller retries `main.move`
- **THEN** its command runs again under start 2, and that run gives `FLUME_CONFLICT_REVISION` the same revision

### Requirement: The start's record holds the conflict's revision by its digest

The start's record of a run that is given `FLUME_CONFLICT_REVISION` SHALL hold the variable's digest beside those of the run's other variables, and no value. A run that begins without it, or with another revision, SHALL have begun otherwise and run nothing (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A run that lost its revision

- **WHEN** flume's launcher asks for the start of `main.move#2/1`, run after a conflict, with every variable of the run but `FLUME_CONFLICT_REVISION`
- **THEN** its word reads not matched, names `FLUME_CONFLICT_REVISION` alone as the variable that differed, and holds no revision

### Requirement: The kind's agent takes over a conflict its command failed on

Where a command stage's run fails while the place's newest submission stands in conflict, and no agent was given the conflict's words, the next stage that runs agents SHALL start with those words, the files contested and the revision tested against among them, and then the command's failure.

#### Scenario: The move fails after a conflict

- **WHEN** the run of `main.move#2/1`, run after a conflict, exits 2, and `main.move` sends its failure to `main.fix`
- **THEN** `main.fix`'s one agent starts with a prompt that holds the merge queue's words, the files contested, the base's revision tested against, and then that `main.move#2/1` exited with 2 and where its output lies

#### Scenario: A move that fails before any conflict

- **WHEN** the run of `main.move#1/1` exits 2 before the place was ever submitted
- **THEN** `main.fix`'s prompt holds the move's failure and no word of a conflict

### Requirement: A conflict its command took in is told to no later agent

Once a command stage's run that was given a conflict's revision delivers and its stage passes, flume SHALL give the conflict's words to no stage entered after it.

#### Scenario: A stage of agents after the move

- **WHEN** a kind sends a conflict to `main.move`, whose pass goes on to `main.check`, a stage of one agent, and the move run after the conflict delivers
- **THEN** `main.check`'s agent starts with a prompt that holds no word of the conflict

### Requirement: A command's tries after a conflict keep to the kind's limit

A conflict that a kind sends to a command stage SHALL count as one going-back of the submission, as one sent to an agent does. Where the kind's transitions take a conflict no further, the place SHALL wait on its caller with the merge queue's words. A kind that sends a conflict to a stage of agents SHALL run that stage as before (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: Conflicts past the kind's limit

- **WHEN** update@1's state `passed` sends a conflict to `main.move` while `place.submissions` is at most 2, and the merge queue finds the place's first three submissions in conflict
- **THEN** the move runs three times, no fourth run starts, the place's goings-back are two, and the place waits on its caller with the third conflict's words

#### Scenario: A kind that sends a conflict to its agent

- **WHEN** update@1's state `passed` sends a conflict to `main.fix`, and the merge queue finds the place's first submission in conflict
- **THEN** `main.fix`'s agent starts with the merge queue's words, the files contested and the revision, and `main.move` does not run again
