## ADDED Requirements

### Requirement: The managed layer names the host's inbox

The host's configuration SHALL read `[host] inbox`, the profile of the host's inbox, `millpond`, from the managed layer alone, none where it is not given. A word that names no inbox's profile SHALL be refused naming `host.inbox` and the profiles, and status SHALL give it with its layer. Its name and value are drafts that the person settles on the configuration page (`a-settings-names-are-settled-on-its-draft-documentation`).

#### Scenario: The millpond inbox named

- **WHEN** the unit test `the_hosts_inbox_is_the_managed_layers` reads a managed layer that gives `[host] inbox = "millpond"`
- **THEN** the host's inbox is the millpond profile, and status gives `host.inbox` from the managed layer

#### Scenario: No inbox named

- **WHEN** the same test reads a managed layer that gives no `inbox`
- **THEN** the host names no inbox

#### Scenario: An inbox refused

- **WHEN** the same test reads a managed layer that gives `[host] inbox = "mailbox"`, or `inbox = 3`
- **THEN** the configuration is refused naming `host.inbox`, the first naming `millpond`

#### Scenario: An inbox in the local layer

- **WHEN** the same test reads a local layer that gives `[host] inbox = "millpond"` over a managed layer that gives none
- **THEN** the local layer's key is not taken, status naming it, and the host names no inbox (C.7)

### Requirement: The managed layer names the drives whose sources the host runs

The host's configuration SHALL read `[host] sources`, the ids of the drives whose sources this host runs, from the managed layer alone, none where it is not given. A value that is not a list of non-empty strings SHALL be refused naming `host.sources`. A `sources` that names a drive while no `inbox` is given SHALL be refused naming `host.inbox`. Status SHALL give it with its layer. Its name is a draft that the person settles.

#### Scenario: Two drives named

- **WHEN** the unit test `the_drives_whose_sources_the_host_runs_are_the_managed_layers` reads a managed layer that gives `[host] inbox = "millpond"` and `sources = ["drv-a", "drv-b"]`
- **THEN** the host runs the sources of `drv-a` and `drv-b`, and status gives `host.sources` from the managed layer

#### Scenario: Sources refused

- **WHEN** the same test reads a managed layer that gives `sources = "drv-a"`, then `sources = [""]`, then `sources = ["drv-a"]` with no `inbox`
- **THEN** the first two are refused naming `host.sources`, and the third naming `host.inbox`

#### Scenario: Sources in the local layer

- **WHEN** the same test reads a local layer that gives `[host] sources = ["drv-a"]` over a managed layer that gives `inbox = "millpond"` and no `sources`
- **THEN** the local layer's key is not taken, status naming it, and the host runs the sources of no drive (C.7)
