# Proposal

## Why

On Amy Madden's Mac, at her onboarding on 2026-12-11, flume's service, the launchd agent `org.nixos.flume-host`, opened a terminal for a change's code stage and found no Claude Code. Claude Code's own installer had put `claude` in `~/.local/bin`. The service's `PATH` holds no `~/.local/bin`, so the stage did not start. Her agent linked `/usr/local/bin/claude` to `~/.local/bin/claude` in its place, and recorded the signal `flume-host-path-lacks-local-bin` in her drive.

flume v0.51.1's `nix/modules/darwin.nix` gives the service the user's profiles, then `/run/current-system/sw/bin`, `/nix/var/nix/profiles/default/bin`, `/usr/local/bin`, `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin`. `nix/modules/nixos.nix` gives the profiles, `/run/wrappers/bin` and `/run/current-system/sw/bin`. Neither holds `~/.local/bin`, and main is the same.

crew's companions run `claude` on the same list with `~/.local/bin` last, after the operating system's folders, "where Claude Code's own installer puts `claude`" (crew v0.73.11, `nix/modules/companions/darwin.nix` and `nixos.nix`). Boomdrive's set does the same for its install into Claude Code's homes. The tools differ on one list.

## What Changes

- **flume host's service finds Claude Code's own install.** On each platform the service's `PATH` is the user's profiles, then the operating system's folders, then the user's `~/.local/bin`, last, in crew's order. A tool that a profile installs still comes before anything in `~/.local/bin`.
- **NixOS's list is crew's.** The service's `PATH` on NixOS gains `/nix/var/nix/profiles/default/bin` after `/run/current-system/sw/bin`, as crew's and nix-darwin's lists have it.
- **One owner.** flume's modules own the list for a service of the family that runs Claude Code, in the claim `flume-hosts-service-path-ends-with-the-users-local-bin`. crew and Boomdrive cite it where they run `claude`.
- **No link is needed.** A host whose `claude` is only in `~/.local/bin` needs no link once it runs this flume. A stand-in link such as `/usr/local/bin/claude` can go.

## Capabilities

### New Capabilities

### Modified Capabilities

- `host-module`: a requirement that flume host's service has a `PATH` that ends with the user's `~/.local/bin`, after the operating system's folders.

## Impact

- `nix/modules/darwin.nix` and `nix/modules/nixos.nix`: the service's `PATH`.
- `nix/tests/darwin.nix` and `nix/tests/nixos.nix`: each reads the service's whole `PATH`, and fails on main.
- `site/src/content/docs/install.mdx`: what the module runs, and where it finds `claude`.
- No crate, no profile and no other tool changes. crew's and Boomdrive's citation of the claim is theirs, in their repositories.
- The fix reaches a host with a release of flume and a set that takes it. The set that Amy installs stays at flume v0.51.1 until the user says otherwise.
