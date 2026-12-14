## ADDED Requirements

### Requirement: The managed layer names the host's fetcher

The host's configuration SHALL read `[host] fetcher`, the profile of the host's fetcher, `sluice` or `git`, from the managed layer alone, `git` where it is not given. A word that names no fetcher's profile SHALL be refused naming `host.fetcher` and the profiles, and status SHALL give it with its layer (C.7; `sluice-host-alone-fetches-and-only-when-an-act-asks`, point 10).

#### Scenario: The sluice fetcher named

- **WHEN** the unit test `the_hosts_fetcher_is_the_managed_layers` reads a managed layer that gives `[host] fetcher = "sluice"`
- **THEN** the host's fetcher is the sluice profile, and status gives `host.fetcher` from the managed layer

#### Scenario: No fetcher named

- **WHEN** the same test reads a managed layer that gives no `fetcher`
- **THEN** the host's fetcher is the git profile

#### Scenario: A fetcher refused

- **WHEN** the same test reads a managed layer that gives `[host] fetcher = "rsync"`, or `fetcher = 3`
- **THEN** the configuration is refused naming `host.fetcher`, the first naming `sluice` and `git`

#### Scenario: A fetcher in the local layer

- **WHEN** the same test reads a local layer that gives `[host] fetcher = "sluice"` over a managed layer that gives none
- **THEN** the local layer's key is not taken, status naming it, and the host's fetcher is the git profile (C.7)
