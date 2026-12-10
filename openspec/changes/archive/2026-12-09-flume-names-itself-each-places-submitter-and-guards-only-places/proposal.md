# Proposal

## Why

On 2026-12-08 the code agent of a held fix wrote its submit into a script and ran it. flume's guard reads only the words of a command, so it let the script through, and sluice took the submission because it knows nothing of flume's hold. `a-worktree-names-its-one-submitter@e3f949d727a0` rules that the kernel proves the submitter: `flume host` claims each place's worktree in sluice's store for its own socket, and sluice takes a submission from that worktree only from the process that serves that socket. sluice 0.121.0 and later take the claim and check each submit against it. flume does not claim yet. It still submits by starting the `sluice` command, and its guard also refuses a submit in a standing role's session, which is not a place.

## What Changes

- `flume host` claims each place's worktree, its path and its branch, for its own socket, over sluice host's socket: at the place's launch, before its first stage starts, and at each settle for each live place that it has no taken claim for. A refused claim does not refuse the launch. flume host says it in one line and claims again at the next settle.
- `flume host` releases a place's claim before it removes the place.
- Each submission of a place, from its worktree or by name, and each take of a base, goes to sluice host as a `submit` ask on sluice host's socket from flume host's process. flume starts no `sluice` command to submit. The sluice profile reads sluice's release from sluice host's hello, not from `sluice --version`.
- The core makes a claim, a release, a submit or a take only in flume host's engine. The core in any other process, the command line or a hook, asks flume host for that act by a new `submitter` ask on flume host's socket. flume host does the act with the same checks and answers once it is done.
- The merge-queue seam gains a claim and the release of a claim. The fake merge queue keeps each claim until its release, and can refuse a claim.
- The guard against submit and push words acts only in the session of a place that has a branch. A standing role's session, whose place has no branch, is not guarded.
- devenv pins sluice 0.122.0, whose sluice host takes the claim and refuses a submit that the claim's submitter did not send.

## Capabilities

### New Capabilities

- `place-submitter`: `flume host` as each place's one submitter. It claims each place's worktree at its launch and at its settles. It makes each submission and take, and releases the claim before the place is removed. Any other process of flume asks flume host for these acts by its socket's `submitter` ask.

### Modified Capabilities

- `merge-queue-profile`: the sluice profile submits and takes over sluice host's socket, with no `sluice` command and no caller's environment. It reads sluice's release from sluice host's hello, claims a worktree for flume host's socket, releases that claim, and reads sluice's `claimed` refusal as a refused submit.
- `seam-contracts`: the merge-queue seam's claim and release of a claim, and their types.
- `seam-fakes`: the fake merge queue keeps each claim until its release, and scripts a refused claim.
- `agent-profile`: the PreToolUse guard refuses a submit, merge or push only in the session of a place that has a branch.

## Impact

- `crates/flume-seams/src/merge_queue.rs`: `claim`, `release_claim`, `Claimed` and `ClaimReleased`.
- `crates/flume-fakes/src/merge_queue.rs` and `crates/flume-conformance`: the fake's claims, the seam's claim scenarios, and an engine module `submitters`.
- `crates/flume-core`: the engine's submitter, and the claim, submit, take and release that run only in flume host's engine (`launch.rs`, `submit.rs`, `take.rs`, `tidy.rs`, `settle.rs`, `lib.rs`).
- `crates/flume/src/profiles/merge_queue/sluice/`: submit, take, claim and release over sluice host's socket (`ask.rs`, `mod.rs`).
- `crates/flume/src/served.rs` and `crates/flume/src/resident.rs`: the `submitter` ask, its client, and the claims after each settle.
- `crates/flume/src/profiles/agent/claude/`: `FLUME_BRANCH` in the agent's command, and the guard reads it.
- `devenv.nix`: sluice 0.122.0 and its three checksums.
- The site's merge-queue, Claude Code, walkthrough and configuration pages.
- sluice: none. Its 0.121.0 already holds the claim, its release and the check at submit (`worktree-claims`).
