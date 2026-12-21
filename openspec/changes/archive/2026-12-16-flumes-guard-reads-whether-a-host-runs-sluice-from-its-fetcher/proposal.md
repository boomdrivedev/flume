# Proposal

## Why

flume answers "is this a host with sluice?" with two facts. Each act reads its base through the host's fetcher, which `[host] fetcher` of the host's managed configuration names. The guard of an agent's call to a remote reads whether the place's merge queue names a refresh. On one host the two can disagree: a repository that binds no sluice merge queue, on a host whose fetcher is sluice, lets an agent fetch the clone that sluice host alone fetches.

The person accepted `flume-reads-whether-a-host-runs-sluice-from-one-fact@f088ee119fd2`: flume reads whether a host runs sluice from one fact of the host's managed configuration, the fact that names the host's fetcher, and each flume rule that applies on a host with sluice reads it. The guard is the rule that still reads another fact. It serves `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs@c9153521cad9` and `sluice-host-alone-fetches-and-only-when-an-act-asks@bc314639bc63`.

## What Changes

- **The host's fetcher names its refresh.** The fetcher seam gains `refresh`: the one-line command that has the host's fetcher bring the host's copy of a repository up, where the host's fetcher is a resident other than flume; none where flume fetches for itself. The sluice fetcher gives `sluice refresh`. The git fetcher gives none. The fake fetcher gives `fetcher-refresh`, or none once a test sets it to fetch for flume itself. Forming it asks nothing and runs nothing.
- **The core reads the guard's fact from the host's fetcher.** The engine's answer of what keeps a place's copy reads the host's fetcher that the engine was built with, the one that reads each act's base. Where the host's fetcher names a refresh, the copy is kept: the answer gives the place's merge queue's refresh and copies where the merge queue names a refresh, else the host's fetcher's refresh and copies. Where the host's fetcher names none, flume fetches for itself, whatever the place's merge queue names. The engine no longer reads the place's binding to decide it.
- **The guard refuses wherever the host runs sluice.** In a place's own session, the PreToolUse hook refuses `git fetch`, `git pull`, `git ls-remote` and `git remote update` wherever the host's fetcher is sluice, a place whose binding names no merge queue among them. It lets the call go wherever the host's fetcher is flume's own git fetcher, a place whose merge queue is sluice among them. The refusal's words say that the host's fetcher alone calls the remote, and name the refresh and each copy's age.
- **The merge queue's refresh is only the command a refusal quotes.** The merge queue seam's `refresh` no longer says whether flume fetches for itself.
- **The words a reader is given.** The Claude Code guide and the configuration reference say that the guard reads `[host] fetcher`.
- **Comments cite the claim that stands.** Each comment that cites the withdrawn `flume-reads-each-acts-base-through-the-fetcher-its-host-names` cites `flume-reads-whether-a-host-runs-sluice-from-one-fact`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-profile`: the guard refuses a call to a remote where the host's fetcher is sluice, and lets it go where flume fetches for itself, whatever the place's merge queue names. The refusal names the merge queue's refresh and copies where the place's merge queue gives them, else the host's fetcher's.
- `seam-contracts`: the fetcher seam gives `refresh`, formed with no ask and no act. The merge queue seam's `refresh` is the command a refusal quotes, and no longer says whether flume fetches for itself.
- `fetcher-profile`: the sluice fetcher names `sluice refresh`, and the git fetcher names none, each bound from `[host] fetcher` as every command's core binds it.

## Impact

- `crates/flume-seams/src/fetcher.rs`: `Fetcher::refresh`, a required part.
- `crates/flume-seams/src/merge_queue.rs`: the comment of `MergeQueue::refresh`.
- `crates/flume/src/profiles/fetcher/sluice/mod.rs` and `crates/flume/src/profiles/merge_queue/sluice/mod.rs`: `sluice refresh` formed in one place and given by both profiles.
- `crates/flume/src/profiles/fetcher/git/mod.rs`: the git fetcher names no refresh.
- `crates/flume-fakes/src/fetcher.rs`: the fake's refresh and its setting.
- `crates/flume-core/src/refresh.rs`: the engine's answer reads the host's fetcher.
- `crates/flume/src/profiles/agent/claude/hook.rs`: the refusal's words.
- `crates/flume/src/profiles.rs`, `crates/flume/tests/profiles/hooks.rs`, `crates/flume-fakes/tests/fakes.rs`: the tests.
- `site/src/content/docs/guides/claude-code.mdx`, `site/src/content/docs/reference/configuration.md`: the words a reader is given.
- The comments and `devenv.nix` that cite the withdrawn claim.
- No JSON form, no store schema, no configuration key and no command changes. `[host] fetcher` keeps its words and its default, `git`.
