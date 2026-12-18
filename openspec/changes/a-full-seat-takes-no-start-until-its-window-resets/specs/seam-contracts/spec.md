## MODIFIED Requirements

### Requirement: The agent seam reads a spent account and a start without its settings

The agent seam SHALL say whether the agent's own record shows that its
latest turn stopped at its account's usage limit, with the reset it
names, or unknown (151), whether its agent began without the settings
its start recorded, naming each variable that differs, whether its
program did, and, where its profile reads the mode back, the mode asked
and the mode begun (135, 161, 162), and which variables its program
keeps from every process it starts, none by default (161).

#### Scenario: Spent and without its settings over the fake

- **WHEN** the fake agent scripts a usage limit with a reset for one start and a missing variable for another
- **THEN** `spent` reads yes with that reset for the first and `started_without` names the variable for the second (135, 151, 161)

#### Scenario: Begun without its settings and no turn taken

- **WHEN** an agent's word at its start shows a variable missing and it has taken no turn
- **THEN** `started_without` names the variable, and `own_work` and `asking` read no (31, 91, 161)

#### Scenario: Begun in another mode over the fake

- **WHEN** the fake agent scripts a start that began in `ask-each` where its record named `all`
- **THEN** `started_without` names the mode asked `all` and the mode begun `ask-each`, and no variable (135, 161, 162)
