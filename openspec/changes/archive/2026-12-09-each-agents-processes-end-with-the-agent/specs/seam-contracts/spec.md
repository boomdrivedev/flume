# Spec Delta

## ADDED Requirements

### Requirement: The host gives a start's hold and ends it

The host SHALL give a start's hold by the start's secret: the words a terminal starts its program after, and the scope they make, none of either where the host has no scope. It SHALL end a start's hold by the start's secret, answering ended, or the processes it left in its words (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: The types of a hold

- **WHEN** the unit test `a_hold_round_trips` writes and reads a hold with words and a scope and one with neither, an end answered ended and one that left `41 sleep`
- **THEN** each reads back unchanged, and the hold with neither writes no words and no scope

### Requirement: An agent's command carries its hold's words

An agent's command, and a run's, SHALL carry its hold's words, which a terminal puts before the launcher's words and the program. It SHALL carry none by default, left out of the JSON while none, and none in a command written before (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A command with its hold's words and one without

- **WHEN** the unit test `a_command_carries_its_holds_words` writes and reads a command whose hold's words are `/usr/bin/systemd-run --user --scope --` beside the launcher's words, and one with none, and reads a command written before
- **THEN** each reads back unchanged, the second's JSON holds no hold, and the one written before reads with none

### Requirement: A place records its starts' holds

A place's held state SHALL record each start's hold: the start's identity, its secret, the scope its hold made, and when the host answered its end ended. A place written before SHALL read with none, and none SHALL be written while there is none (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: Round trips of a place's holds

- **WHEN** the unit test `a_places_holds_round_trip` writes and reads a place holding one hold with a scope that is ended and one with no scope that is not, and reads a place written before
- **THEN** each reads back unchanged, and the one written before reads with no hold
