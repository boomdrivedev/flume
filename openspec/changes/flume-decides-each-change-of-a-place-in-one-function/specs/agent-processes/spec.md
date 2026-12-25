# Spec Delta

## MODIFIED Requirements

### Requirement: Each start asks the host for its hold

At each start of an agent, and of a command stage's run, the core SHALL ask the host for the start's hold by the start's secret, SHALL commit the hold to flume's store of the host and record it with the place before the terminal opens the start, with why the host made no scope where the hold says why, and SHALL give the hold's words in the start's command. The start's mark is its secret in `FLUME_SECRET`, which its command carries already (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A host with a scope

- **WHEN** the fake host is scripted with a scope, and a fix is launched and its code stage starts
- **THEN** the fake host logged one hold asked for the start's secret, the fake terminal's opened command carries the fake's hold words for that secret, and the place records the start's hold with the fake's scope for it, not ended

#### Scenario: A host with none

- **WHEN** the fake host has no scope, and a fix is launched and its code stage starts
- **THEN** the opened command carries no hold words, and the place records the start's hold with no scope

#### Scenario: A run's hold

- **WHEN** the fake host is scripted with a scope, and update@1's move runs
- **THEN** the fake terminal's run command carries the fake's hold words for the run's secret, and the place records the run's hold with the fake's scope
