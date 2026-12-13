# Design

## Context

flume runs git in one place: `Git` in `crates/flume/src/git.rs` builds a std `Command` and waits on it with `output()`. Every reader of a repository goes through `Git::at(repository)`: git's history (`crates/flume/src/host/history.rs`), the place profile `git_worktree`, the merge queue profile `sluice` and its subscription, the change profile `openspec`, the kinds profile `weir`, and the command's own reads in `crates/flume/src/commands/place.rs`. Two of its calls reach a remote: `fetch_branch`, a `git fetch` of one branch, and `remote_holds`, a `git ls-remote --exit-code`. Since `sluice-host-alone-fetches-and-only-when-an-act-asks`, only an act reaches them: a launch's base and a submit of a base place.

Two kinds of flume process run git. `flume host` runs each core call on its runtime's blocking pool, bounded by `BLOCKING`, 512 threads, and builds a fresh core for each settle and each read (`a-residents-core-stays-synchronous-behind-a-tokio-edge`). Every other process, a command, a hook and `flume mcp`, builds its core through the binary's `Build` and runs with no runtime of its own.

weir-resident gives the child call at flume's pinned weir revision, `47487cc`. `Call` holds a command, a word for the child, and an optional limit and grace. The seam `Run` runs a call to its end, synchronously, and gives weir-bounded's `Ended`. `Children` is the form on a resident's edge: it owns a state folder's `children/`, sweeps it once, and holds a `Semaphore` of the resident's bound. `Direct` is the form of a process with no runtime, with the same group and the same record. The kit gives a scripted `Run` and a resident's children for a unit test. sluice already runs its git this way: `sluice host` gives its core `Children` bounded by its blocking pool, 256, and its calls to a remote take `TRY_FOR`.

## Goals / Non-Goals

**Goals:**

- Each git process that flume starts runs through weir-resident's child call.
- A call to a remote ends at the family's limit, its whole group with it.
- flume host owns the children of its cores, and every other process owns its own.

**Non-Goals:**

- The other programs that flume starts keep their own start: a readiness step's shell, `tar` and `openspec` in the change profile, the hold's command, a terminal's and a window's programs, and `hostname`. `each-process-a-tool-starts-goes-through-weir-residents-child-call` asks for them too. The brief names git's calls alone, and each of those programs has its own wait and its own owner today.
- Which acts fetch stays as `sluice-host-alone-fetches-and-only-when-an-act-asks` has it. This change adds no fetch and takes none away.
- No halt: flume ends no try early. The limit, or the owner's end, ends a call.

## Decisions

1. **`Git` runs each call through `Run`.** `Git` holds the child call, `Arc<dyn Run>`, beside where it runs git, and `Git::at` takes it. Each call is `Call::new("git", command)`, with the same `-C` or `--git-dir`, the same arguments and `GIT_TERMINAL_PROMPT=0`. The child call closes its input. Its output and its errors are read from `Ended` once its group has ended. An `Ended` with no status says that git ran no process, with words naming the call. `holds`, `answer`, `bytes` and `text` keep their meaning over the exit that `Ended` gives. A reader that needs only where git runs, as the subscription's folder, reads it with no child call: the search of the folder in `Git::at` is a function of its own.
   - Not taken: weir-bounded's `output` around std's `Command`. It gives a group and a limit, but no record and no owner, so no sweep finds a group that its process left.
   - Not taken: sluice's `AsStd`, a child call with no record, which sluice keeps for a pool's job with no state folder. Every flume process has flume's state folder.
2. **A call to a remote takes `TRY_FOR`.** `fetch_branch` and `remote_holds` give their call weir-bounded's `TRY_FOR`, 30 seconds. Past it, the child call ends the whole group, its grace first, and `Ended` says `Stopped::AtLimit`. The read is then refused with weir-bounded's words, `stopped("git fetch", remote, limit)` and `stopped("git ls-remote", remote, limit)`, and a stopped call's output is never read as its answer. `origin_branch` reads a stopped `ls-remote` as refused, as it reads any other failure. A git call that reaches no remote takes no limit, as weir-resident's run of a call with no limit of its own. The unit tests of `git.rs` alone give a shorter limit, through a field that no other code sets.
   - Not taken: a limit of flume's own, or one that a setting changes. weir-bounded holds the family's one limit (`weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`), and sluice's calls take it.
   - Not taken: a try again within the call. A stopped fetch is a refused read, and the act refuses with its words, as it refuses any failed fetch.
