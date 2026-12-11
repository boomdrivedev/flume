## ADDED Requirements

### Requirement: change@6's apply and verify ask their caller by a stop that needs an answer

change@6's apply and verify prompts SHALL each say, after its way to
stop short, that a question only its caller can settle, a design
choice, a ruling or a fact outside the repository, is a stop-short that
needs an answer, the place waiting on it with the agent kept open; and
that found work is only for what the stage it goes back to settles
itself, propose for apply and apply for verify
(an-agent-that-needs-an-answer-is-kept-open-for-a-time).

#### Scenario: apply asks its caller

- **WHEN** change@6's apply prompt is rendered for a place named `plan`
- **THEN** after `flume needs` it says that a design choice, a ruling or a fact outside the repository is a question only its caller can settle, which it stops short with as needing an answer and never as found work, the place waiting with the agent kept open for the answer, and that it stops short having found work only for what the propose stage settles itself

#### Scenario: verify asks its caller

- **WHEN** change@6's verify prompt is rendered for a place named `plan`
- **THEN** after `flume needs` it says that a design choice, a ruling or a fact outside the repository is a question only its caller can settle, which it stops short with as needing an answer and never as found work, the place waiting with the agent kept open for the answer, and that it stops short having found work only for what the apply stage settles itself
