# Spec Delta

## ADDED Requirements

### Requirement: settings declares the root of the host's main checkouts

The module SHALL declare `host.main_checkouts`, an absolute path or one beginning `~`, as `host.clones` is declared, whose description says that it holds each drive's main checkouts and their workspaces, that flume host keeps none where it is unset, and that the managed layer alone gives it. It SHALL be null unless set, and left out of the file where null. A path under no home SHALL fail evaluation.

#### Scenario: The root rendered

- **WHEN** `nix:test` renders `settings` holding `host.main_checkouts = "~/Code"`, then `settings` that leaves it unset
- **THEN** the first file holds `main_checkouts = "~/Code"` under `[host]`, and the second holds no `main_checkouts`

#### Scenario: A root under no home

- **WHEN** `nix:test` evaluates `settings` holding `host.main_checkouts = "Code"`
- **THEN** evaluation fails naming `services.flume.settings.host.main_checkouts`
