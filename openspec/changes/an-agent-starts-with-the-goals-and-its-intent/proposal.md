# Proposal

## Why

An agent that Flume starts knows its brief and nothing of what the work is for. Flume has no goals, and it holds an intent as a name alone, so an agent that is unsure has nothing to decide from. The person, 2026-12-27: "You can see how important it is from a context management perspective that each of these agent sessions that we launch with [Flume] has the correct context."

## What Changes

- A launch may give goals. Where it gives none, they are the text of the file that `[prompt] goals` of the repository's `.config/flume.toml` names, read at the base's revision.
- A launch that names an intent may give its words. Where it gives none, Flume reads them once from the claims store that the repository binds.
- Each agent starts with a standing prompt: the goals, the intent's words, the stage's standing instructions and the settings' instructions, in that order, each as written. The repository's rules take their place after the goals in work beside this change.
- A stage's `standing` file, which the kind format already holds, reaches its agent. Standing instructions that ask for a part of a prompt refuse the launch.
- A stage of a statechart kind may leave out the goals or the intent, by `goals = false` and `intent = false` in its `params`. change@14's apply leaves out both, since it builds from the change that propose wrote.
- `flume intent` gives an agent the words of its intent again, with the claims accepted under it. The prompt of each agent that starts with those words says so.
- `flume launch`, the `launch` tool over MCP and a role's entry take the new words. `flume prompt` and status show what an agent gets and where it came from.
- The fix that Flume launches for a base place gets the goals that the base place's launch gave, and its intent's words.
- The tree pins boom 0.51.0, since 0.38.0 holds no intent.

## Capabilities

### New Capabilities

- `standing-prompt`: what an agent starts with ahead of its prompt, where each layer comes from, and how the agent reads its intent again.

### Modified Capabilities

- `agent-profile`: Claude Code gets the whole standing prompt by the file that held the settings' instructions.
- `kinds-profile`: the goals' file of a repository, and a stage's standing instructions, are read.
- `command-line`: `flume launch` takes goals and an intent's words, `flume intent` is new, and `flume prompt` gives the standing prompt.
- `seam-contracts`: the claim store reads an intent.
- `claims-profile`: Boom's intents are read, and the pinned boom moves.
- `base-places`: a fix carries its base place's goals and its intent's words.
- `role-waking`: a role's entry gives its intent's words.
- `place-status`: status says where a place's goals and its intent's words came from.

## Impact

- The crates `flume-seams`, `flume-core`, `flume-fakes`, `flume-conformance` and `flume`; `devenv.nix`; the site.
- The agent seam's `command` takes the standing prompt. No published schema changes: `PlaceLaunched.intent.digest`, null until now, holds the digest of the intent's words.
- A repository that names no goals and binds no claims store, and a launch that gives neither, start their agents as today.
