# Spec Delta

## ADDED Requirements

### Requirement: A retry of a run ends each hold that kept it

A retry that starts a run on hold SHALL end, in the write that starts it, the hold on the run's name and the hold on its stage's path. No later entry of the stage SHALL wait on either. A hold that kept nothing of the run SHALL stand (`a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it`).

#### Scenario: The stage's hold ends by a retry of its run

- **WHEN** the engine scenario "statechart: a retry of a held run ends its stage's hold, and the next entry runs" launches a kind with its stage's path on hold, retries the run by its name, and has the kind enter the stage again
- **THEN** the place holds no hold after the retry, and the second entry's run starts with no retry

#### Scenario: A hold put after the run began

- **WHEN** the engine scenario "statechart: a retry of a run no hold kept leaves the stage's hold" retries a lost run of a stage whose path a caller held after the run began
- **THEN** the run starts and the hold on the path stands

### Requirement: The other held runs of an entry stay held

Where a retry of one run ends its stage's hold, each other run of the entry that only that hold kept SHALL stay on hold, by a hold on its own name with the same words, since and maker, ended by a retry of that run (`a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it`).

#### Scenario: Two runs, one retried

- **WHEN** the engine scenario "statechart: a retry of one held run leaves its siblings on hold" holds a stage's path whose entry has two runs, retries the first by its name, reads status, and retries the second by its name
- **THEN** after the first retry one agent runs and the second run is on hold with the hold's words and since, and after the second retry both run and the place holds no hold

### Requirement: A retry by a stage's path gives its words to each run it starts

A retry naming a stage's path SHALL give its words to each run that it starts, each run's own question before them. It SHALL be refused, saying why and with the hold standing, where it has words and the hold alone keeps no run of the stage. Where a run's start is refused, the retry SHALL be refused naming that run and why, and the others SHALL run (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: One run and two

- **WHEN** the engine scenario "statechart: a retry by the stage's path gives each run it starts the words" holds a stage's path of one agent, and in another run of two, and retries the path with words
- **THEN** the prompt of each agent opened holds the words

#### Scenario: No run to read them

- **WHEN** the engine scenario "statechart: a retry with words of a stage with no run on hold is refused" holds a stage's path before the kind enters it and retries the path with words, then with none
- **THEN** the first is refused saying that no run of the stage is there to read them, and the hold stands, and the second ends the hold

### Requirement: A stage sent back gives each run its words until it passes

Each run of the first entry whose sessions run agents after a send-back SHALL keep the send-back's words. A later entry of a stage whose last entry did not pass SHALL keep that entry's, where no newer send-back gave others (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: A run that never began

- **WHEN** the engine scenario "statechart: a run sent back keeps its words through a start that never began" conflicts a statechart place's submission, has the start of `main.build#2/1` never begin, and its caller retries it with words
- **THEN** its agent's prompt holds the merge queue's words, then the retry's

#### Scenario: Entered again from a decision

- **WHEN** the engine scenario "statechart: a stage entered again after a stop keeps the words it was sent back with" stops a sent-back stage's entry at a decision whose answer enters it again
- **THEN** the new entry's agent gets the words that the last entry was sent back with
