# Spec Delta

## ADDED Requirements

### Requirement: The claim store reads an intent

The claim store SHALL read an intent by its name, once on a drive and waiting for nothing. It SHALL give its accepted words with their version, none where no version is accepted, with each claim accepted under it by name and version; or that it holds no intent of that name; or the words of a read that could not run. It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: An intent read

- **WHEN** the claim store scenario `an intent and its accepted claims` runs, its harness having made an intent accepted by ada with one claim accepted under it and one proposed
- **THEN** the read gives the intent's words and the accepted claim alone

#### Scenario: An intent that cannot be given

- **WHEN** the claim store scenarios `an intent with no accepted version`, `no intent of that name` and `a read of an intent that cannot run` run
- **THEN** the first gives no words, the second says that no intent has the name, and the third gives the words of the read

### Requirement: The agent seam's command takes the standing prompt

The agent seam's command SHALL take the start's standing prompt apart from its settings, or none. A profile that builds the instructions part SHALL pass it whole by its program's own way, and pass the settings' instructions in no other way. A profile that does not build that part SHALL be given none.

#### Scenario: A standing prompt passed whole

- **WHEN** the agent seam's scenario `the command carries the standing prompt whole` gives a profile that builds the part a standing prompt of many lines, beside settings with other instructions, and then none
- **THEN** the first command carries the standing prompt as given and not the settings' instructions, and the second carries neither
