## ADDED Requirements

### Requirement: Status words a stop-short's role by what it says

Where a stop-short named a role, status's person's form, the inbox and
a session's words SHALL give a stop-short that found work as handed to
that role, and one that needs an answer as asking it; a stop-short
written before that says neither SHALL read as needing an answer. The
JSON form SHALL give the role as the stop-short's `addressee` beside its
`needs`, whichever it says
(a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles).

#### Scenario: A stage that found work for a role

- **WHEN** a construct stopped short having found work for `west/ops`, saying "The plan misreads the queue."
- **THEN** its stage's line gives `handed to west/ops, saying: The plan misreads the queue.`, and no `asking`

#### Scenario: A stage that needs an answer from a role

- **WHEN** a construct stopped short needing an answer from `west/ops`, saying "Which queue is deployed?"
- **THEN** its stage's line gives `asking west/ops, saying: Which queue is deployed?`

#### Scenario: A place waiting on found work in the inbox and a stall

- **WHEN** a place waits on its caller on a construct's stop-short that found work for `east/ops`, and a stall of it reached `east/planner`
- **THEN** the inbox gives its stop-short as `found work, handed to east/ops`, the stall's end line as `its stop-short found work, handed to east/ops`, and a session's words as `found work, handed to east/ops:`, none of them `asking`
