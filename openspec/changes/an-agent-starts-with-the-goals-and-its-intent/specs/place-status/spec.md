# Spec Delta

## ADDED Requirements

### Requirement: Status says where a place's goals and its intent's words came from

Status SHALL give, for a place's goals and for its intent's words, where each came from, the launch, the repository or the claims store, and the SHA-256 of its text, and neither where the place has none. For words that the claims store gave it SHALL give the version of the intent that they are.

#### Scenario: The sources

- **WHEN** the engine scenario "standing prompt: status names each source" reads the status of a place with the repository's goals and the launch's words, and of one with neither whose launch named an intent
- **THEN** the first gives `repository` and `launch`, each with its text's digest, and the second gives neither

### Requirement: Status tells a person where the goals and the intent's words came from

The person's form of status SHALL name the sources of a place's goals and of its intent's words. It SHALL say of the store's words that they are without the intent's signals, which the store does not hold. It SHALL say so where a place serves a named intent and holds no words of it.

#### Scenario: The person's form

- **WHEN** the unit test `a_places_goals_and_intent_lines` forms the lines of both places
- **THEN** the first's name both sources, and the second's say that there are no words of its intent

#### Scenario: Words from the claims store

- **WHEN** the same test forms the lines of a place whose intent's words the claims store gave
- **THEN** they name the store and the words' version, and say that the words are without the intent's signals
