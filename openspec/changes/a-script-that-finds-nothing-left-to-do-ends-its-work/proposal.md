# Proposal

## Why

A script can find that there is nothing left to do: the pin it moves already holds the newest version. Today flume reads that as a failure, so an agent starts or the place waits on its caller, though the work is complete. `a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict` and `no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version` say that such a bump ends with nothing to submit and that no agent runs.

## What Changes

- **A kind can name the exit that says so.** A command stage's `params` may give `nothing_exit`, an exit code from 3 to 123.
- **The work ends by itself.** Where the command exits with that code and the place's branch holds no commit of its own, the place's work is done, also for a kind that lands. Nothing is submitted, no agent runs, and flume tidies the place.
- **Whoever launched it reads why.** The run's end reads `finished`, and its words say that nothing was left to do. It reaches the place's recipients by a notice, a wait or the inbox, as any stage's end does.
- **Work that holds a change is never ended this way.** There the exit is a failure, which the kind takes on or the place's caller answers, as today.
- Every other exit, and every kind that names no `nothing_exit`, works as it does today.

## Capabilities

### New Capabilities

### Modified Capabilities

- `command-stages`: the parameter `nothing_exit`, what flume refuses of it, the end of the work where nothing was left to do, and the work that never ends so.
- `kinds-profile`: `nothing_exit` read from a command stage's `params`.
- `seam-contracts`: the type of a stage's parameters holds the exit.

## Impact

- `crates/flume-seams/src/kinds.rs`: one optional field of a state's parameters.
- `crates/flume/src/profiles/kinds/weir/mod.rs`: the profile reads it.
- `crates/flume-core/src/launch.rs`, `command.rs` and `ends.rs`: the refusals, the end of the run and of the work, and the words of a notice.
- `crates/flume-conformance`: the scenarios.
- `site/src/content/docs/guides/kinds.mdx`, `guides/callers-and-holds.md` and `reference/state.md`.
- No event, store version, terminal or merge queue profile changes. headwater's bump kind, which will name the exit, changes in headwater.
