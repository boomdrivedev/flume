## ADDED Requirements

### Requirement: A stage waiting its turn or on its conversation lacks the host's room

In `v4.Capacity`, a waiting stage that status gives waiting its turn,
or waiting on a process of its conversation, SHALL lack `host`, as
version 4 names no other room for either. A stage that status gives
short of the host's room SHALL lack `host` whatever bound it names
(`the-cloud-shows-flumes-own-start-order-of-the-waiting-stages`).

#### Scenario: A turn and a conversation

- **WHEN** the test `a_turn_and_a_conversation_lack_the_host` forms the account's `v4.Capacity` from a reading in which three stages of the account wait in `work`, whose wants status names `turn`, `conversation` and `host` at its bound of 2
- **THEN** each of the three lacks `host`
