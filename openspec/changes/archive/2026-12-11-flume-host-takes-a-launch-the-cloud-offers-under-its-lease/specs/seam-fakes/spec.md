# Spec Delta

## ADDED Requirements

### Requirement: The fake drive store settles its own commits when a test lets it

The fake drive store SHALL give offers, takes and declines of its own and another writer's events in its settled order. While a test holds its settling, it SHALL keep each of its own commits unsettled, in its copy and out of its offers, and SHALL settle them after the other writers' events taken meanwhile once the test lets it, as a sync's rebase orders them.

#### Scenario: Another writer's take settles first

- **WHEN** the test `the_fake_drive_store_settles_its_commits_after_another_writers` holds the fake's settling, commits an offer's take, takes another host's take of the same lease as another writer, reads the offers, then lets the fake settle and reads them again
- **THEN** the first read gives the other host's take alone, and the second gives the other host's take first and the fake's own second

### Requirement: The fake host gives the clones a test sets

The fake host SHALL give the folder of its clone of a repository that a test sets by its `owner/name`, and none for any other.

#### Scenario: A clone set and one not set

- **WHEN** the test `the_fake_host_gives_the_clones_a_test_sets` sets the fake host's clone of `acme/atlas` and asks it for `acme/atlas` and `acme/other`
- **THEN** it gives the folder set for the first and none for the second
