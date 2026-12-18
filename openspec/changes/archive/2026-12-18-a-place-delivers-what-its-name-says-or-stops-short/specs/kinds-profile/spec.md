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
- **THEN** they are fix@1 and fix@2 on `fix/`, chore@1 and chore@2 on `chore/`, and change@1 to change@10 on `change/`, change@1 to change@5 each with construct, code and verify, change@2's code repeating per task group and the others' not, the stages of change@4, change@5, chore@2 and fix@2 each giving its one agent the mode `full` and no other simple version's stages giving one, all landing, each simple version's last stage's `on_fail` `code`, and change@6 to change@10 the statechart kinds of propose, apply and verify

#### Scenario: Each version's prompts are its own

- **WHEN** flume's own declarations are read
- **THEN** each version's prompts are read from its own directory, change@1's code prompt is the one flume held before change@2, change@2's construct and verify are change@1's, change@3's three prompts are none of change@1's or change@2's, change@4's, chore@2's and fix@2's are as their versions' before them with the one way to ask, change@5's three, change@6's three and change@7's three are none of an earlier version's, change@8's propose is change@7's and its apply and verify are change@7's with one paragraph added, change@9's verify is change@8's and its propose and apply are change@8's with one paragraph added, and change@10's propose and verify are change@9's and its apply is change@9's with one paragraph added (156, 157)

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

### Requirement: change@9 is change@8 whose propose and apply point to Boom's proposing-claims skill

flume's own change@9 SHALL be change@8's statechart at version 9, its
verify prompt change@8's, and its propose and apply prompts change@8's
with one paragraph before the way to stop short: the agent loads and
follows Boom's proposing-claims skill before it proposes a claim, with
no rule of its own on which claims Boom holds. A bare change SHALL run
it where a lock records it
(`a-rule-two-tools-apply-has-one-owner`,
`booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`).

#### Scenario: change@9 read

- **WHEN** flume's own change@9 is read
- **THEN** it is change@8's statechart at version 9, its verify prompt change@8's, and its propose and apply prompts change@8's with the one paragraph added before the paragraph that holds `{{needs}}`

#### Scenario: propose proposes only a claim that guides other work

- **WHEN** change@9's propose prompt is rendered for a place named `plan`
- **THEN** before `flume needs` it holds, as a paragraph of its own, "Before you propose a claim to Boom, load Boom's proposing-claims skill, `boom:proposing-claims`, and follow it. That skill says which claims Boom holds."

#### Scenario: apply proposes only a claim that guides other work

- **WHEN** change@9's apply prompt is rendered for a place named `plan`
- **THEN** before `flume needs` it holds the same paragraph as change@9's propose, and after `flume needs` the question for its caller that change@8's apply holds

#### Scenario: verify is change@8's

- **WHEN** change@9's verify prompt is rendered for a place named `plan`
- **THEN** it is change@8's verify rendered for the same place, and holds no pointer to Boom's proposing-claims skill

#### Scenario: A bare change runs change@9

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@10, in a repository whose lock records `flume/change@9` at the hash flume holds it at
- **THEN** status names `flume/change@9`, its apply holds no paragraph that delivers all the change names, and change@9 hashes to the hash its release records

## ADDED Requirements

### Requirement: change@10 is change@9 whose apply delivers all its change names or stops short

flume's own change@10 SHALL be change@9's statechart at version 10,
its propose and verify prompts change@9's, and its apply prompt
change@9's with one paragraph after the one naming its deliverable:
deliver all the change names, or stop short naming each part left. A
bare change SHALL run change@10
(`a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short`).

#### Scenario: change@10 read

- **WHEN** flume's own change@10 is read
- **THEN** it is change@9's statechart at version 10, its propose and verify prompts change@9's, and its apply prompt change@9's with the one paragraph added directly after the paragraph that names its deliverable

#### Scenario: apply delivers all its change names or stops short

- **WHEN** change@10's apply prompt is rendered for a place named `plan`
- **THEN** directly after the paragraph that names its deliverable, and before the pointer to Boom's proposing-claims skill, it holds, as a paragraph of its own, "Deliver only when your commits do all that the change plan names. Where a part of it cannot be done, stop short, naming each part you cannot do and what blocks it, and never commit a part and deliver it as the whole. Where the change allows a partial result, the first line of your last words as you deliver says `partial:` and names what is left.", and after `flume needs` the question for its caller that change@9's apply holds

#### Scenario: propose and verify are change@9's

- **WHEN** change@10's propose and verify prompts are rendered for a place named `plan`
- **THEN** each is change@9's rendered for the same place

#### Scenario: A bare change runs change@10

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@10, in a repository that locks nothing
- **THEN** status names `flume/change@10`, each session of its propose, apply and verify passes `full` from its kind, and change@10 hashes to the hash its release records
