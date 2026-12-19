# Spec Delta

## ADDED Requirements

### Requirement: The managed layer names the root of the host's main checkouts

The host's configuration SHALL read `[host] main_checkouts`, the folder that holds each drive's main checkouts at `<main_checkouts>/<owner>/<name>` and their workspaces, an absolute path or a leading `~` the home, from the managed layer alone, none where it is not given, refusing any other form naming the key. Status SHALL give it with its layer (C.7; `flume-host-keeps-a-main-checkout-of-each-repository`).

#### Scenario: A root named

- **WHEN** the unit test `the_hosts_main_checkouts_root_is_the_managed_layers` reads a managed layer that gives `[host] main_checkouts = "~/Code"`
- **THEN** the host reads the root under the home, and status gives it from the managed layer

#### Scenario: No root named

- **WHEN** the same test reads a managed layer that gives no `main_checkouts`
- **THEN** the host names no root, and keeps no main checkout

#### Scenario: A root refused

- **WHEN** the same test reads a managed layer that gives `[host] main_checkouts = "Code"`, `"~other/Code"` or `3`
- **THEN** the configuration is refused naming `host.main_checkouts`, as any `[host]` key out of its form is (C.7)

#### Scenario: A root in the local layer

- **WHEN** the same test reads a local layer that gives `[host] main_checkouts = "/elsewhere"` over a managed layer that gives none
- **THEN** the local layer is not taken, status naming the key, and the host names no root (C.7)
