## ADDED Requirements

### Requirement: Each ask of a stage that proposes holds Boom's last log entry

At the entry of a stage that proposes, and at each answer it takes, flume SHALL read Boom's last log entry on the place's drive through the claim store its binding names: the `last` of a read of the sends after the position the drive's notes keep, else after entry 0. The ask SHALL hold it, or the words of a read that could not run. A stage that proposes nothing SHALL reach no claim store at an ask (25).

#### Scenario: The entry at a stage's entry

- **WHEN** the conformance scenario "each ask of a stage that proposes holds Boom's last log entry" starts a stage `draft` that proposes `decision` while the fake claim store's sends on the place's drive end at entry 40
- **THEN** draft's count holds entry 40, and the fake claim store recorded one read of the sends after entry 0

#### Scenario: The entry at an answer

- **WHEN** the same scenario has draft stop short needing an answer, the fake claim store's sends then ending at entry 44, and draft take the answer in its session
- **THEN** draft's start's last ask holds entry 44

#### Scenario: A read that could not run

- **WHEN** the fake claim store cannot read the sends with the words "the store cannot be opened" as draft starts
- **THEN** draft starts, and its count holds those words in place of an entry

#### Scenario: A stage that proposes nothing

- **WHEN** the kind's stage `gather`, which proposes nothing, starts and takes an answer
- **THEN** its count and its last ask hold no entry, and the fake claim store recorded no read of the sends for them
