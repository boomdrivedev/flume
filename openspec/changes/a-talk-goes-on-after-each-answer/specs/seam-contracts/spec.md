# Spec Delta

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
