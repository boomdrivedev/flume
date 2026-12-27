# Spec Delta

## ADDED Requirements

### Requirement: One settle of one place costs the same whatever other places there are

One settle of one place SHALL read from flume's stores only the events that it did not read before. It SHALL ask the terminal once, about its own place's agent, and the merge queue at most once, where nothing changed that it must act on. The count of other places SHALL change none of this (`a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: One among 20 and one among 200

- **WHEN** the test `one_settle_costs_the_same_among_20_places_and_200` holds, over real stores and the fakes, a repository of 700 branches with 20 live places on one base and then with 200, settles each once, commits one event of one place whose agent works, and settles that place
- **THEN** that settle reads the new rows alone, the fake terminal logs one ask, of that place's agent, and the fake merge queue at most one, and each count and each log of calls is the same with 200 places as with 20

#### Scenario: A submitted place

- **WHEN** the same test settles a place whose submission is open, once after its base's records moved and once with nothing changed
- **THEN** the fake merge queue logs one ask at the first settle and none at the second

#### Scenario: A base place

- **WHEN** the same test settles a base place with 20 places on its branch and then with 200, each time after one new event of the base place
- **THEN** each settle reads the new rows alone, and the store gives out the events of no place that did not move

### Requirement: A restart reads no old event again

A restart of a stage SHALL read from flume's stores only the events that flume host did not read before, however often the stage started. The count of its earlier runs SHALL change none of this.

#### Scenario: Nine restarts of one stage

- **WHEN** the test `the_ninth_restart_reads_no_more_old_rows_than_the_first` ends one stage's agent over real stores and the fakes and retries the stage, nine times, and counts the rows that each restart and the settle after it read
- **THEN** each of the nine, the ninth as the first, reads no row that was read before

### Requirement: A settle reads its place's agent from the terminal once

One settle SHALL ask the terminal for the state of its place's agent once, and use that answer at each step. After an act on that agent it SHALL ask again before it uses the state. Before it ends an agent it SHALL read the agent's state anew (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: An agent that begins to work before its close

- **WHEN** the engine scenario "settle: a settle asks the terminal once of its place's agent, and anew before it ends it" settles a fix whose agent works, then one whose agent delivered and is quiet, then one whose agent reads working again just before its close
- **THEN** the first settle logs one ask of the terminal, the second asks anew before the close, and the third closes nothing

### Requirement: A place with nothing submitted asks the merge queue nothing

A settle of a place that has nothing submitted SHALL ask the merge queue nothing, and SHALL read what flume host heard of its branch. A landing or an entry that a hand made SHALL be acted on where it was heard, else at the place's submit, which reads the records first. A settle that names no place SHALL read each repository once for all such places that nothing was heard of.

#### Scenario: Nothing heard

- **WHEN** the engine scenario "submit: a place with nothing submitted asks the merge queue nothing" has the fake merge queue hear nothing, settles a fix at work, has a hand land its branch, settles the fix again, and then has its stage deliver
- **THEN** the two settles log no ask of the merge queue, and the settle that would submit reads the landing, submits nothing and tidies the fix

#### Scenario: A settle that names no place

- **WHEN** the same scenario holds three such fixes of one repository, one landed by a hand, and settles naming no place
- **THEN** the fake merge queue is read once, and the landed fix is over and tidied

### Requirement: A submitted place's state comes from what was heard

A settle of a place that has something submitted SHALL read its entry from what flume host heard by its subscription, and SHALL ask the merge queue for its records only where nothing is heard (`flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: Heard, then not heard

- **WHEN** the engine scenario "submit: a submitted place reads what was heard, and asks where nothing is" settles a fix whose submission is open while the fake merge queue hears, then while it hears nothing, and lands the entry in each of two runs
- **THEN** the settles that hear log no read of the records, those that do not log one each, and both runs end the fix as landed once

### Requirement: An open submission's inbox is asked where an outcome can wait

A settle of an open submission whose records are heard SHALL ask the inbox where flume read none whole since the submit or its start, where the records give an entry of the place's decided, refused its landing or gone, where the branch is held under an entry that is not a request's, and where an outcome is not yet confirmed or the last inbox was not read whole. At every other settle it SHALL ask the inbox nothing (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Asked once, then at the end

- **WHEN** the engine scenario "submit: an open submission's inbox is asked where an outcome can wait" settles a submitted fix four times while its entry stays open, then after a restart, then once the entry failed with the inbox unread, and then with it read
- **THEN** the inbox is asked at the first of the four, at the first after the restart, and at each of the last two, the failure is acted on once and confirmed, and no other settle asks it

## MODIFIED Requirements

### Requirement: A submission's outcome is collected at the settles that follow

A settle of a place whose submission is open SHALL collect the outcomes that wait for it in the merge queue's inbox, where one can wait, and act on each once. It SHALL drive the place's base one round through step, once per repository and base in one command. It SHALL never submit the place anew for an open submission. An outcome handed again SHALL count as no step taken, so it never keeps a settle from reading the place's stage.

#### Scenario: A restart while under test

- **WHEN** the core is rebuilt over the same fakes while a change's submission is under test, and the fake merge queue lands it before the next settle
- **THEN** that settle collects the landing, never submits anew, and tidies the place (S34)

#### Scenario: Two places on one base

- **WHEN** one settle of every place finds two places' submissions open on one base
- **THEN** the fake merge queue's log holds one step for that base

#### Scenario: An outcome handed again

- **WHEN** a change's submission fails, the merge queue hands that failure again at every inbox after, and code, sent back, ticks every task and goes quiet
- **THEN** the settle that sent code back reads its prompt received, the next settle ends code and starts verify, and the failure is acted on once: one submission and one going-back (40, 46, 74, 133)

### Requirement: No inbox for a place with no submission open

A settle of a place that Flume has not submitted, or whose submission's outcome it holds, SHALL ask the merge queue's inbox nothing, but at two times: once as it submits the place anew after an outcome, when nothing pending is the new submission's outcome, and once before it tidies a place that landed.

#### Scenario: The inbox is asked only while the submission is open

- **WHEN** a fix is settled before its submission, while its submission is open, while its fix round runs after the fake merge queue failed it with an outcome left pending for the place, and as its next delivery submits it anew
- **THEN** no inbox is asked before the submission or while the fix round runs, the inbox is asked at the first settle while it is open and at the one that reads it decided, the inbox is collected as it is submitted anew, the outcome left pending sends the place back no more, and the new submission lands (111, 133, 99, 101)

#### Scenario: A decided submission asks no inbox

- **WHEN** the fake merge queue withdraws a place's submission, or refuses it, and the place is settled again
- **THEN** the place waits for its caller and that settle asks the inbox nothing (112, 133)
