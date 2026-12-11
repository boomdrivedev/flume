## ADDED Requirements

### Requirement: flume host's service finds Claude Code's own install

The `PATH` of `flume-host` SHALL be the user's profiles, then the
operating system's folders, then the user's `~/.local/bin`, last, where
Claude Code's own installer puts `claude`. A tool that a profile
installs SHALL come before anything in `~/.local/bin`
(flume-hosts-service-path-ends-with-the-users-local-bin).

#### Scenario: The service's PATH on nix-darwin

- **WHEN** `nix:test` evaluates a nix-darwin system of aarch64-darwin whose primary user is alice, at `/Users/alice`, with `services.flume.enable` set
- **THEN** the `PATH` of the launchd agent `flume-host` is alice's profiles, then `/run/current-system/sw/bin`, `/nix/var/nix/profiles/default/bin`, `/usr/local/bin`, `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin`, then `/Users/alice/.local/bin`

#### Scenario: The service's PATH on NixOS

- **WHEN** `nix:test` evaluates a NixOS system of x86_64-linux with `services.flume.enable` set and `services.flume.user` alice
- **THEN** the `PATH` of the user unit `flume-host` is alice's profiles, then `/run/wrappers/bin`, `/run/current-system/sw/bin` and `/nix/var/nix/profiles/default/bin`, then `%h/.local/bin`
