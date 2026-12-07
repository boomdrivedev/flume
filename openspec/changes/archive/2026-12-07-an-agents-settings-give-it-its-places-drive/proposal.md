# Proposal

## Why

A tool that an agent runs reads its drive from a variable of its environment. boom, for example, takes its drive from `--drive`, else `BOOM_DRIVE`, else `local`, and a launcher sets `BOOM_DRIVE` (`boom-takes-its-drive-from-drive-boom-drive-or-local@e388e3fec8b2`). flume launches each place into a drive (`a-places-drive-is-the-one-its-launch-names@74e78ea32aaa`), but sets no variable of an agent's environment to that drive. So an agent of a place of an attached drive runs boom against `boom_local`, and its records go to the wrong drive.

flume gives an agent its settings and its place, and nothing else (`an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment@60884385afb8`), and names no tool (`code-outside-a-profile-names-no-tool@689dfd51f07b`). An account's variables cannot carry the drive: an account serves many places of many drives. The host's settings can name the variables, and flume can set each to the place's drive.

## What Changes

- Each agents table of the host's configuration may give `drive_variables`, a list of names of variables. It is resolved at each start from the host's layers, taken whole from the first that gives it, a stage's own first in each, as `keep_open` is from those layers. No layer gives one by default.
- At each start, the agent's environment holds each drive variable set to the id of its place's drive, `local` for a place of `local`, under an account or under no pool alike.
- flume sets no drive variable that no layer names, and its code names no tool's variable.
- A drive variable that is no variable's name, a name given twice in one list, or a name that flume or the terminal sets for every agent (a name that starts `FLUME_`, `PATH`, `SHELL`, `OTEL_RESOURCE_ATTRIBUTES` and `TRACEPARENT`) refuses every launch and start, naming the table, the key and the name.
- A drive variable that the account chosen at a start also gives refuses that stage, naming the variable, the account, the stage and the layer. No agent starts until a retry.
- A start's record holds each drive variable's digest, as for each variable of the agent's resolved environment, so the agent's word is taken only where its drive variables match.
- Status gives an agent's `drive_variables` with its layer, as written.
- A repository's settings and a kind's declaration that give `drive_variables` fail to read, naming the field and saying that the host gives it. A launch's `--agent drive_variables=…` is refused the same way.

## Capabilities

### New Capabilities

- `drive-variables`: the variables of an agent's environment that the host's settings name and flume sets to the place's drive: the setting in the host's agents tables and how it resolves, the value that each variable takes, the names that flume refuses, and an account that gives the same variable.

### Modified Capabilities

- `account-pools`: an agent that runs under no account has no account's variable beyond the login environment, beside the drive variables that its settings name.
- `start-integrity`: a start's record holds the digest of each drive variable, as of each variable of the agent's resolved environment, so the started ack is taken only where each matches.
- `place-status`: status gives an agent's drive variables with the layer that gave them.
- `kinds-profile`: a declaration's agents table that gives `drive_variables` fails to read, naming the field.
- `command-line`: `flume launch --agent [<stage>.]drive_variables=…` is refused, naming the field and saying that the host gives it.

## Impact

- `crates/flume-seams/src/kinds.rs`: `Settings` gains `drive_variables`, taken whole by `under`, which a held state written before reads as none.
- `crates/flume/src/host/config.rs`: each host agents table reads and checks `drive_variables`.
- `crates/flume-core/src/settings.rs` and `start.rs`: the setting resolves with its layer, and each drive variable joins the environment at the start, before the start's record. An account's variable of the same name refuses the stage.
- `crates/flume/src/commands/launch.rs` and `crates/flume/src/profiles/kinds/weir/mod.rs`: refuse the setting where the launch or a declaration gives it.
- `crates/flume-core/src/answer.rs` and `crates/flume/src/commands/print.rs`: status gives the setting.
- The conformance suite gains scenarios in `crates/flume-conformance/src/engine/agent_settings.rs`, over the fakes and with a variable name of no tool's.
- `site/src/content/docs/reference/configuration.md` and `guides/agent-settings.md` name `drive_variables`.
- Nothing changes for a host whose configuration gives no `drive_variables`. Other tools: none change. A host's operator names `BOOM_DRIVE` in the host's configuration for boom.