3. **flume host owns `Children` before it serves.** `resident::host` owns `Children::own(&state, &tasks, BLOCKING)` on its runtime, after its lock and its `Tasks`, before `serves`. The sweep ends each leftover group of an owner that ended (`a-resident-ends-its-leftover-worker-groups-when-it-starts`). `tasks.stop()` ends each child with its grace (`workers-end-with-their-owner`, `nothing-detached`). Each core that flume host builds runs its git through these children. Every such call runs inside a core call on the blocking pool, where the synchronous `Run` of `Children` waits for the owner task. No git call runs on the runtime's own threads.
4. **The bound is the blocking pool's.** flume host's children are bounded by `BLOCKING`, as sluice host bounds its children by its pool's `BLOCKING_THREADS`. Each git call holds its core call's thread for the whole call, so the pool already bounds the children. A lower bound only holds threads that wait for a place. This departs from `workers-within-their-tools-limit` and `one-worker-limit-per-tool`, which have the host's settings give each tool's limit: no setting of the host gives flume's. sluice departs from them in the same way for its git and credential calls.
   - Not taken: a new setting of the host for flume's children. No host needs a bound below the pool's, and the setting adds a key, its module option and its spec.
5. **Every other process owns a `Direct`.** A command makes flume's state folder where it does not stand, and builds its core over `Direct::new(&state)`, once, at its first build. Each record names the command's process, in the same `children/` that flume host sweeps. Where the `Direct` cannot be made, the build is refused with words naming the folder. A hook and `flume mcp` build their core the same way.
6. **The child call is carried, never kept in a static.** The binary's entry takes a build over a child call, and `main` gives it the profiles' core over the child call that it is given. `commands::run_in` binds that build to the command's `Direct` for every command but `flume host`. `resident::host` binds it to its `Children`, into the `Build` that its tasks share. So the resident's tasks and their tests keep a `Build` with no argument. `BuiltIn` holds the child call and gives it to each profile that runs git: `git_worktree`, `sluice`, `openspec` and `weir`. `core_over` takes it from the `BuiltIn`, and `core_with` takes it beside its resolver for `GitHistory`. A test gives a `Direct` on its scratch state folder, the kit's children or the kit's scripted `Run`.
   - Not taken: a process-wide static that flume host sets to its `Children`. A stand-in build of a test then reads another test's child call, and the seam stays hidden from the code that runs git.
7. **The tests hold a remote that waits on the test.** A test's remote names an `upload-pack` of its own in `remote.origin.uploadpack`, as the `calls` test does. The script waits for a file that the test writes, or sleeps 600 seconds for the limit's test. A test asserts what ended and what is left, never a bound on real time (`a-gate-test-asserts-no-real-time-bound`). Each test ends what it started (`a-leaked-child-fails-its-test`). The count of the gate, `flume:calls`, builds its `Git` and its profiles over a child call too, and still counts 0 calls.

## Claims this design relies on

- `each-process-a-tool-starts-goes-through-weir-residents-child-call`, `each-worker-starts-through-process-wrap`, `workers-end-with-their-owner`, `nothing-detached` and `a-resident-ends-its-leftover-worker-groups-when-it-starts`: the child call, its group, its record and its sweep.
- `weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`: the limit and the words of a stopped call.
- `sluice-host-alone-fetches-and-only-when-an-act-asks` and `a-host-fetches-only-for-an-act-even-under-load`: which acts fetch, and the count that the gate runs.
- `a-residents-core-stays-synchronous-behind-a-tokio-edge` and `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`: the core on the blocking pool, and the runtime that `flume host` builds.
- `each-command-of-flume-asks-flume-host` and `flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue`: a command builds its core in its own process, and flume host is the one process that outlives a command.
- `code-outside-a-profile-names-no-tool`: git and weir-resident are named only in the `flume` crate's `git.rs`, `profiles.rs`, `resident.rs` and the commands, never in `flume-core`. git is no tool that a profile chooses.
- `weir-residents-kit-makes-a-unit-test-the-easy-test`, `a-leaked-child-fails-its-test` and `a-gate-test-asserts-no-real-time-bound`: the tests.
- Departs from `workers-within-their-tools-limit` and `one-worker-limit-per-tool`, as decision 4 says.

The decision of this design is proposed to Boom as `flumes-git-calls-go-through-weir-residents-child-call`, for flume.

## Risks / Trade-offs

- [A command ends while its git runs] Its git runs in a group of its own, so a SIGINT from the terminal reaches flume and not git, and a SIGKILL of flume runs no drop. The group runs on until it ends by itself, and a call to a remote loses its limit with the thread that held it. → The record names the group, and flume host's sweep ends it at its next start. weir-resident's decision accepts this.
- [A record for each git call] Each call writes and removes one file in `children/`, and a read of status runs many git calls. → The file is a few bytes, written between the fork and the exec, and a call to git costs more.
- [A git call on flume host's runtime threads] The synchronous `Run` of `Children` waits on a channel and blocks the thread that calls it. → Every git call of flume host runs in a core call, and the unit test of flume host's git runs through `resident::core`.
- [A slow fetch at a launch] A fetch of a large branch over a slow link can pass 30 seconds and be stopped. → The refusal names the call, the remote and the limit. On a host with sluice, sluice host is the fetcher, and its fetch takes the same limit.

## Migration Plan

Nothing moves. flume host's first start under this change makes `children/` in flume's state folder, and the sweep finds it empty. A revert of the change leaves the folder, which nothing else reads.
