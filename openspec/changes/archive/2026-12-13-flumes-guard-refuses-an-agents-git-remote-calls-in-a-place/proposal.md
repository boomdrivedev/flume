# Proposal

## Why

sluice host is each host's one fetcher of the clones under the host's clone root, and it fetches a repository only when an act needs the remote's state (`sluice-host-alone-fetches-and-only-when-an-act-asks@34b95f7bcec1`, its point 15). A place is a worktree of the host's clone, so an agent's `git fetch` in a place fetches that clone outside sluice host's floor, its backoff and its count. flume's guard refuses an agent's push today, but lets every fetch through, and flume's setting-up skill and its reference page tell the reader to run `git fetch`.

The person accepted `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs@c9153521cad9`: on a host with sluice, flume's guard refuses an agent's `git fetch`, `git pull`, `git ls-remote` and `git remote update` in a place, as it refuses a push. The refusal names sluice's command that refreshes the repository and the age of the copy, status reports each refusal, and flume's guides, skills and kinds tell no agent to fetch.

## What Changes

- **The merge queue names its refresh.** The merge queue seam gains `refresh`: for a place, the one-line command that has the merge queue's resident bring the host's copy of the place's repository up from its remotes, or none where the merge queue keeps no copy and flume fetches for itself. The sluice profile gives `sluice refresh` (`the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch`). The fake merge queue gives `queue-refresh`, or none where a test sets it to keep no copy. Forming it asks nothing and runs nothing.
- **The core answers what keeps a place's copy.** The engine gives, for a place, its merge queue's refresh with the age of each copy of its repository, as status gives the copies, or that no merge queue keeps the copy, or why it could not read the place's binding.
- **The guard finds a call to a remote.** The guard reads a shell line for `git fetch`, `git pull`, `git ls-remote` and `git remote update` wherever the line runs them, as it reads it for a push: after `&&`, in a pipeline, a subshell, `bash -c` or `eval`, behind `git -C` and `git -c`, and behind any command that runs another. A mention is never a call.
- **The guard refuses a call to a remote where the merge queue keeps the copy.** In a place's own session, the PreToolUse hook refuses a line that calls a remote where the place's merge queue names a refresh. Its words name the act, the refresh command and each copy's age, and it records the refusal, which status lists under the place's `refused_acts`. Where no merge queue keeps the copy, or flume cannot read the place's binding, the line goes and nothing is recorded. A standing role's session is guarded as it is for a push: not at all.
- **A conflict's merge needs no fetch.** The scenario and the fixtures of a conflict's fix run `git merge <revision>` alone, since the revision the merge queue tested against is in the host's clone.
- **No guide, skill or kind tells an agent to fetch.** The `setting-up-flume` skill and the reference page of `flume status --binding` tell the reader to run the merge queue's refresh where they told it to run `git fetch`. A unit test reads each file the binary writes into the plugin, and another each prompt and declaration of flume's own kinds, and finds no call to a remote in them. The Claude Code guide names the guard's new refusal.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-profile`: the guard refuses a call to a remote with git where the place's merge queue keeps the host's copy, naming the refresh and the copy's age, and records it; a conflict's merge runs no fetch; the guard of a call to a remote acts only in a place's own session.
- `seam-contracts`: the merge queue seam gives `refresh`, formed with no ask and no act.
- `seam-fakes`: the fake merge queue gives `queue-refresh`, or none where a test sets it to keep no copy, logging no call.
- `merge-queue-profile`: sluice's refresh is `sluice refresh`.
- `claude-code-plugin`: the `setting-up-flume` skill and every other file of the plugin tell no agent to call a remote.
- `kinds-profile`: flume's own kinds tell no agent to call a remote.

## Impact

- `crates/flume-seams/src/merge_queue.rs`: `MergeQueue::refresh`, none by default.
- `crates/flume-fakes/src/merge_queue.rs`: the fake's refresh and its setting.
- `crates/flume/src/profiles/merge_queue/sluice/mod.rs`: `refresh` gives `sluice refresh`.
- `crates/flume-core/src/`: the engine's answer of what keeps a place's copy, with its copies as `CopiesStatus` gives them.
- `crates/flume/src/profiles/agent/claude/guard.rs`: the read of a call to a remote beside the read of a refused act.
- `crates/flume/src/profiles/agent/claude/hook.rs`: the PreToolUse refusal of a call to a remote, its words and its record.
- `crates/flume/src/commands/print.rs`: the copy's line shared with the hook's words.
- `crates/flume/src/profiles/agent/claude/mod.rs` and `crates/flume/src/profiles/kinds/weir/mod.rs`: the tests that no file of the plugin and no own kind tells an agent to call a remote.
- `crates/flume/tests/profiles/hooks.rs`, `plugins/claude/tests/fixtures/pre-tool-use-merge.json`: the hooks' tests.
- `plugins/claude/skills/setting-up-flume/SKILL.md`, `site/src/content/docs/reference/commands.md`, `site/src/content/docs/guides/claude-code.mdx`: the words a reader is given.
- No JSON form, no store schema and no command changes. A refused call is one more entry of `refused_acts`, which already lists the guard's refusals.
