## ADDED Requirements

### Requirement: Each fetcher says whether flume fetches for itself

The sluice fetcher SHALL give `sluice refresh` as its refresh, the command the sluice merge queue profile gives, formed as text with no ask of sluice host and no `sluice` command. The git fetcher SHALL give none. Each SHALL be the one that `[host] fetcher` of the managed layer binds, as every command's core binds it, so the guard and each act's base read one fact (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: The refresh of each fetcher bound

- **WHEN** the unit test `each_fetcher_says_whether_flume_fetches_for_itself` binds the host's fetcher as the core binds it, from a managed layer that gives `[host] fetcher = "sluice"`, one that gives `fetcher = "git"` and one that gives none, and asks each for its refresh
- **THEN** the first is `sluice refresh`, the same text as the sluice merge queue profile's refresh of a place, and the other two are none
