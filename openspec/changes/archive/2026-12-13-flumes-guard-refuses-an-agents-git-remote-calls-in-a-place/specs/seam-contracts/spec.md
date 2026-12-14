## ADDED Requirements

### Requirement: The merge queue's refresh

The merge-queue seam SHALL give refresh: for a place, the one-line command that has the merge queue's resident bring the host's copy of the place's repository up from its remotes, or none where the merge queue keeps no copy and flume fetches for itself. Forming it SHALL ask the merge queue nothing and run nothing. A profile that names no refresh SHALL keep no copy (`an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`).

#### Scenario: A profile that names no refresh

- **WHEN** the unit test `a_merge_queue_names_no_refresh_unless_its_profile_does` asks a merge queue that gives only the seam's required parts for the refresh of a place
- **THEN** it gives none
