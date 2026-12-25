# Spec Delta

## ADDED Requirements

### Requirement: A status ask takes in each message that stands

At a status ask, `flume host` SHALL list the messages that stand in the folders of the places that the ask reads, SHALL wait until each is committed or refused, and SHALL answer from a read that began after that. It SHALL wait for no act, no settle and no message written after the ask. A message that does not read SHALL hold back no answer (`flume-host-answers-status-from-the-status-it-keeps`, `a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`).

#### Scenario: A message and an ask
- **WHEN** the unit test `a_status_ask_takes_in_each_message_that_stands` leaves a message in a place's folder that no file event told of, and asks status while an act of the place and a settle are both held
- **THEN** the answer holds what the message says, and comes while both are still held

#### Scenario: Asks at one time
- **WHEN** the same test makes three asks of one status after one message
- **THEN** the three answers hold the message, and status was read once
