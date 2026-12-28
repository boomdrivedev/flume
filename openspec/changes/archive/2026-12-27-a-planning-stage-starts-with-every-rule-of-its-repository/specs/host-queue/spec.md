# Spec Delta

## ADDED Requirements

### Requirement: A stage that waits on its repository's rules says so

A stage waiting for room whose repository's rules could not be read SHALL give that as its reason, with why and with the command's words. The reason SHALL come after a process that runs the stage's conversation, and ahead of every other reason that holds a waiting stage. Such a stage SHALL count as ahead of no other (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: Rules before room

- **WHEN** the engine scenario "repository rules: unread rules come before room" has a stage wait on rules that cannot be read, and another place's agent then takes the host's last room
- **THEN** its entry gives the rules with the command's words, and not the host's room, and a third stage that waits has no stage ahead of it

#### Scenario: The person's form

- **WHEN** the unit test `unread_rules_in_the_persons_form` forms an entry whose command's words stand on two lines
- **THEN** its line ends `waits: the rules of its repository, which flume could not read: <words>`, the words on one line
