# Proposal

## Why

flume starts each git process through std's `Command` in `crates/flume/src/git.rs`. The process runs in the group of the flume process that starts it, has no record, counts against no bound, and waits on the remote with no limit. A `git fetch` or a `git ls-remote` whose remote never answers holds its core call, and with it a thread of flume host's blocking pool, for as long as the remote is silent. `each-process-a-tool-starts-goes-through-weir-residents-child-call` binds flume: each process that a tool starts goes through weir-resident's one child call, in a group of its own that ends with its owner (`workers-end-with-their-owner`). sluice and the runner already run their git through it. flume's acts still fetch a branch where `sluice-host-alone-fetches-and-only-when-an-act-asks` lets them, so each of those calls needs the limit that ends its group.

## What Changes

- **Every git call goes through the child call.** `Git` in `crates/flume/src/git.rs` runs each git process through weir-resident's seam `Run`. Each process runs in a process group of its own, with its record `children/<pid>` in flume's state folder, and is ended whole with its owner.
- **A call to a remote has a limit.** `git fetch` and `git ls-remote` take weir-bounded's `TRY_FOR`, the family's limit for a try of a call to a remote. Past it, the call's group is ended, and the read is refused with words that name the call, the remote and the limit. A git call that reaches no remote takes no limit.
- **flume host owns its children.** Before it serves, `flume host` owns weir-resident's `Children` on flume's state folder. The sweep ends each leftover group of an owner that ended. At most `BLOCKING` children run at one time, the bound of its blocking pool. Each core that flume host builds runs its git through those children.
- **Every other flume process runs git through a `Direct`.** A command, a hook and `flume mcp` build their core over weir-resident's `Direct` on flume's state folder. The command makes the folder where it does not stand.
- **The child call is carried to each core.** The binary's build of a core takes the child call of its process. The resolver over the profiles built in gives it to each profile that runs git and to git's history. No static holds it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `history-and-host`: each git call through the child call, and the family's limit on a call to a remote.
- `command-line`: flume host owns the children of its cores, and every other command runs its git through a child call of its own.

## Impact

- `crates/flume/src/git.rs`: `Git` over a child call, each call through `Run`, and the limit on `fetch_branch` and `remote_holds`.
- `crates/flume/src/profiles.rs`: `BuiltIn`, `core`, `core_over`, `core_with` and `core_built` carry the child call. `GitHistory` holds it.
- `crates/flume/src/host/history.rs`, `crates/flume/src/profiles/place/git_worktree/mod.rs`, `crates/flume/src/profiles/merge_queue/sluice/mod.rs`, `crates/flume/src/profiles/merge_queue/sluice/subscription.rs`, `crates/flume/src/profiles/change/openspec/mod.rs`, `crates/flume/src/profiles/kinds/weir/mod.rs` and `crates/flume/src/commands/place.rs`: each `Git` built over the child call that its profile or command holds.
- `crates/flume/src/commands/mod.rs` and `crates/flume/src/main.rs`: the build over a child call, a `Direct` for each command and flume host's `Children` for `flume host`.
- `crates/flume/src/resident.rs`: `host` owns `Children` before it serves, and builds its cores over them.
- The tests that build a core or a `Git`: `crates/flume/tests/` and the unit tests of the files above, `crates/flume/tests/profiles/calls/main.rs` among them.
- No dependency is added: `weir-resident` and `weir-bounded` are already dependencies of the `flume` crate. No store schema, setting or JSON field changes.
