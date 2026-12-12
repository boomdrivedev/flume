## ADDED Requirements

### Requirement: The merge queue's checks

The merge-queue seam SHALL give checks: for a place, the command that
runs in its worktree the checks its merge queue names for what the
place's head touched against its base, with nothing after it. Forming it
SHALL create no entry, move no branch and run nothing, and flume SHALL
run none of it and read nothing it reports
(`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`,
`flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands`).

#### Scenario: Checks formed for two bases

- **WHEN** the seam's scenarios ask a profile for the checks of a place on `main`, then of a place on `train/a`
- **THEN** each answer is one command naming the place's own base, the two differ only in the base, and read-submission of either branch gives no submission after them
