# Spec Delta

## ADDED Requirements

### Requirement: A command's run whose open went unanswered holds its stage

A command's run whose open went unanswered SHALL fail its stage in words that say the terminal did not answer, and SHALL count in no room. flume SHALL end what the open left as soon as it is found, with no force and no quiet to wait for, and SHALL start no other run of the stage before the terminal has answered that nothing of it runs (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: A run that comes up late

- **WHEN** the engine scenario `late opens: a command's late run is ended before another runs` starts a command stage whose run goes unanswered, its kind taking the failure back to the same stage, and the fake terminal then brings the run up
- **THEN** the stage fails naming the terminal's words, no second run starts while the first is unread, a settle closes the late run once found, and the second run starts only after its exit
