# Spec Delta

## ADDED Requirements

### Requirement: A store that does not speak version 5 is given no decline

flume SHALL commit no `v5.LaunchDeclined` to a store that does not speak version 5, and SHALL take and launch the offers of that store all the same (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store of versions 1, 2 and 4

- **WHEN** the engine scenario `a_store_of_no_version_five_is_given_no_decline` opens the fake drive store speaking versions 1, 2 and 4, brings an offer of a repository the fake host has no clone of and one of a repository it has a clone of, and flume host decides the store's offers
- **THEN** the store holds no decline, and holds the host's take of the second offer

### Requirement: The store gives the offers its sync brought from every writer

A drive's store SHALL give flume host the offers, takes and declines of every writer that its sync brought, planning's and each host's, as well as its own, so every host of the drive reads one order of takes (`a-launch-is-offered-only-to-hosts-that-can-take-it`, `a-reader-keeps-its-own-position`).

#### Scenario: Another host's take beside the host's own

- **WHEN** the engine scenario `the_store_gives_every_writers_takes` brings planning's offer and another host's take of its lease, and the host's own take of it settles after them
- **THEN** the store's offers give both takes of the lease in that order, the other host's first
