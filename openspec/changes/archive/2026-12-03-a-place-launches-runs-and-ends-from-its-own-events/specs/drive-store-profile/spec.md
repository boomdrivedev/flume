## MODIFIED Requirements

### Requirement: The tables are what the events mean

The places that the profile's tables give SHALL equal the places that flume's fold of the same events gives, for every event of version 1. A place's row SHALL hold its launch's facts and its end, and the store SHALL keep it once its document goes.

#### Scenario: Each event of a place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits the examples of each event of a place, in an order the fold reads, through the profile and through the fold
- **THEN** the profile's `places` equals the fold's

## ADDED Requirements

### Requirement: The profile reads one place

The profile SHALL give one place's facts by its id from its tables, as `places` gives that place, or none where the store does not hold it.

#### Scenario: One place

- **WHEN** the test `a_place_reads_as_places_gives_it` commits two places' launches through the profile and reads each by its id, and an id it does not hold
- **THEN** each read equals that place in `places`, and the id it does not hold reads as none

### Requirement: The profile's commit holds each event against the store

The profile SHALL hold a commit's launches and ends against the places its tables give, as the guard of a repeated commit says, and SHALL commit only what the guard takes, one commit at a time, so two commits at once never take one fact twice.

#### Scenario: A launch committed twice

- **WHEN** the test `a_repeated_launch_commits_nothing` commits one place's `PlaceLaunched` twice through the profile, and then a `PlaceLaunched` of that place with another branch
- **THEN** the store's event log holds one `PlaceLaunched` of the place, and the third commit is refused, naming the place
