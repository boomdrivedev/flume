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
- **THEN** they are fix@1 and fix@2 on `fix/`, chore@1 and chore@2 on `chore/`, and change@1 to change@9 on `change/`, change@1 to change@5 each with construct, code and verify, change@2's code repeating per task group and the others' not, the stages of change@4, change@5, chore@2 and fix@2 each giving its one agent the mode `full` and no other simple version's stages giving one, all landing, each simple version's last stage's `on_fail` `code`, and change@6 to change@9 the statechart kinds of propose, apply and verify

#### Scenario: Each version's prompts are its own

- **WHEN** flume's own declarations are read
- **THEN** each version's prompts are read from its own directory, change@1's code prompt is the one flume held before change@2, change@2's construct and verify are change@1's, change@3's three prompts are none of change@1's or change@2's, change@4's, chore@2's and fix@2's are as their versions' before them with the one way to ask, change@5's three, change@6's three and change@7's three are none of an earlier version's, change@8's propose is change@7's and its apply and verify are change@7's with one paragraph added, and change@9's verify is change@8's and its propose and apply are change@8's with one paragraph added (156, 157)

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

### Requirement: change@8 is change@7 whose apply and verify ask their caller

flume's own change@8 SHALL be change@7's statechart at version 8, its
propose prompt change@7's and its apply and verify prompts change@7's
with one paragraph after the way to stop short: a question only the
caller can settle needs an answer, and found work is what the stage
before settles. A change named with no version, where the repository's
lock records change@8, SHALL run change@8 as released
(`a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles`).

#### Scenario: change@8 read

- **WHEN** flume's own change@8 is read
- **THEN** it is change@7's statechart at version 8, its propose prompt change@7's, and its apply and verify prompts change@7's with the one paragraph added

#### Scenario: apply asks its caller

- **WHEN** change@8's apply prompt is rendered for a place named `plan`
- **THEN** after `flume needs` it says that a design choice, a ruling or a fact outside the repository is a question only its caller can settle, which it stops short with as needing an answer and never as found work, the place waiting with the agent kept open for the answer, and that it stops short having found work only for what the propose stage settles itself

#### Scenario: verify asks its caller

- **WHEN** change@8's verify prompt is rendered for a place named `plan`
- **THEN** after `flume needs` it says that a design choice, a ruling or a fact outside the repository is a question only its caller can settle, which it stops short with as needing an answer and never as found work, the place waiting with the agent kept open for the answer, and that it stops short having found work only for what the apply stage settles itself

#### Scenario: A bare change runs change@8, and change@7 is as released

- **WHEN** a change named with no version, in a repository whose lock records `flume/change@8`, and one named change@7 are launched by a flume that holds change@1 to change@9
- **THEN** status names the first `flume/change@8` and the second `flume/change@7`, change@8's propose and apply hold no test of a claim, change@7's apply and verify hold no question for the caller, and change@7 and change@8 each hash to the hash its release recorded

## ADDED Requirements

### Requirement: change@9 is change@8 whose propose and apply propose only a claim that guides other work

flume's own change@9 SHALL be change@8's statechart at version 9, its
verify prompt change@8's, and its propose and apply prompts change@8's
with one paragraph before the way to stop short: the agent proposes a
claim to Boom only where an agent doing a different change in the
claim's scope would make a mistake without it. A change named with no
version SHALL run change@9
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).

#### Scenario: change@9 read

- **WHEN** flume's own change@9 is read
- **THEN** it is change@8's statechart at version 9, its verify prompt change@8's, and its propose and apply prompts change@8's with the one paragraph added before the paragraph that holds `{{needs}}`

#### Scenario: propose proposes only a claim that guides other work

- **WHEN** change@9's propose prompt is rendered for a place named `plan`
- **THEN** before `flume needs` it holds, as a paragraph of its own, "Before you propose a claim to Boom, ask whether an agent doing a different change in the claim's scope, the whole system, a context or the repository, would make a mistake without it. Propose only an invariant or a decision that passes, as a new version of the claim that covers it where one stands. What the change builds, its requirements, flags, file layouts, event fields and algorithms, stays in the change's OpenSpec specs and design. Where the repository's instructions ask that each rule or decision a change makes be proposed, propose only what passes the test."

#### Scenario: apply proposes only a claim that guides other work

- **WHEN** change@9's apply prompt is rendered for a place named `plan`
- **THEN** before `flume needs` it holds the same paragraph as change@9's propose, and after `flume needs` the question for its caller that change@8's apply holds

#### Scenario: verify is change@8's

- **WHEN** change@9's verify prompt is rendered for a place named `plan`
- **THEN** it is change@8's verify rendered for the same place, and holds no test of a claim

#### Scenario: A bare change runs change@9

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@9, in a repository that locks nothing
- **THEN** status names `flume/change@9`, its region `main` at `propose` with one session whose agent is in `full` from its kind, and change@9 hashes to the hash its release records
