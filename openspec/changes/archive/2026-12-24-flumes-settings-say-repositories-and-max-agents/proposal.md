# Proposal

New names in this change:

- `repositories`: the table of Flume's settings on a computer that holds what one repository's agents take, `[repositories."acme/web"]`. The key was `repos`.
- `max_agents`: the most agents that run at once, on the computer under `[host]`, in a stream, or on one account. The key was `agents` in each of the three.

## Why

Two keys of Flume's settings on a computer mislead. `repos` is `repository` in every other file, and `agents` is both a count and the table of the agents' settings (`settings-keys-that-mislead-take-a-plainer-name`). Flume also passes over most keys that it does not know: `max_agnts = 4` leaves a computer with no bound, and nothing says so. A key in a file that other people keep is hard to change later, so each form changes before they keep one.

## What Changes

- **BREAKING**: `[repos."<owner>/<name>"]` is `[repositories."<owner>/<name>"]`, and the count `agents` is `max_agents` on the host, a stream and an account. The tables of agents' settings, `[agents]` and `[kinds.<kind>.agents]`, keep their name.
- **BREAKING**: `[host] terminal`, the older name of `[host] multiplexer`, is refused, naming `multiplexer`. `terminal_app` stays.
- **BREAKING**: Flume refuses a file with a key that it does not know, in the agents' settings too, and names the closest key. An agent program's own settings are that program's, and Flume judges nothing in them.
- **BREAKING**: a length of time has a unit, `s`, `m`, `h`, `d` or `w`: `keep_open = "0s"`, not `"0"`.
- One refusal names every such key of the file, each with what to write, so a person changes the file in one go.
- A local file with such a key is left out whole, as today, and `flume status` names each one.
- An unknown key in a stream's table for a label, a kind or a stage refuses the file. Today it refuses the starts that read it.
- Flume's Nix module declares the new keys and refuses a time with no unit.
- What Flume prints as JSON keeps its field names.

This goes out in the release that first reads `[[selectors]]`, so each computer's file changes once.

## Capabilities

### New Capabilities

### Modified Capabilities

- `host-configuration`: the refusal of unknown keys, old keys and times with no unit, all in one refusal; the new names in the layers, the pins and status.
- `host-module`: the module's options under the new names, and its times.
- `store-profile`: the new names, and the form of `keep_open` and `ends_expire`.
- `streams`: `max_agents` on the host and a stream, and `multiplexer` as the one name of the host's multiplexer.
- `stream-labels`: an unknown key of a label refuses the file and no longer a start.
- `stream-sessions`: the requirement on a table's other key goes, and a session in the host's agents table refuses the file.
- `seam-contracts`: the host's facts hold no unknown key.
- `kind-sources`: a source file's refusal names the closest key.
- `host-selectors`, `launching`, `agent-effort`, `agent-profile`, `drive-variables`, `own-settings`: the tables' new names.

## Impact

- `crates/flume/src/host/`: the reader of the settings, `config.rs`, and a new `known_keys.rs`.
- `crates/flume-seams`, `crates/flume-core/src/room.rs`, `crates/flume-conformance` and `crates/flume-fakes`: the reader of a length of time, and the unknown keys that they carry today.
- `nix/`: the options, the rendered file's fixture and their tests.
- `site/`: the settings' reference, the guides to agents' settings and to herdr, and the install page.
- `plugins/`: the herdr plugin's README and the Claude Code plugin's test of its hooks, which write `terminal`.
- Outside this repository: crew's Nix module, two files of Boomdrive's, and each computer's own settings. design.md gives their lines and the order.
