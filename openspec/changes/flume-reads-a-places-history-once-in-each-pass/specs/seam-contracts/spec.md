# Spec Delta

## ADDED Requirements

### Requirement: The merge queue seam gives what was heard of a branch

The merge queue seam SHALL give what its profile heard of a branch, on a base, by the subscription of flume host: the newest entry as read-submission gives it, none, or that nothing is heard. For a branch that nothing heard names, it SHALL ask the merge queue nothing. A profile with no subscription SHALL hear nothing (`flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: The seam's scenarios

- **WHEN** the seam's scenarios run "merge queue: what was heard of a branch is what read-submission gives" over the fake, for a branch with an open entry, one landed by a hand and one submitted nowhere, and then with nothing heard
- **THEN** the first two equal read-submission's answers, the third is none, and the last says that nothing is heard
