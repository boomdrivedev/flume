# Spec Delta

## MODIFIED Requirements

### Requirement: A stage that waits on a source of its context says so

A stage waiting for room whose context has a source that could not be asked SHALL give that as its reason, naming the source, with why and with the command's words. The reason SHALL come after a process that runs the stage's conversation, and ahead of every other reason that holds a waiting stage. Such a stage SHALL count as ahead of no other (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: A source before room

- **WHEN** the engine scenario "stage context: an unasked source comes before room" has a stage wait on a source that fails, and another place's agent then takes the host's last room
- **THEN** its entry gives the source with the command's words, and not the host's room, and a third stage that waits has no stage ahead of it

#### Scenario: The person's form

- **WHEN** the unit test `an_unasked_source_in_the_persons_form` forms an entry whose command's words stand on two lines
- **THEN** its line ends `waits: the text of its context that boom gives, which flume could not read: <words>`, the words on one line
