# Spec Delta

## ADDED Requirements

### Requirement: A run that ended takes one retry for an amendment

Where every top region holds a final state, no agent of the place is live, the place is not in the merge queue and an amendment has reached no agent, a retry of the newest session that ran an agent SHALL start one fresh agent of that session. No region SHALL move for it. Once that session delivers, the run's end SHALL be read again, so that a kind that lands is submitted. Where it ends in another way, the place SHALL wait on its caller.

#### Scenario: A change whose verify is over

- **WHEN** the engine scenario `amendments: a statechart run that ended takes the retry that status names` amends a place of a kind of three agent stages after its run ended, and runs the retry that status names
- **THEN** the retry names the last stage's session, one fresh agent of it starts with the amendment at the end of its prompt, each region stays in its final state, and the place is submitted one time once the session delivers

#### Scenario: Any other retry of an entry that is over

- **WHEN** the engine scenario `amendments: a retry of an earlier session of a run that ended is refused` retries that place's first session
- **THEN** it is refused naming the retry of the newest session, and no agent opens

#### Scenario: The retried session stops short

- **WHEN** the engine scenario `amendments: a retried session of a run that ended waits on its caller where it stops short` has that fresh agent stop short with found work
- **THEN** the place is not submitted, no region moves, and the place waits on its caller with the agent's words

## MODIFIED Requirements

### Requirement: A session of an entry that is over starts no agent

A session whose stage no longer works at its entry SHALL start no agent, but for an amendment after the run's end, and any other retry naming it, forced or not, SHALL be refused naming the sessions of the entry that works and each one's `flume retry <place> --stage <session>`, or, with none, each decision standing and its answer. Before a session starts, flume SHALL end each live agent of such a session as an unforced stop would, and the session SHALL wait, its count not begun, while one works.

#### Scenario: A retry of an entry that is over

- **WHEN** the conformance scenario "a retry naming a session of a stage's entry that is over is refused" retries `main.build#1/1` once test found work and build was entered again
- **THEN** the retry is refused naming `main.build#2/1`, no agent opens, and `main.build#1/1` stays delivered (30, 49, 175)

#### Scenario: A decision's retry, then the older entry's

- **WHEN** the conformance scenario "a decision's retry, then a retry with words of the entry the decision ended, runs one agent" answers `retry` to the decision `main.work#1/1`'s stop left standing, then retries `main.work#1/1` with words, unforced and forced, as a caller did on 2026-12-18
- **THEN** the answer starts `main.work#2/1`; each retry is refused naming `main.work#2/1` and `flume retry <place> --stage main.work#2/1`, no agent opens, and `main.work#2/1` is the one agent that runs (30, 49, 176)

### Requirement: The run's end submits or waits

Once every top region of a statechart holds a final state and no
session of its place is live, a place whose kind lands SHALL be
submitted as after a last stage's delivery, or end where it holds no
change against its base, and one whose kind does not
land SHALL end done with no caller's word, or wait for that word where
the stage that a top region ran last is manual (111, 114, 130, 176).
Either SHALL first wait on its caller where an amendment has reached no agent.

#### Scenario: Persona passes and is submitted

- **WHEN** a kind's build stage delivers and its test stage passes, its top region reaching `passed`, and the kind lands
- **THEN** flume submits the place's branch through the merge queue once, as after a last stage's delivery (111, 176, S76)

#### Scenario: A run that does not land

- **WHEN** a statechart kind that does not land, its last stage auto, reaches a final state in each top region
- **THEN** the place's work is over as `done` with no caller's word, and the merge queue is asked for no submission (114, 130)

#### Scenario: A run that does not land and ends in a manual stage

- **WHEN** a statechart kind that does not land, its last stage manual, reaches a final state in each top region
- **THEN** the place waits on its caller, whose done makes its work over (114, 130)

#### Scenario: A run that asks or fails

- **WHEN** a session of a statechart kind that does not land asks its caller, is lost, fails with an exit that no transition takes, or leaves a decision standing
- **THEN** the place stands and waits on its caller for that (114, 130)

#### Scenario: Nothing changed

- **WHEN** a kind that lands reaches a final state in each top region, and its branch holds no commit
- **THEN** the place's work is over as `done` and the merge queue is asked for no submission

#### Scenario: An amendment that no agent has

- **WHEN** the engine scenario `amendments: a run that ended waits on its caller for one` amends a place of a landing statechart kind, and one of a kind that does not land, as the last session ends
- **THEN** neither place is submitted or over, and each waits on its caller for the retry of its newest session
