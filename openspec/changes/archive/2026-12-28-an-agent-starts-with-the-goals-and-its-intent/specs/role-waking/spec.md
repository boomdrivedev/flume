# Spec Delta

## ADDED Requirements

### Requirement: A role's entry gives its intent's words

An entry that gives its run an `intent` MAY give the intent's words as `intent_brief`, a text, which its run's launch SHALL carry. An `intent_brief` with no `intent` SHALL declare nothing for the address, naming the key.

#### Scenario: Words in a role's entry

- **WHEN** the unit test `a_roles_entry_gives_its_intents_words` reads an entry with both keys, and one with `intent_brief` alone
- **THEN** the first's run holds the words as written, and the second is at fault naming `intent_brief`
