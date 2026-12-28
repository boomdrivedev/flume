# Spec Delta

## ADDED Requirements

### Requirement: One settle of one place costs the same whatever other places there are

One settle of one place SHALL read from flume's stores only the events that it did not read before. It SHALL ask the terminal once, about its own place's agent, and the merge queue for its records at most once, where nothing changed that it must act on. While its place's submission is open, it SHALL ask the inbox once, for that place alone. The count of other places SHALL change none of this (`a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: One among 20 and one among 200

- **WHEN** the test `one_settle_costs_the_same_among_20_places_and_200` holds, over real stores and the fakes, a repository of 700 branches with 20 live places on one base and then with 200, settles each once, commits one event of one place whose agent works, and settles that place
- **THEN** that settle reads the new rows alone, the fake terminal logs one ask, of that place's agent, and the fake merge queue at most one, and each count and each log of calls is the same with 200 places as with 20

#### Scenario: A submitted place

- **WHEN** the same test settles a place whose submission is open, once after its base's records moved and once with nothing changed
- **THEN** the fake merge queue logs one read of the records at the first settle and none at the second, and at each one ask of the inbox, for the settled place alone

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
