# Spec Delta

## MODIFIED Requirements

### Requirement: Status gives the size of each text that a start was given

For each entry of its stage's context, status SHALL give among a start's settings `context.<n>`, by its place in the list and from the layer that gives it: the entry, the command where one gave it, the number of characters of the text and its SHA-256. For an entry that was left out it SHALL say so and why. Status SHALL run no command, and SHALL give nothing of a text.

#### Scenario: What arrived

- **WHEN** the engine scenario "stage context: status gives each entry's size" starts a stage that lists the launch's goals and a source whose command prints a known text
- **THEN** the first gives `goals, <n> characters, sha256:<digest>` from the launch, the second `boom: rules print, <n> characters, sha256:<digest>` from the repository, and no command is run for status

#### Scenario: The person's form

- **WHEN** the unit test `a_starts_context_line` forms an agent's settings with such an entry
- **THEN** a line gives `context.2 = ` with those words and `(from repository)`
