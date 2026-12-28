# Proposal

## Why

A rule that a planning agent misses is built into the work, and each later agent follows the plan. Today an agent that plans or judges starts with a hook's text that its harness cuts, and must go and look for the rest. The person, 2026-12-27: "it's the proposal stage that needs most of the context."

`a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository@fbd08dd92c51` decides that such a stage starts with every rule of its repository, whole, in its standing prompt. This change builds that decision.

## What Changes

- A repository names the command that prints all its rules, `command` of a table `[rules]` in `.config/flume.toml`. Flume reads it at the head of the default branch.
- A stage of a kind asks for the text with `repository_rules = true`, a key that the kind format already has. A stage that does not ask starts as today.
- At each start of an agent of such a stage, Flume runs the command in the place and puts what it printed, whole, in the agent's standing prompt, ahead of the settings' instructions.
- While the command fails, the stage waits. It takes no room and no account, Flume tries again each minute, and status gives the command's words.
- Where the repository names no command, the stage starts with no rules, and status says so.
- Status gives, for each start of such a stage, the command, the length of the text and its SHA-256, so that anyone can check what arrived.
- The prompt of such an agent says that a subagent holds none of the rules.
- `flume prompt` gives the standing prompt apart from the prompt, with the rules in it.
- Propose and verify of Flume's own `change@14` ask. Its apply, `fix@3` and `chore@3` build, and do not.
- This repository names `boom rules` as its command.

## Capabilities

### New Capabilities

- `repository-rules`: how every rule of a repository reaches the agent of a stage that asks for them, whole at each start, and what the stage does while they cannot be read.

### Modified Capabilities

- `kinds-profile`: the repository's command for its rules is read, and whether a stage asks for them; which of Flume's own stages ask.
- `host-queue`: rules that cannot be read are a reason that holds a waiting stage.
- `place-status`: status gives what rules a start was given.
- `command-line`: `flume prompt` gives the standing prompt with the rules.

## Impact

- The crates `flume-seams`, `flume-core`, `flume-fakes`, `flume-conformance` and `flume`; this repository's `.config/flume.toml`; the site.
- The place seam gains an operation, and the agent seam's `command` takes the standing prompt.
- No published schema changes, and weir's pin stays: its format has `repository_rules` at the pinned revision.
- `change@14` is in no release, so it changes in place, with its hash.
- A host needs boom 0.48.0 or later on its login path for this repository's command. An older one prints its own refusal, which status shows while the stage waits.
- The standing prompt of a stage that asks grows by the repository's rules, about 113,000 characters for this repository.
