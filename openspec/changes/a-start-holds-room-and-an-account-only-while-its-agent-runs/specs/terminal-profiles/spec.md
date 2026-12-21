## ADDED Requirements

### Requirement: herdr's kept names what its tidies recorded

The herdr profile's tidy SHALL record each workspace it keeps with what
holds it, and drop those words where it finds a live place's tab there.
`kept` SHALL name each workspace so recorded that no live place's tab is
recorded in, from the records alone, asking herdr nothing (138;
`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: kept asks herdr nothing

- **WHEN** the unit test `herdrs_kept_reads_its_records_and_asks_herdr_nothing` records, over a stand-in herdr that logs each call, one workspace a tidy kept for a person's pane, one recorded with no tidy's words, and one a tidy kept in which a live place's tab is now recorded, and asks `kept`
- **THEN** `kept` names the first with the person's pane and neither other, and the stand-in logs no call (138)

### Requirement: Rex's kept names what its tidies recorded

The Rex profile's tidy SHALL record each window and Rex session it keeps
with what holds it. `kept` SHALL name each window a tidy kept, and each
Rex session so recorded in which no live place's window is recorded,
from the records alone, asking Rex nothing (138;
`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: kept asks Rex nothing

- **WHEN** the unit test `rexs_kept_reads_its_records_and_asks_rex_nothing` records, over a stand-in Rex that logs each call, one window and one Rex session a tidy kept for a person's block, and one Rex session in which a live place's window is now recorded, and asks `kept`
- **THEN** `kept` names the window and the first Rex session with the person's block and not the other, and the stand-in logs no call (138)

## MODIFIED Requirements

### Requirement: herdr shows clues

The herdr profile SHALL show, by `pane report-metadata` and `workspace
report-metadata` with `--source flume`, the pane's stage and state as
its title and the short form of its place's line as its `flume` token,
the row herdr's sidebar shows, and the count of the places on its base
as the workspace's `flume` token, a failure logged and failing nothing
(139, C.5; record 0018). A recorded workspace that herdr answers
`workspace_not_found` SHALL have its record dropped, failing nothing.

#### Scenario: Titles follow a stage

- **WHEN** a stage's agent goes from starting to waiting to working to asking
- **THEN** its pane's title follows each settle that changes it, and a report that fails is logged while the settle goes on (S49)

#### Scenario: The row follows the line

- **WHEN** a change place's code stage keeps working while the change at its head goes from 2 tasks ticked of 5 to 3, and a settle runs against the pinned herdr's server
- **THEN** that settle reports the pane's title and its token `flume=code 1/2 · run 1 · tasks 3/5 · working`, and the next settle, with nothing changed, reports nothing (139)

#### Scenario: A workspace herdr no longer has

- **WHEN** the unit test `a_show_that_herdr_answers_a_workspace_gone_drops_its_record` shows a place's clues over a stand-in herdr that logs each call and answers `workspace_not_found` for one of the base's two recorded workspaces, and then shows new clues and asks `kept` and a tidy of another place on that base
- **THEN** the first show answers shown with nothing failed and drops that workspace's record, and the stand-in logs no later call that names that workspace (139)

### Requirement: What Rex's show answers

The Rex profile's show SHALL answer shown where it set a label, shows
none where the records hold no window of the place and no Rex session of
its base, and failed, naming each not labelled with Rex's words or the
bound, where any was not; a window or Rex session Rex answers not found,
or whose server does not run, SHALL be passed over (139; core.29), and
the record of one Rex answers not found SHALL be dropped.

#### Scenario: A window Rex closed

- **WHEN** the place's agent is closed, so Rex closes the window with its last block, and show runs
- **THEN** the window is passed over with nothing failed, the base's Rex session is labelled, and show answers shown

#### Scenario: A server that does not answer

- **WHEN** the place's server is stopped so that it answers nothing, and show runs
- **THEN** show answers failed within its bound, naming the window and the Rex session not labelled, and nothing waits on Rex (139; core.29)

#### Scenario: Nothing recorded

- **WHEN** show is asked of a place for which the records hold no window and its base no Rex session
- **THEN** it answers shows none, and no Rex call is made

#### Scenario: A window Rex answers not found

- **WHEN** the unit test `a_rex_show_that_rex_answers_a_window_gone_drops_its_record` shows a place's clues over a stand-in Rex that logs each call and answers not found for the place's recorded window, and then shows new clues
- **THEN** the first show passes the window over with nothing failed and drops its record, the base's Rex session is labelled, and the stand-in logs no later call that names that window (139)
