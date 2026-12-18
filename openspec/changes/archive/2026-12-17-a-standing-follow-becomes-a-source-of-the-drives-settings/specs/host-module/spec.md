## ADDED Requirements

### Requirement: settings declares the host's inbox and the drives whose sources it runs

The module SHALL declare `host.inbox`, a word naming the profile of the host's inbox, and `host.sources`, a list of drives' ids, whose descriptions say that each follow of a named drive becomes a source of the drive's settings on this host, that the configurer names each drive on one host, and that the managed layer alone gives each. Each SHALL be null unless set, and left out of the file where null.

#### Scenario: The inbox and the sources rendered

- **WHEN** `nix:test` renders `settings` holding `host.inbox = "millpond"` and `host.sources = [ "drv-a" ]`, then `settings` that leaves both unset
- **THEN** the first file holds `inbox = "millpond"` and `sources = ["drv-a"]` under `[host]`, and the second holds neither
