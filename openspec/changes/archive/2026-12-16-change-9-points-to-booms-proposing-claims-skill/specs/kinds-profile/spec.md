# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: change@9 is change@8 whose propose and apply propose only a claim that guides other work`
- TO: `### Requirement: change@9 is change@8 whose propose and apply point to Boom's proposing-claims skill`

## MODIFIED Requirements

### Requirement: change@9 is change@8 whose propose and apply point to Boom's proposing-claims skill

flume's own change@9 SHALL be change@8's statechart at version 9, its
verify prompt change@8's, and its propose and apply prompts change@8's
with one paragraph before the way to stop short: the agent loads and
follows Boom's proposing-claims skill before it proposes a claim, and
the paragraph holds no rule of its own on which claims Boom holds. A
bare change SHALL run change@9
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

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@9, in a repository that locks nothing
- **THEN** status names `flume/change@9`, its region `main` at `propose` with one session whose agent is in `full` from its kind, and change@9 hashes to the hash its release records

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
- **THEN** status names the first `flume/change@8` and the second `flume/change@7`, change@8's propose and apply hold no pointer to Boom's proposing-claims skill, change@7's apply and verify hold no question for the caller, and change@7 and change@8 each hash to the hash its release recorded
