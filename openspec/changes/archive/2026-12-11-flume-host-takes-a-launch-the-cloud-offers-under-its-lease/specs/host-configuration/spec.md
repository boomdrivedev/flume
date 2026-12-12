# Spec Delta

## ADDED Requirements

### Requirement: The managed layer names the root of the host's clones

The host's configuration SHALL read `[host] clones`, the folder that holds the host's one clone of each repository at `<clones>/<owner>/<name>/<name>.git`, an absolute path or a leading `~` the home, from the managed layer alone, none where it is not given, refusing any other form naming the key, and status SHALL give it with its layer (C.7; `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`).

#### Scenario: A root named

- **WHEN** the unit test `the_hosts_clone_root_is_the_managed_layers` reads a managed layer that gives `[host] clones = "~/.local/share/boomdrive/repositories"`
- **THEN** the host reads the root under the home, and status gives it from the managed layer

#### Scenario: No root named

- **WHEN** the same test reads a managed layer that gives no `clones`
- **THEN** the host names no root, and has no clone of any repository

#### Scenario: A root refused

- **WHEN** the same test reads a managed layer that gives `[host] clones = "repositories"`, or `clones = 3`
- **THEN** the configuration is refused naming `host.clones`, as any `[host]` key out of its form is (C.7)

#### Scenario: A root in the local layer

- **WHEN** the same test reads a local layer that gives `[host] clones = "/elsewhere"` over a managed layer that gives none
- **THEN** the local layer is not taken, status naming the key, and the host names no root (C.7)
