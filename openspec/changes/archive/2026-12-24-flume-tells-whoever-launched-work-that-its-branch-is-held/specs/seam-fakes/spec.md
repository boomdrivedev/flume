# Spec Delta

## ADDED Requirements

### Requirement: The fake merge queue holds a branch

The fake merge queue SHALL let a test hold a branch on a check and a file since a time, naming the entries that it keeps, and end that hold. While it stands, those entries SHALL wait through every round, their records SHALL give the hold, and the inbox of each place that submitted one from its worktree SHALL give one notice until it is confirmed. An entry by name or of a request SHALL have no notice (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: Held and let go

- **WHEN** the test `the_fake_merge_queue_holds_a_branch` holds `main` with a worktree's entry and one by name, runs a round, ends the hold and runs another
- **THEN** both wait through the first round with the hold on their records, only the worktree's inbox gives a notice, and after the hold ends no inbox gives it, no record has a hold and the second round moves them
