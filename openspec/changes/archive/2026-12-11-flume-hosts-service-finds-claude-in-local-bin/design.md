# Design

## Context

flume host starts each stage's agent, Claude Code among the programs, in a terminal it opens. Under the service manager, the agent's program is found on the service's `PATH`, which flume's module gives. Claude Code's own installer puts `claude` in `~/.local/bin`, a folder no login profile of Nix holds.

Four tools of the family give a service or a step a `PATH` of their own, each a copy of one list:

| Tool | Where | Runs `claude` | Holds `~/.local/bin` |
|---|---|---|---|
| flume | `nix/modules/darwin.nix`, `nixos.nix`: the service `flume-host` | yes, each stage's agent | no |
| crew | `nix/modules/companions/darwin.nix`, `nixos.nix`; `host-darwin.nix`, `host-nixos.nix` | yes, its plugin install and its jobs | yes, last |
| Boomdrive | `nix/modules/darwin.nix`, `nixos.nix`: `claudePath` | yes, its install into Claude Code's homes | yes, last |
| sluice | `nix/modules/darwin.nix`: the daemon | no | no |

Boomdrive's set sets only `ProgramArguments` of `flume-host` on nix-darwin, for its signed copy (Boomdrive's `on-macos-flume-hosts-service-runs-a-signed-copy`). Every other key of the agent, its `PATH` among them, is flume's module's. So the set's host runs flume host on flume's list.

## Decisions

### 1. The list is crew's

On nix-darwin the service's `PATH` is:

```text
/etc/profiles/per-user/<user>/bin
<home>/.nix-profile/bin
<home>/.local/state/nix/profile/bin
/run/current-system/sw/bin
/nix/var/nix/profiles/default/bin
/usr/local/bin
/usr/bin
/bin
/usr/sbin
/sbin
<home>/.local/bin
```

On NixOS it is:

```text
/etc/profiles/per-user/<user>/bin
%h/.nix-profile/bin
%h/.local/state/nix/profile/bin
/run/wrappers/bin
/run/current-system/sw/bin
/nix/var/nix/profiles/default/bin
%h/.local/bin
```

`~/.local/bin` is last. A user puts a tool there by hand, or a tool's own installer does. A tool that a profile installs comes first, so a copy in `~/.local/bin` never shadows it. NixOS's list gains `/nix/var/nix/profiles/default/bin`, which crew's and nix-darwin's lists hold. The unit keeps systemd's `%h` for the user's home, as before.

### 2. flume's modules own the list

flume's modules own the list for a service of the family that runs Claude Code (`flume-hosts-service-path-ends-with-the-users-local-bin`). crew and Boomdrive cite the claim where they run `claude`, in place of a reason of their own.

flume is the owner because its service starts Claude Code for each stage, and because the others take flume. Boomdrive's set and crew's flake each take flume's flake, so each can cite flume. flume takes neither, so it cannot cite or call them.

- Not taken: crew as owner. flume does not take crew, and a citation that points down the chain breaks when crew's file moves.
- Not taken: a function of flume's flake that the others call for the list. It is a new interface of the flake for eleven strings, and each other module changes to call it. A citation keeps each module's `PATH` where its service is declared, and each tool's own test holds its list.

Their citation is crew's and Boomdrive's change, in their own repositories.

### 3. sluice's daemon keeps its list

sluice's daemon starts no Claude Code, so its list has no reason to hold `~/.local/bin`. This change leaves it as it is.

### 4. A stand-in link can go

A host whose `claude` is only in `~/.local/bin` needs no link once it runs this flume. While a link such as `/usr/local/bin/claude` stays, `/usr/local/bin` comes before `~/.local/bin`, and both name the same `claude`. So the link changes nothing, and its owner can remove it.
