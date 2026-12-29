# Spec Delta

## ADDED Requirements

### Requirement: A command of the repository answers in a place

The place profile SHALL run a command of the repository, given as its words, in the place's folder and through no shell, under the login environment with the variables that the core gives, and nothing of its caller's environment. The command SHALL read what the core hands it on its standard input, and one that reads none of it SHALL NOT fail for that. Where the command exits 0 within 30 seconds, the profile SHALL answer with all that it printed on its output, byte for byte.

#### Scenario: What it printed

- **WHEN** the test `a_command_of_the_repository_answers_in_its_place` runs a stand-in with a word that holds spaces and `$HOME`, which prints its folder, that word, a variable that the core gives, one of the caller's, and 300,000 characters
- **THEN** the answer is that output whole, with the place's folder, the word as given, the core's variable and nothing for the caller's

#### Scenario: What it reads

- **WHEN** the same test runs a stand-in that prints its standard input, and one that reads none of an input of 300,000 characters
- **THEN** the first's answer is the input byte for byte, and the second's is what it printed

### Requirement: A command that gives no whole text answers why

Where a command of the repository exits other than 0, does not end within 30 seconds, cannot run, or prints what is no UTF-8 or cannot be read to its end, the place profile SHALL answer why there is no text, with the command's last words, and SHALL give none of what it printed as its text. It SHALL end a command past its time with its process group.

#### Scenario: No text

- **WHEN** the test `a_command_of_the_repository_answers_in_its_place` runs a stand-in that exits 2 with words on its errors, one that prints bytes that are no UTF-8, one that a process it left running keeps the output of open, one past its time, and a program that no folder of `PATH` holds
- **THEN** each answers why there is no text, the first with its words, and no process of the one past its time is left
