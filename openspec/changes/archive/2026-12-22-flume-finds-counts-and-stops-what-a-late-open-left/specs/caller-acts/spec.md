# Spec Delta

## ADDED Requirements

### Requirement: No act goes past a start that the terminal has not answered for

While the terminal has not answered whether anything of a place's unanswered start runs, a retry, a stop, a drop or a done of the place, forced or not, SHALL be refused before it changes anything, naming the start and the terminal's words. Once what the open left is found, the act SHALL end it as it ends any agent, one not quiet only when forced (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: A retry before the terminal answers

- **WHEN** the engine scenario `late opens: no act goes past a start the terminal has not answered for` launches a fix whose open goes unanswered, then retries, force-retries and force-drops it, and then the fake terminal answers that nothing of the start runs and the caller retries again
- **THEN** each of the first three is refused naming the start and that the terminal did not answer, with the held state unchanged and no open logged, and the last opens the stage's second start

#### Scenario: A retry beside a late agent

- **WHEN** the engine scenario `late opens: a retry ends a late agent only once quiet or forced` retries a fix whose late agent works, then retries it forced
- **THEN** the first is refused naming the agent and ends nothing, and the second closes it before the stage's second start opens
