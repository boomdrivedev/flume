## ADDED Requirements

### Requirement: A retry replaces the place's run

A retry of a stage that waits for room SHALL end that wait in a write of its own, before its fresh run starts or waits again, and that fresh run SHALL carry the retry's words alone. In a place of a simple kind it SHALL end the place's one wait, whatever stage waits. A retry SHALL never open its fresh agent beside a live agent of the place (30, 49, 50, 70).

#### Scenario: A retry of a stage that waits for room

- **WHEN** a code stage waits for room on a full host, and its caller retries it with words, then again with other words
- **THEN** each retry ends the wait and the stage waits anew since the retry, with that retry's words alone, and once room frees one agent opens, given the last retry's words and not the first's (30, 49, 70)

#### Scenario: A retry of a stage whose agent is live

- **WHEN** a stage's agent stopped short needing an answer and is kept open and quiet, and its caller retries the stage with no words
- **THEN** the fake terminal's log holds the close of that agent before the open of the fresh one, and two agents are opened in all (30, 49, 50)
