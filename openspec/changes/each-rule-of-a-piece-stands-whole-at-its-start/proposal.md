# Proposal

## Why

A build session starts with the names of the rules that its work must keep, at best, and holds the text of none. An agent that must go and look often does not. `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@ddf2e0cef787`, before the person for their signature, decides that code puts each of those rules there, whole, in each stage that lists them. The stage that applies a written change does what its tasks say, and gets no rule. This change builds its point 2, and what its point 8 says of the work's rules.

## What Changes

- A launch names each rule that its work must keep, apart from its brief: `--rule <name>@<version>`, once for each rule, in the order that the agent gets them. The `launch` tool over MCP takes the same as the list `rule`.
- Flume hands those names to the command of each source that a stage's `context` asks (`stage-context`). A stage that lists no such source gets no text of them, and no command is run for it.
- Of Flume's own kinds, propose and verify of `change@14` list the rules of the work, and the one stage of `fix@3` and of `chore@3`. Apply of `change@14` does not.
- While a source's command fails, the stage waits and takes no room. Status names the source and gives the command's words. Flume asks again after a minute.
- A launch is refused where a rule is not of the form `<name>@<version>`.
- `flume prompt` shows the rules as the agent would get them, and status lists the rules that a place's launch named.
- The fix that Flume launches for a base place gets the rules of the base place's launch.
- This repository names `boom rules` as its source `boom`.

## Capabilities

### New Capabilities

- `piece-rules`: what Flume does with the names of the rules that a launch gives for its work.

### Modified Capabilities

- `launching`: a launch may name rules, its place keeps them, and what refuses them.
- `command-line`: `flume launch` and the `launch` tool take the rules.
- `place-profile`: a command of the repository runs in a place and answers with what it printed.
- `host-queue`: a source that cannot be asked is a reason that holds a waiting stage.
- `place-status`: status gives the rules of a place.
- `base-places`: a fix carries the rules of its base place's launch.

## Impact

- The crates `flume-seams`, `flume-core`, `flume-fakes`, `flume-conformance` and `flume`; this repository's `.config/flume.toml`; the Claude Code plugin's `/launch`; the site.
- Rollway names the rules in its launch by the option above, in its own change `rollway-names-a-pieces-rules-in-its-launch`.
- No published schema changes. An offer that a host takes from the cloud has no field for rules, so its place starts with none until the offer's schema gains one.
- `change@14`, `fix@3` and `chore@3` are in no release, so they change in place, with their hashes.
- A launch that names no rule starts its agents as today.
