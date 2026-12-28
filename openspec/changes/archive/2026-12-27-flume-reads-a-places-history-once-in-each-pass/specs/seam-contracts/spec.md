# Spec Delta

## ADDED Requirements

### Requirement: The merge queue seam gives what was heard of a branch

The merge queue seam SHALL give what its profile heard of a branch, on a base, by the subscription of flume host: the newest entry as read-submission gives it, none, or that nothing is heard. For a branch that nothing heard names, it SHALL ask the merge queue nothing. A profile with no subscription SHALL hear nothing (`flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: The seam's scenarios

- **WHEN** the seam's scenarios run "merge queue: what was heard of a branch is what read-submission gives" over the fake, for a branch with an open entry, one landed by a hand and one submitted nowhere, and then with nothing heard
- **THEN** the first two equal read-submission's answers, the third is none, and the last says that nothing is heard

### Requirement: The store seams give the count of a place's events

The drive store seam and the seam of the store of the host SHALL each give the count of a place's events, equal to the count of the events that they give of that place at that moment. A read of a place whose counts did not move SHALL take none of its events.

#### Scenario: A place that did not move

- **WHEN** the unit test `a_place_that_did_not_move_is_read_by_its_count` reads every place of a fake drive store twice, commits one event of one place, and reads every place again
- **THEN** the second read takes the events of no place, the third those of that one place alone, and each read gives the states that the events give
