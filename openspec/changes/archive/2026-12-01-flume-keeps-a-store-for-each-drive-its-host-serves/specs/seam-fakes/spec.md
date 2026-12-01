# Spec Delta

## MODIFIED Requirements

### Requirement: One scriptable fake per seam

There SHALL be one fake for each seam, the drive store among them,
and one each for git's history and the host. A test SHALL
set what each fake answers, including each refusal and each unknown its
seam may give, and SHALL read back every call the core made of it, in
order.

#### Scenario: A scripted refusal

- **WHEN** a test scripts the fake place to refuse `remove` naming a teardown step
- **THEN** the core's tidy keeps the place naming that step (66), and the fake's log shows the one `remove` call

#### Scenario: An unknown answer

- **WHEN** a test scripts the fake agent to answer own-work as unknown
- **THEN** the core reads the agent as not quiet and status names what it cannot read (31)

#### Scenario: A scripted refused commit

- **WHEN** a test scripts the fake drive store to refuse its next commit
- **THEN** the core's answer names the refusal, and the fake's log shows the one commit it refused

## ADDED Requirements

### Requirement: The fake drive store holds each event to its schema

The fake drive store SHALL hold each event of a commit to its version's JSON Schema, as flume's store's schema gives it, before it takes the commit, and SHALL refuse the whole commit where one event fails, naming the event and the place in it where it failed.

#### Scenario: An event its schema refuses

- **WHEN** a test commits to the fake drive store a `PlaceLaunched` and then a `StageChanged` whose place is `abc`
- **THEN** the fake refuses the commit, naming `v1.StageChanged` and `/place`, and takes neither event
