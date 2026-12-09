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
- **THEN** they are fix@1 and fix@2 on `fix/`, chore@1 and chore@2 on `chore/`, and change@1 to change@6 on `change/`, change@1 to change@5 each with construct, code and verify, change@2's code repeating per task group and the others' not, the stages of change@4, change@5, chore@2 and fix@2 each giving its one agent the mode `full` and no other simple version's stages giving one, all landing, each simple version's last stage's `on_fail` `code`, and change@6 the statechart kind of propose, apply and verify

#### Scenario: Each version's prompts are its own

- **WHEN** flume's own declarations are read
- **THEN** each version's prompts are read from its own directory, change@1's code prompt is the one flume held before change@2, change@2's construct and verify are change@1's, change@3's three prompts are none of change@1's or change@2's, change@4's, chore@2's and fix@2's are as their versions' before them with the one way to ask, and change@5's three and change@6's three are none of an earlier version's (156, 157)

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

### Requirement: change@6 is change@5 as a statechart kind

flume's own change@6 SHALL be a statechart kind on `change/` that
lands, of one region whose stages propose, apply and verify each run
the stage template with one agent in `full` and deliver what change@5's
construct, code and verify deliver: the change written, its tasks
ticked and the change archived
(flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands,
each-next-version-of-a-family-kind-is-a-statechart-kind).

#### Scenario: change@6 read

- **WHEN** flume's own change@6 is read
- **THEN** it is a statechart kind on `change/` that lands and names no landing fix, its region `main` starting at `propose`, its stages `main.propose`, `main.apply` and `main.verify` each one agent in `full` from the kind, delivering the change written, the tasks ticked and the change archived, and each sent back at most three times

#### Scenario: A place launched at change@5 keeps it

- **WHEN** a place launched at change@5 is settled by a flume that holds change@1 to change@6
- **THEN** it keeps change@5's construct, code and verify as its launch read them, no tick is made for it, and status names change@5

### Requirement: change@6's propose commits a change only once it archives cleanly

change@6's propose prompt SHALL have its agent, before it commits the
change, copy the place's `openspec` folder to a scratch folder outside
the place, run `openspec archive <name> --yes` in that copy and
`openspec validate <spec> --type spec --strict` there for each spec the
change's deltas write, and fix each fault in the place's change; no
part of the check SHALL be a profile's, and flume SHALL run none of it
(open-changes-archive-cleanly).

#### Scenario: propose's prompt names the archive check

- **WHEN** change@6's propose prompt is rendered for a place named `plan`
- **THEN** after `openspec validate plan --strict` it has its agent copy the place's `openspec` folder to a scratch folder outside the place, run `openspec archive plan --yes` and `openspec validate` with `--type spec --strict` for each spec of the change's deltas in that copy, fix each fault in the place's change and never in the copy or the place's own specs, and commit the change only once each passes

#### Scenario: The check is the agent's alone

- **WHEN** change@6's propose prompt is rendered for a place
- **THEN** every part it holds is filled from flume's own prompt vocabulary, it names no command of the repository's own and no merge queue's, and propose delivers the change written, as change@5's construct does

#### Scenario: apply checks again where it writes specs

- **WHEN** change@6's apply prompt is rendered for a place named `plan`
- **THEN** wherever its agent writes the change's specs it runs `openspec validate plan --strict` and the same archive check in a scratch copy of the place's `openspec` folder, and commits what it wrote only once each passes

### Requirement: change@6's apply and verify ask what change@5's code and verify ask

change@6's apply prompt SHALL work every task of the change as
change@5's code prompt does, and, sent back with words, restore an
archived change and `git merge` a conflict's base revision first,
never rebasing; its verify prompt SHALL run the whole checks once,
commit `verify.md`, and archive the change or stop short having found
work, as change@5's verify does (22, 112, C.2).

#### Scenario: apply sent back with a conflict

- **WHEN** change@6's apply prompt is rendered with a conflict's words naming the files contested and the base's revision
- **THEN** it tells the agent to `git merge` that revision into the place's branch, resolve those files and commit, before anything else, and never to rebase (112)

#### Scenario: apply sent back after an archive

- **WHEN** change@6's apply prompt is rendered for a place named `plan` with a verify's words
- **THEN** it tells the agent to undo an archive of the change first, in one commit, then fix what the words name and record the fix as a ticked task naming its own check

#### Scenario: verify archives or stops short

- **WHEN** change@6's verify prompt is rendered for a place named `plan`
- **THEN** it runs the repository's whole checks once, commits `verify.md` in the change's directory, archives the change with `openspec archive plan --yes` where the checks pass and the work holds, and otherwise archives nothing and stops short having found work, so the change goes back to apply
