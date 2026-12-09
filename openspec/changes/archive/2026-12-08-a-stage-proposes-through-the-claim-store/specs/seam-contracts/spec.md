## RENAMED Requirements

- FROM: `### Requirement: The claims seam names an origin and reads a round`
- TO: `### Requirement: The claim store names an origin and reads a round`

## MODIFIED Requirements

### Requirement: The claim store names an origin and reads a round

The claim store SHALL be one interface beside the nine of Part B, apart from the claims of hand-overs in flight. It SHALL name a place's origin from its repository's folder, its drive and the place's name, or refuse with its words. It SHALL read the person's round on an origin once, on a drive, waiting for nothing. It SHALL give the kinds of claims its store keeps. It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: An origin named and refused

- **WHEN** the claim store scenarios `an origin is named` and `an origin is refused` run
- **THEN** the first names the place's origin, and the second gives the store's words and names no origin

#### Scenario: A round read once

- **WHEN** the claim store scenarios `a round that waits`, `a round accepted`, `a round sent back with its notes`, `a round dropped` and `a read that cannot run` run, each over an origin its harness sets
- **THEN** each reads the round once and gives, in turn, the versions that wait, an end accepted with its act, an end sent back with its notes, an end dropped with its act, and the words of the read that could not run

#### Scenario: The kinds of claims

- **WHEN** the claim store scenario `the kinds of claims` runs
- **THEN** the seam gives the kinds its harness's store keeps, each once

### Requirement: The types of a round

A round's read SHALL be waiting, with each version that waits; ended, with its end and its acts; or could not read, with its words. An end SHALL be accepted, sent back or dropped. An act SHALL give its word, entry, person, time, reason, versions and notes. A note SHALL give its name, claim, version, paragraph and words, and its selected words with the words before and after them, or none.

#### Scenario: A send back with a note on selected words

- **WHEN** the claim store scenario `a round sent back with its notes` reads the send back its harness made by ada, closing one version, with a note on paragraph 3 of it holding the words "say what a drive is" and the selected words "a drive"
- **THEN** the read is ended sent back, with one act `sent_back` by ada, its entry and its time as the harness made them, the one version, and the note with its name, its claim, that version, paragraph 3, its words, and its selected words "a drive" with the words before and after them
