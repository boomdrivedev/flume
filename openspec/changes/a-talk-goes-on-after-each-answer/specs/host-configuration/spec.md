# Spec Delta

## ADDED Requirements

### Requirement: The managed layer names the host's elaborations

`[host] elaborations` of the managed layer SHALL name the profile by which flume reads the life of a drive's elaborations, `"rollway"`. With none, flume SHALL read none. A name of no such profile SHALL be refused with the names there are, and the local layer SHALL not give it.

#### Scenario: Named, not named and refused

- **WHEN** the unit test `the_managed_layer_names_the_hosts_elaborations` reads a configuration that names `"rollway"`, one that names none and one that names `"other"`
- **THEN** the first binds it, the second binds none, and the third is refused naming `rollway`

### Requirement: The rollway profile asks Rollway's resident

The `rollway` profile SHALL read the events of the drive's store from Rollway's resident on its socket, after a number, and SHALL hold one subscription for each drive that it follows (`each-resident-serves-its-stores-to-a-caller-on-the-host`). It SHALL pass over an event of another subject. Where nobody answers, or an answer is of another form, the read SHALL be one that could not run, saying why.

#### Scenario: Events after a number

- **WHEN** the test `the_rollway_profile_reads_a_drives_elaborations` serves a scratch store that holds a start, an end, an intent that joined and an event of a plan, and reads after the start
- **THEN** the read gives the end and the intent, and the number of the last event

#### Scenario: Nobody answers

- **WHEN** the test `the_rollway_profile_says_that_nobody_answers` reads with no socket there, and from one that refuses the store
- **THEN** each read could not run, the first naming the socket and the second with the refusal's words

#### Scenario: A subscription

- **WHEN** the test `the_rollway_profile_follows_a_drives_elaborations` follows a drive, a close enters its store, and the resident then stops and starts again
- **THEN** the follow calls back at the close, and again once it is connected anew
