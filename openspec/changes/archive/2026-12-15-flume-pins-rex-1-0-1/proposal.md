# Proposal

## Why

Rex published its first stable release, 1.0.1, at
`https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz`. flume pinned
0.1.0-preview.14 from Rex's preview channel, which moves weekly. flume
pins one release of Rex and checks each command, field and refusal that
the Rex profile reads against it
(`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`,
`tools-at-their-pinned-versions`), so the pin moves to the stable
release and the profile is checked against it.

The Rex profile's 42 tools tests pass against 1.0.1, whose server
answers at API revision 31. Its `send-key` refuses and types every key
as 0.1.0-preview.14 did, and it still has no terminal client. The
profile's refusals and the spec name the pinned release, as the herdr
profile's name herdr 0.9.5, so they name 1.0.1.

## What Changes

- **The pin.** `devenv.yaml` takes Rex's flake by the URL its stable
  release 1.0.1 keeps for good, locked in `devenv.lock`.
- **The refusals name 1.0.1.** The relay refuses a key it does not hand
  `send-key` naming it as a key Rex 1.0.1 cannot type, and attach of a
  view in a window is refused saying that Rex 1.0.1 has no terminal
  client. Nothing else in the profile changes.
- **The spec names 1.0.1.** The Rex profile is checked against the pinned
  Rex, 1.0.1 or later at API revision 12.

## Capabilities

### Modified Capabilities

- `terminal-profiles`: the pinned Rex is 1.0.1, and the relay's refusals
  name it.

## Impact

- `devenv.yaml` and `devenv.lock`: the pin.
- `crates/flume/src/profiles/terminal/rex/mod.rs`: the refusals' words
  and the comments that name the pinned release.
- `crates/flume/tests/profiles/tools/terminal_rex.rs` and
  `crates/flume/tests/profiles/stand-in/claude.rs`: the words the tools
  tests read and the stand-in's note.
- No command, JSON form, store schema or claim changes.
