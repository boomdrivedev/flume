# Verify

The verify stage of `flumes-git-calls-go-through-the-child-call`, on `change/flumes-git-calls-go-through-the-child-call` at `69df536`, cut from `bolt/flume-launches-where-the-copy-names-no-default-branch`, whose head `468a9b1` the branch has merged.

Outcome: the checks pass, every task is done, the change is valid, and the work meets each requirement and scenario of its specs. The change is archived.

## The checks

`sluice exec bolt/flume-launches-where-the-copy-names-no-default-branch`, run once, with no command after it, exited 0: `passed: 5 tasks`, `recorded 5 results under their keys for 69df536`.

| task | outcome |
|---|---|
| `flume:format` | passed |
| `flume:lint` | passed |
| `root:format` | passed, 599 files, 0 changed |
| `nix:typecheck` | passed, every case holds |
| `flume:calls` | passed, 2 tests, `a_bolt_the_copy_lacks_is_unlanded_with_no_call` and `reads_of_status_settles_wakes_and_offers_call_no_remote` |

sluice replayed `flume:calls` with no result it had recorded, and ran it again: it passed in 169s.

## OpenSpec

- `openspec instructions apply --change flumes-git-calls-go-through-the-child-call --json`: `state: all_done`, each of the 6 tasks `done: true`.
- `openspec validate flumes-git-calls-go-through-the-child-call --strict`: `Change 'flumes-git-calls-go-through-the-child-call' is valid`.

## The requirements and their scenarios

The unit tests that the scenarios name, run once with `devenv shell -- cargo test -p flume --lib -- git::tests flume_host a_commands_core_runs_git_through_its_child_call`, each passed: 20 passed, 0 failed.

### history-and-host

- **Each git call goes through the child call.** `Git` in `crates/flume/src/git.rs` holds a `ChildCall`, `Arc<dyn Run>`, and runs each call as `Call::new("git", …)` through it, reading exit, output and errors from `Ended`. Outside the tests, no code starts git with std's `Command` except to build that `Call`. Every `Git` outside the tests is built with `Git::at` over the child call that its profile, its command or `GitHistory` holds. Scenario "A git call's group and record": `git::tests::a_git_call_runs_in_its_own_group_with_its_record` passed.
- **A call to a remote stops at the family's limit.** `fetch_branch` and `remote_holds` go through `reach`, which gives the call `remote_for`: `TRY_FOR` unless a unit test of `git.rs` sets it. A call stopped at its limit is refused with `weir_bounded::stopped`, and its output is never read. Every other call goes through `output` with no limit. Scenario "The limit of each call": `git::tests::only_a_call_to_a_remote_has_a_limit` passed. Scenario "A remote that does not answer": `git::tests::a_fetch_past_its_limit_is_ended_whole` passed.

The reads that the base brought at `468a9b1` run their git through the child call. The history's `default_branch` and `origin_branch_held` in `crates/flume/src/host/history.rs` build their `Git` with `GitHistory::git`, over the child call it holds. The sluice profile names a repository's folder with `folder_of`, which reads `git::path` and runs no git. The tests in `crates/flume/tests/host.rs` and the count in `crates/flume/tests/profiles/calls/main.rs` build their `GitHistory` over a `Direct` on their scratch state folder. The count reads `default_branch` and `origin_branch_held` and still counts 0 calls to a remote.

### command-line

- **flume host owns the children of its cores.** `resident::host` owns `Children::own(&state, &tasks, BLOCKING)` through `resident::children` after its lock and its `Tasks` and before `serves`. It binds the build over a child call to those children, and stops the tasks where the children cannot be owned. Scenario "flume host's git": `resident::tests::flume_hosts_cores_run_git_through_its_children` passed, with its read run through `resident::core`. Scenario "A leftover group": `resident::tests::flume_host_ends_a_leftover_group_when_it_starts` passed.
- **Every other command runs its git through a child call of its own.** `main` gives `run_built` the build over a child call. `run_built` binds it to `OwnCalls`, a `Direct` from `profiles::direct`. That `Direct` is made once, at the first ask, and makes the state folder where it does not stand. A hook takes the same path as each command. `flume mcp` carries the same child call to each act through `run_with`. Scenario "A command's git": `commands::tests::a_commands_core_runs_git_through_its_child_call` passed.

The scenarios "A command's git" and "flume host's git" read the branch through a `GitHistory` over the child call that the core's build was given. That is the child call that `core_over` gives the core's own `GitHistory`.

## Claims

The design's decision is in Boom as `flumes-git-calls-go-through-weir-residents-child-call`, for flume.
