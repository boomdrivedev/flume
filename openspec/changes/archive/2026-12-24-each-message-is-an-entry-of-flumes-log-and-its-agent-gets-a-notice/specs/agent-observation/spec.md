## MODIFIED Requirements

### Requirement: Status, the room count, stop, message and every step read the observation

Status, the room count, a stop, a message and each step of a settle SHALL take whether a start's agent lives from the observation alone, never from a flag flume wrote. A start SHALL count against room from when it takes room until its observation is exited, whatever its close (`one-observation-says-whether-a-starts-agent-lives`, `live`).

#### Scenario: A delivered start holds room until its exit is heard

- **WHEN** the engine scenario `observations: a delivered start holds room until its exit is heard` runs a host of one agent, a fix that delivers while the fake terminal holds its agent's exit back, and a second fix waiting for room, and then the fake terminal sends that exit
- **THEN** the second fix waits for room while the first start, closed delivered, is observed living, and it starts at the settle after the exit is heard

#### Scenario: A stop of a place whose agent exited

- **WHEN** the engine scenario `observations: a stop of a place whose agent exited closes nothing` stops a place whose begun agent's exit the fake terminal sent and no settle has read
- **THEN** the stop closes no agent, and the stage reads stopped

#### Scenario: A message to a place whose agent exited

- **WHEN** the engine scenario `observations: a message to an agent that exited waits for the next session` sends a message to a place whose agent's exit the fake terminal sent
- **THEN** the message is recorded and waits, and nothing is posted or typed to the agent that exited
