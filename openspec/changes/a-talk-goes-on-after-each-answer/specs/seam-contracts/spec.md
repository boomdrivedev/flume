# Spec Delta

## ADDED Requirements

### Requirement: The elaborations are one interface

The elaborations SHALL be one interface beside the claim store. It SHALL give, for a drive and a position, each yes, start and end of an elaboration and each intent that it was proposed with, that joined or left, in the store's order with their numbers, and the number of the last event; or the words of a read that could not run. It SHALL call back as an event enters the store. It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: A life read

- **WHEN** the elaborations scenarios `a life after a position`, `nothing after a position` and `a read that cannot run` run
- **THEN** they give, in turn, the events in their order with the last number, no event with the last number, and the words

#### Scenario: A follow

- **WHEN** the elaborations scenario `a follow calls back` commits an event after a follow began
- **THEN** the follow calls back

## MODIFIED Requirements

### Requirement: The claim store names an origin and reads a round

The claim store SHALL be one interface beside the nine of Part B, apart from the claims of hand-overs in flight. It SHALL say whether it serves a repository's folder on a drive, or refuse with its words, and give the variables of an agent whose claims carry an origin. It SHALL read the person's round on an origin once, on a drive, waiting for nothing. It SHALL give the kinds of claims its store keeps. It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: An origin named and refused

- **WHEN** the claim store scenarios `a repository is served` and `a repository is refused` run
- **THEN** the first is served, and the second gives the store's words

#### Scenario: A round read once

- **WHEN** the claim store scenarios `a round that waits`, `a round accepted`, `a round sent back with its notes`, `a round dropped` and `a read that cannot run` run, each over an origin its harness sets
- **THEN** each reads the round once and gives, in turn, the versions that wait, an end accepted with its act, an end sent back with its notes, an end dropped with its act, and the words of the read that could not run

#### Scenario: The kinds of claims

- **WHEN** the claim store scenario `the kinds of claims` runs
- **THEN** the seam gives the kinds its harness's store keeps, each once

### Requirement: The claim store reads an intent

The claim store SHALL read an intent by its name, once on a drive and waiting for nothing. It SHALL give its accepted words with their version, none where no version is accepted, with each claim accepted under it by name and version, and each act that ended or reopened it with its entry; or that it holds no intent of that name; or the words of a read that could not run. It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: An intent read

- **WHEN** the claim store scenario `an intent and its accepted claims` runs, its harness having made an intent accepted by ada with one claim accepted under it and one proposed
- **THEN** the read gives the intent's words and the accepted claim alone

#### Scenario: An intent that ended

- **WHEN** the claim store scenario `an intent that was canceled` runs
- **THEN** the read gives the cancel with its entry

#### Scenario: An intent that cannot be given

- **WHEN** the claim store scenarios `an intent with no accepted version`, `no intent of that name` and `a read of an intent that cannot run` run
- **THEN** the first gives no words, the second says that no intent has the name, and the third gives the words of the read
