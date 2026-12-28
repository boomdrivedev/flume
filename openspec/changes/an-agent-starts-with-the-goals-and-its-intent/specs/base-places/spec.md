# Spec Delta

## ADDED Requirements

### Requirement: A base place's fix gets its goals and its intent's words

A fix that Flume launches for a base place SHALL be launched with the goals that the base place's launch gave, and with the words that the base place keeps of its intent, their source and version with them. Where the base place's goals are its repository's or none, the fix SHALL take its own by a launch's order.

#### Scenario: A fix of a base place with goals

- **WHEN** the engine scenario "standing prompt: a fix carries its base place's goals and intent" has a forecast conflict launch the fix of a base place launched with goals and an intent's words, and of one whose goals are the repository's
- **THEN** the first fix's agent starts with the base place's goals and words, and the second's with the repository's goals as its own launch reads them
