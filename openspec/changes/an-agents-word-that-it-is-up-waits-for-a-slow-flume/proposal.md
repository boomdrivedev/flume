# Proposal

## Why

On 2026-12-22, on deneb at a load of about 115, a propose agent came up and stood at an empty prompt, and flume never typed its prompt. Its hook writes the agent's word that it is up only after flume host has answered it. Claude Code ends that hook at 20 seconds, and nothing says the word again. The stage stayed `starting`, with no `started.json`, and only its limit of 30 minutes would end it (trackers/flume-fixes/evidence/2026-12-22-a-start-never-typed). That the hook ran out of time is the likely cause. It is not shown for that start, but the code loses the word this way whenever flume host is slow or away.

## What Changes

- **flume writes what a start runs under beside the start, before its agent opens.** The start's record goes into a file of the start's own in the place's own folder: the program, the account's name, the mode, the session and the variables' digests. The agent's environment names the file as `FLUME_RECORD`.
- **The agent's word waits for flume.** The SessionStart hook compares the agent with that file and writes the word beside it. It asks flume host nothing, so a flume host that is slow or away loses no word. flume reads the word at its next look, as it does now.
- **The agent's word that it received its first prompt waits the same way.** The UserPromptSubmit hook makes the same check of the same record. Where that word is lost, flume types the prompt again and then reads the start never begun, so a start whose agent is up would still not go on.
- **A hook that finds another agent than its start asked for waits at most 5 seconds on flume host.** It writes what differed, then asks flume host to settle the place. A first prompt in another mode is then held back within the hook's time, also where flume host is silent.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `start-integrity`: a start's record stands in a file of the start's own before its terminal opens it.
- `own-settings`: a start with no own settings lists no file of them, though its command lists its record.
- `claude-code-plugin`: the started and the received ack are taken with no answer from flume host, and a hook's ask for a settle is bounded.
- `stage-runs`: a start goes on by itself from a word written while flume host was silent or away.

## Impact

- `crates/flume-core`: `start.rs` and `start_record.rs`, which write the file and name it in the agent's environment.
- `crates/flume`: `profiles/agent/claude/hook.rs`, whose two acks read the file, and `served.rs`, for the bounded ask.
- `crates/flume-conformance` and `crates/flume/tests/profiles`: the scenarios and the tests.
- `site/`: `guides/claude-code.mdx`, `reference/state.md`, `reference/configuration.md`, `reference/commands.md`.
- An agent's environment gains `FLUME_RECORD`. No held state, socket line, answer or seam changes, and there is no new dependency.
