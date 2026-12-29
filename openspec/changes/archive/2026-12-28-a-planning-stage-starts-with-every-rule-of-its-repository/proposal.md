# Proposal

## Why

A rule that a planning agent misses is built into the work, and each later agent follows the plan. An agent that plans or judges and starts with a hook's text gets what its harness leaves of it, and must go and look for the rest. The person, 2026-12-27: "it's the proposal stage that needs most of the context."

`a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository@74aadaa081a2` decides that such a stage starts with every rule of its repository, whole, in its standing prompt. This change builds that decision.

## What Changes

- A repository names the source of its rules, `[context.<name>]` in `.config/flume.toml`. Flume reads it at the head of the default branch.
- A stage of a kind asks for the text by an entry of its `context`. A stage that lists no such entry gets none, and no command is run for it.
- At each fresh start of an agent of such a stage, Flume runs the source's command in the place and puts what it printed, whole, in the agent's standing prompt, where the list places the entry.
- While the command fails, the stage waits. It takes no room and no account, Flume asks again each minute, and status gives the command's words.
- Where nobody names the source, the stage starts without the entry, and status says so.
- Status gives, for each start, the command, the length of the text and its SHA-256, so that anyone can check what arrived. A start that goes on with a conversation gives what the conversation began with.
- `flume prompt` gives the standing prompt apart from the prompt, with the rules in it.
- Propose and verify of Flume's own `change@14` ask. Its apply, `fix@3` and `chore@3` build, and do not.
- This repository names `boom rules` as its source `boom`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `stage-context`: the text of a source reaches the agent of a stage that lists it, whole, and what the stage does while the source cannot be asked; status of a start that carries its conversation.
- `kinds-profile`: a repository's sources and a stage's list are read; which of Flume's own stages ask for the repository's rules.
- `host-queue`: a source that cannot be asked is a reason that holds a waiting stage.
- `place-status`: status gives the size of each text that a start was given.
- `command-line`: `flume prompt` gives the standing prompt.

## Impact

- The crates `flume-seams`, `flume-core`, `flume-fakes`, `flume-conformance` and `flume`; this repository's `.config/flume.toml`; the site.
- No published schema changes.
- `change@14` is in no release, so it changes in place, with its hash.
- A host needs `boom` on its login path for this repository's command. One that refuses has its words shown by status while the stage waits.
- The standing prompt of a stage that asks grows by the repository's rules, more than 100,000 characters for this repository.
