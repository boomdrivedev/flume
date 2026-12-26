## MODIFIED Requirements

### Requirement: A stage that proposes waits on its round where it would end

Where a stage that proposes would end delivered, at its deliverable read while its agent is quiet, or a conversation at its caller's finish, flume SHALL instead hibernate its agent and keep its session, whatever its kind says of hibernating. Anything unread, or a message unconfirmed, at its live agent's address SHALL hold off a settle's doing so. The stage SHALL then wait on the person's round on its place's origin, with no end, its room and account free, and never stuck, lost or past its limit.

#### Scenario: A delivered stage waits on its round

- **WHEN** a stage `draft` that proposes `decision`, which its kind does not hibernate, commits its deliverable and its agent goes quiet, while the fake claim store answers its origin with `a@1` waiting
- **THEN** draft's agent is closed through the fake terminal, its start reads not live with its session kept, draft has no end and waits on the person's round, the kind's next stage has not started, and draft holds no room and no account

#### Scenario: A conversation finished by its caller

- **WHEN** a caller finishes a conversation `conclude` that proposes `narrative`
- **THEN** conclude waits on the person's round with its session kept, and no end of conclude is recorded

#### Scenario: A long wait

- **WHEN** draft waits on its round three hours past its quiet limit
- **THEN** draft is never read stuck, lost or working past its limit, and nothing of the place changes

### Requirement: A caller's acts on a stage that waits on its round

A caller's message or resume to a place whose stage waits on its round SHALL resume the stage's own session as any hibernating stage's, and the stage SHALL wait on its round again once its agent is quiet with nothing unread and no message unconfirmed at its address. A caller's drop SHALL drop the place with no agent to end.

#### Scenario: A message while the round goes on

- **WHEN** draft waits on its round, and its caller messages the place "add the term too"
- **THEN** draft resumes its own session with that message and its confirm, then the way to stop short, and once its agent has confirmed it and is quiet draft waits on its round again

#### Scenario: A caller's drop while the round goes on

- **WHEN** draft waits on its round, and its caller drops the place
- **THEN** the place's work is over with the end `over/dropped`, and no agent is closed through the fake terminal
