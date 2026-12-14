## ADDED Requirements

### Requirement: settings declares the host's fetcher

The module SHALL declare `host.fetcher`, a word naming the profile of the host's fetcher, whose description says that flume fetches for itself at a launch alone where it is unset, and that a host whose sluice host answers the head ask names `sluice`. It SHALL be null unless set, and left out of the file where null.

#### Scenario: The fetcher rendered

- **WHEN** `nix:test` renders `settings` holding `host.fetcher = "sluice"`, then `settings` that leaves it unset
- **THEN** the first file holds `fetcher = "sluice"` under `[host]`, and the second holds no `fetcher`
