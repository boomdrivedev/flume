# Spec Delta

## ADDED Requirements

### Requirement: A command's exit is evidence

`stage.exit` SHALL read the exit of a command stage's run, an integer, for the transitions of the state that runs it, once that run ended with an exit recorded. It SHALL read nothing for a stage of agents, for a run that works or stopped with no exit recorded, for one that began otherwise than recorded, and in any other state (`each-atom-is-bound-to-one-operation-of-one-seam`).

#### Scenario: A guard reads an exit

- **WHEN** update@1's `main.move` has `{ when = { ev = "stage.exit", is = 4 }, to = "passed" }`, and its run exits 4
- **THEN** the region `main` moves to `passed` and no agent opens

#### Scenario: An exit no guard names

- **WHEN** that `main.move` also has `{ when = { final = "failed" }, to = "fix" }`, and its run exits 2
- **THEN** the run reads `failed` and `main.fix`'s agent starts with the failure's words

#### Scenario: The exit is read before the failure

- **WHEN** `main.move` lists its transition on `failed` before its transition on the exit 4, and its run exits 4
- **THEN** the region moves to `passed`, and `main.fix` never starts

#### Scenario: A kind that does not read the exit

- **WHEN** update@1, which reads no `stage.exit`, has its move exit 4
- **THEN** the run reads `failed` and `main.fix`'s agent starts, as for any exit but 0

#### Scenario: A start that differed

- **WHEN** the launcher's word says that the move began otherwise than recorded, and an exit 4 is recorded
- **THEN** no guard on the exit holds, and the run's failure goes to `main.fix`

## MODIFIED Requirements

### Requirement: A launch naming what flume does not bind is refused

A launch of a statechart kind SHALL be refused, naming it and making
nothing, where its statechart names a template other than `stage` and
`command`, a rule other than `every-file`, an evidence other than
`region.entered`, `place.submission`, `place.submissions` and
`stage.exit`, or any effect (4, 175, 178).

#### Scenario: A template flume does not bind

- **WHEN** a statechart kind's state runs `session`
- **THEN** its launch is refused naming the template, and the fakes record no make and no held state (4, 175)

#### Scenario: An atom flume does not bind

- **WHEN** a statechart kind's transition reads `ev = "lamp.switch"`, and another's performs `do = "start_sessions"`
- **THEN** each launch is refused naming the atom, and nothing is made (4, 178)

#### Scenario: A rule flume does not bind

- **WHEN** a stage-template state's agents give `rule = "every-persona-definition"`
- **THEN** its launch is refused naming the rule and the state (4, 175)

#### Scenario: Both templates taken

- **WHEN** a statechart kind runs one state by `stage` and another by `command`
- **THEN** its launch refuses neither template

### Requirement: The run's end submits or waits

Once every top region of a statechart holds a final state and no
session of its place is live, a place whose kind lands SHALL be
submitted as after a last stage's delivery, or end where it holds no
change against its base, and one whose kind does not
land SHALL wait on its caller, or end done for a role's run (111, 114,
130, 176).

#### Scenario: Persona passes and is submitted

- **WHEN** a kind's build stage delivers and its test stage passes, its top region reaching `passed`, and the kind lands
- **THEN** flume submits the place's branch through the merge queue once, as after a last stage's delivery (111, 176, S76)

#### Scenario: A run that does not land

- **WHEN** a statechart kind that does not land reaches a final state in each top region
- **THEN** the place waits on its caller, whose done makes its work over (114, 130)

#### Scenario: Nothing changed

- **WHEN** a kind that lands reaches a final state in each top region, and its branch holds no commit
- **THEN** the place's work is over as `done` and the merge queue is asked for no submission
