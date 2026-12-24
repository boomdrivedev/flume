## MODIFIED Requirements

### Requirement: A caller's acts on a stage that waits on its round

A caller's message or resume to a place whose stage waits on its round SHALL resume the stage's own session as any hibernating stage's, and the stage SHALL wait on its round again once its agent is quiet with nothing unread and no message unconfirmed at its address. A caller's drop SHALL drop the place with no agent to end.

#### Scenario: A message while the round goes on

- **WHEN** draft waits on its round, and its caller messages the place "add the term too"
- **THEN** draft resumes its own session with that message and its confirm, then the way to stop short, and once its agent has confirmed it and is quiet draft waits on its round again

#### Scenario: A caller's drop while the round goes on

- **WHEN** draft waits on its round, and its caller drops the place
- **THEN** the place's work is over with the end `over/dropped`, and no agent is closed through the fake terminal
