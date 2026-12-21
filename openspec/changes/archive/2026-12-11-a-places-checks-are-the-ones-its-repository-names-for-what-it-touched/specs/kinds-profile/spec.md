## MODIFIED Requirements

### Requirement: flume's own three kinds and their prompts

flume's own kinds SHALL be built into the binary one declaration per
version, each with its prompts beside it, and each read like any other:
fix@1, fix@2, chore@1, chore@2 and change@1 to change@5 as C.2 and
records 0064 and 0077 give them, change@2's code stage repeating per
task group and every other change's not, each prompt naming its
deliverable and the way to stop short, and none asking for a submit, a
push or a rebase (22, 28, 71, 140, 157, C.2).

#### Scenario: The kinds built in

- **WHEN** flume's own kinds are read
- **THEN** they are fix@1 and fix@2 on `fix/`, chore@1 and chore@2 on `chore/`, and change@1 to change@7 on `change/`, change@1 to change@5 each with construct, code and verify, change@2's code repeating per task group and the others' not, the stages of change@4, change@5, chore@2 and fix@2 each giving its one agent the mode `full` and no other simple version's stages giving one, all landing, each simple version's last stage's `on_fail` `code`, and change@6 and change@7 the statechart kinds of propose, apply and verify

#### Scenario: Each version's prompts are its own

- **WHEN** flume's own declarations are read
- **THEN** each version's prompts are read from its own directory, change@1's code prompt is the one flume held before change@2, change@2's construct and verify are change@1's, change@3's three prompts are none of change@1's or change@2's, change@4's, chore@2's and fix@2's are as their versions' before them with the one way to ask, and change@5's three, change@6's three and change@7's three are none of an earlier version's (156, 157)

#### Scenario: No prompt asks to submit

- **WHEN** every prompt of flume's own kinds is rendered for a place
- **THEN** each holds `flume needs` and none holds a submit, a push or a rebase, nor a merge but the base's in a conflict's words (28, 71, 112)

#### Scenario: A place launched at change@1

- **WHEN** a place launched at change@1 is settled by a flume that holds change@1 and change@2
- **THEN** it keeps change@1's stages as its launch read them, its code stage not repeating, and status names change@1 (21)

#### Scenario: A place launched at change@2

- **WHEN** a place launched at change@2 is settled by a flume that holds change@1 to change@5
- **THEN** it keeps change@2's stages as its launch read them, its code stage repeating per task group, and status names change@2 (21)

#### Scenario: A place launched at change@3

- **WHEN** a place launched at change@3 is settled by a flume that holds change@1 to change@5
- **THEN** it keeps change@3's stages and prompts as its launch read them, its kind giving its agents no mode, and status names change@3 (21)

## ADDED Requirements

### Requirement: change@7 is change@6 whose prompts ask for the merge queue's checks

flume's own change@7 SHALL be change@6's statechart at version 7, on
`change/`, landing, its stages propose, apply and verify each one agent
in `full` sent back at most three times, with three prompts of its own
that ask for `{{checks}}` and name no merge queue
(`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`,
`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`).

#### Scenario: change@7 read

- **WHEN** flume's own change@7 is read
- **THEN** it is a statechart kind on `change/` that lands and names no landing fix, its region `main` starting at `propose`, its states and transitions change@6's, its stages `main.propose`, `main.apply` and `main.verify` each one agent in `full` delivering the change written, the tasks ticked and the change archived, and each sent back at most three times

#### Scenario: Its prompts name no merge queue

- **WHEN** change@7's three prompts are read as written
- **THEN** each asks for `{{checks}}`, and none holds `sluice` or any merge queue's command

#### Scenario: A place launched at change@6 keeps it

- **WHEN** a place launched at change@6 is settled by a flume that holds change@1 to change@7
- **THEN** it keeps change@6's statechart and prompts as its launch read them, and status names change@6

### Requirement: change@7's verify runs the merge queue's checks once

change@7's verify prompt SHALL have its agent run `{{checks}}` once in
the place, on the branch as it stands, with nothing after it, and run no
wider suite or layer of its own choosing, fixing nothing itself and
running it no second time; it SHALL then check the work, commit
`verify.md` with the checks' outcome, and archive the change or stop
short having found work, as change@6's verify does
(`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`).

#### Scenario: verify's prompt runs the checks once

- **WHEN** change@7's verify prompt is rendered for a place named `plan` on `main` whose repository binds the fake merge queue
- **THEN** it tells the agent to run `queue-checks main` once, with no command after it, and no wider suite or layer of its own choosing, to fix nothing and run it no second time, and it never asks for the repository's whole checks

#### Scenario: verify archives or stops short

- **WHEN** change@7's verify prompt is rendered for a place named `plan`
- **THEN** it commits `verify.md` in the change's directory with the checks' outcome, archives the change with `openspec archive plan --yes` where the checks pass and the work holds, and otherwise archives nothing and stops short having found work, so the change goes back to apply

### Requirement: change@7's propose and apply give no task the merge queue's checks

change@7's propose prompt SHALL give each task the narrowest check that
shows it done, and no task `{{checks}}`, a suite or a layer; its apply
prompt SHALL run each task's own check and, while it codes, one test by
name, never `{{checks}}` or a suite or layer of its own choosing; each
SHALL otherwise ask what change@6's propose and apply ask
(`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`).

#### Scenario: propose's tasks

- **WHEN** change@7's propose prompt is rendered for a place named `plan` on `main` whose repository binds the fake merge queue
- **THEN** it gives each task one test by name, one package's tests or a lint of the files the task touches, says no task runs `queue-checks main` or a suite or layer, says verify runs `queue-checks main` once after every task is done, and checks the change archives cleanly in a scratch copy of the specs before it commits, as change@6's propose does

#### Scenario: apply's checks

- **WHEN** change@7's apply prompt is rendered for a place named `plan` on `main` whose repository binds the fake merge queue
- **THEN** it runs each task's own check as the task names it and allows one test by name while the agent codes, says it runs neither `queue-checks main` nor a suite or layer of its own choosing, and says verify runs `queue-checks main` once after it

#### Scenario: apply sent back

- **WHEN** change@7's apply prompt is rendered for a place named `plan` with a conflict's words naming the files contested and the base's revision
- **THEN** it tells the agent to `git merge` that revision, resolve those files and commit before anything else, never to rebase, and to undo an archive of the change first where verify archived it, as change@6's apply does
