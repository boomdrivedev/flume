# Spec Delta

## ADDED Requirements

### Requirement: The claim store reads the sends after a position

The claim store SHALL read, once on a drive and waiting for nothing, each send of the person's notes after a position, the oldest first, with its store's last entry, which a reader keeps as its next position (`a-reader-keeps-its-own-position`). It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: The sends after a position

- **WHEN** the claim store scenario `the sends after a position` runs, its harness having made a send of two notes after a first send, and reads after the first send's entry
- **THEN** the read gives the second send alone, and a last entry at or after its entry

#### Scenario: No send

- **WHEN** the claim store scenario `no send after the last entry` reads after the last entry a first read gave
- **THEN** the read gives no send, and the same last entry

#### Scenario: A read of the sends that cannot run

- **WHEN** the claim store scenario `a read of the sends that cannot run` runs, its harness making the store unreadable
- **THEN** the read gives the words of the read that could not run

### Requirement: The types of a send

A read of the sends SHALL be read, with the last entry and each send; or could not read, with its words. A send SHALL give its entry, person, time and notes. A sent note SHALL give its name, claim, version, paragraph, words, person, its selected words with the words before and after them or none, and the origin of the version it is on or none.

#### Scenario: A sent note on selected words

- **WHEN** the claim store scenario `the sends after a position` reads ada's send of a note on paragraph 3 of a version its harness proposed under an origin, holding the selected words "a drive"
- **THEN** the note gives its name, claim, version, paragraph 3, its words, ada, "a drive" with the words before and after them, and that origin
