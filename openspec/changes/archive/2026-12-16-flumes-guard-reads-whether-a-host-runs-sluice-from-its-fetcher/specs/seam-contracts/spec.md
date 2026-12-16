## MODIFIED Requirements

### Requirement: The merge queue's refresh

The merge-queue seam SHALL give refresh: for a place, the one-line command that has the merge queue's resident bring the host's copy of the place's repository up from its remotes, which a refusal of a call to a remote quotes; or none where its profile names none. Forming it SHALL ask the merge queue nothing and run nothing. It SHALL NOT say whether flume fetches for itself: the host's fetcher says that (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: A profile that names no refresh

- **WHEN** the unit test `a_merge_queue_names_no_refresh_unless_its_profile_does` asks a merge queue that gives only the seam's required parts for the refresh of a place
- **THEN** it gives none

## ADDED Requirements

### Requirement: The fetcher's refresh

The fetcher seam SHALL give refresh: the one-line command that has the host's fetcher bring the host's copy of a repository up from its remotes, run in a place's worktree, where the host's fetcher is a resident other than flume; or none where flume fetches for itself. Each profile SHALL give it, with no default. Forming it SHALL ask nothing and run nothing (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: The fake fetcher's refresh

- **WHEN** the unit test `the_fake_fetcher_gives_its_refresh_unless_flume_fetches_for_itself` asks the fake fetcher for its refresh, sets it to fetch for flume itself, and asks again
- **THEN** the first answer is `fetcher-refresh`, the second is none, and the fake fetcher's log holds no ask
