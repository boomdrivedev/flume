# Proposal

## Why

A build session starts with the names of the rules that its work must keep, at best, and holds the text of none. An agent that must go and look often does not. `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@c8efe00cffdf` decides that code puts each of those rules there, whole. This change builds its point 2.

## What Changes

- A launch names each rule that its work must keep, apart from its brief: `--rule <name>@<version>`, once for each rule, in the order that the agent gets them. The `launch` tool over MCP takes the same as the list `rule`.
- A repository names the command that prints one rule, `one` of a new table `[rules]` in `.config/flume.toml`. Flume adds `<name>@<version>` as its last word.
- At each fresh start of an agent, Flume runs that command for each rule and puts each text whole in the prompt, right after the brief.
- While a rule cannot be read, the stage waits and takes no room. Status names the rule and gives the command's words. Flume tries again after a minute, and starts the stage once every rule is read.
- A launch that names rules is refused where its repository names no such command, or where a rule is not of the form `<name>@<version>`.
- `flume prompt` shows the rules as the agent would get them, and status lists the rules that a place's launch named.
- The fix that Flume launches for a base place gets the rules of the base place's launch.
- This repository names `boom show` as its command.

## Capabilities

### New Capabilities

- `piece-rules`: the rules that a launch names for its work: how each reaches the agent whole at each start, and what a stage does while one cannot be read.

### Modified Capabilities

- `launching`: a launch may name rules, its place keeps them, and what refuses them.
- `command-line`: `flume launch` and the `launch` tool take the rules.
- `kinds-profile`: the repository's command for one rule is read.
- `place-profile`: a command of the repository runs in a place and answers with what it printed.
- `host-queue`: a rule that cannot be read is a reason that holds a waiting stage.
- `place-status`: status gives the rules of a place.
- `base-places`: a fix carries the rules of its base place's launch.

## Impact

- The crates `flume-seams`, `flume-core`, `flume-fakes`, `flume-conformance` and `flume`; this repository's `.config/flume.toml`; the Claude Code plugin's `/launch`; the site.
- Rollway names the rules in its launch by the option above, in its own change `rollway-names-a-pieces-rules-in-its-launch`.
- No published schema changes. An offer that a host takes from the cloud has no field for rules, so its place starts with none until the offer's schema gains one.
- A launch that names no rule starts its agents as today.
