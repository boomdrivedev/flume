## ADDED Requirements

### Requirement: A session of an entry that is over starts no agent

A session whose stage no longer works at its entry SHALL start no agent, and a retry naming it SHALL be refused naming the sessions of the entry that works. Before a session starts, flume SHALL end each live agent of such a session as a stop with no force would, and the session SHALL wait, its count not begun, while one works on (30, 31, 175).

#### Scenario: A retry of an entry that is over

- **WHEN** the conformance scenario "a retry naming a session of a stage's entry that is over is refused" retries `main.build#1/1` once test found work and build was entered again
- **THEN** the retry is refused naming `main.build#2/1`, no agent opens, and `main.build#1/1` stays delivered (30, 49, 175)

#### Scenario: An earlier agent ended before a later session starts

- **WHEN** the conformance scenario "an agent of a passed stage's session working on holds the next stage's session waiting" passes build under a join of `any` while its other session's agent works, and that agent commits test's report before it is quiet
- **THEN** test's session waits until that agent is quiet and ended, then starts, and does not deliver on the report the agent committed (25, 30, 31, 175)

## MODIFIED Requirements

### Requirement: A session's deliverables are its stage's

A session SHALL deliver its stage's deliverables, each read as 24 and
25 read a stage's, made since that session started, with `{{session}}`
and `{{file}}` in a path filled with its number and its rule's file; a
deliverable naming neither SHALL be read the same for every session
(24, 25, 175, C.2).

#### Scenario: Each persona's own report

- **WHEN** a stage of two sessions delivers `committed:results/{{file}}` and only `results/personas/a.md` is committed
- **THEN** the session for `personas/a.md` reads delivered and the other does not (24, 175)

#### Scenario: A session's second start delivers on its first start's commit

- **WHEN** the conformance scenario "a session's second start, a retry after its first start committed, stopped short and was let go at its time" retries `main.build#2/1` with words once its first start's agent committed, stopped short needing an answer and was let go
- **THEN** the second start's agent makes no commit and goes quiet, and the session delivers at the head of the first start's commit (25, 49, 175)
