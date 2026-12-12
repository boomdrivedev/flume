# Verify

The verify stage of `flumes-git-calls-go-through-the-child-call`, on `change/flumes-git-calls-go-through-the-child-call` at `e1e9dbe`, cut from `bolt/flume-launches-where-the-copy-names-no-default-branch`.

Outcome: the checks pass, every task is done, the change is valid, and the work meets each requirement and scenario of its specs. The change is archived.

## The checks

`sluice exec bolt/flume-launches-where-the-copy-names-no-default-branch`, run once, with no command after it, exited 0: `passed: 5 tasks`, recorded under their keys for `e1e9dbe`.

| task | outcome |
|---|---|
| `flume:format` | passed |
| `flume:lint` | passed |
| `root:format` | passed, 598 files, 0 changed |
| `nix:typecheck` | passed, every case holds |
| `flume:calls` | passed, 2 tests, `reads_of_status_settles_and_wakes_call_no_remote` and `a_bolt_the_copy_lacks_is_unlanded_with_no_call` |

sluice ran the checks for what the branch touched since `a6f7a9e`, with the base now at `468a9b1`. Before it ran them, sluice said the branch would conflict with the base in `crates/flume/src/host/history.rs`, `crates/flume/src/profiles/merge_queue/sluice/mod.rs`, `crates/flume/tests/host.rs` and `crates/flume/tests/profiles/calls/main.rs`. The base has moved by the landing of `#91`, which changes those files and `openspec/specs/history-and-host/spec.md`. The conflict is the landing's to settle and fails no check.

## OpenSpec

- `openspec instructions apply --change flumes-git-calls-go-through-the-child-call --json`: `state: all_done`, each of the 5 tasks `done: true`.
- `openspec validate flumes-git-calls-go-through-the-child-call --strict`: `Change 'flumes-git-calls-go-through-the-child-call' is valid`.

## The requirements and their scenarios

The unit tests that the scenarios name, run once with `devenv shell -- cargo test -p flume --lib`, each passed.

### history-and-host

- **Each git call goes through the child call.** `Git` in `crates/flume/src/git.rs` holds a `ChildCall`, `Arc<dyn Run>`, and runs each call as `Call::new("git", …)` through it, reading exit, output and errors from `Ended`. No code outside the tests starts git with std's `Command`. Scenario "A git call's group and record": `git::tests::a_git_call_runs_in_its_own_group_with_its_record` passed.
- **A call to a remote stops at the family's limit.** `fetch_branch` and `remote_holds` go through `reach`, which gives the call `remote_for`, `TRY_FOR` unless a unit test of `git.rs` sets it. A call stopped at its limit is refused with `weir_bounded::stopped`, its output never read. Every other call goes through `output` with no limit. Scenario "The limit of each call": `git::tests::only_a_call_to_a_remote_has_a_limit` passed. Scenario "A remote that does not answer": `git::tests::a_fetch_past_its_limit_is_ended_whole` passed.

### command-line

- **flume host owns the children of its cores.** `resident::host` owns `Children::own(&state, &tasks, BLOCKING)` through `resident::children` after its lock and its `Tasks`, before `serves`. It binds the build over a child call to those children, and stops the tasks where the children cannot be owned. Scenario "flume host's git": `resident::tests::flume_hosts_cores_run_git_through_its_children` passed, its read run through `resident::core`. Scenario "A leftover group": `resident::tests::flume_host_ends_a_leftover_group_when_it_starts` passed.
- **Every other command runs its git through a child call of its own.** `main` gives `run_built` the build over a child call. `run_built` binds it to `OwnCalls`, a `Direct` from `profiles::direct`, which makes the state folder where it does not stand and is made once, at the first ask. A hook takes the same path as each command. `flume mcp` carries the same child call to each act through `run_with`. Scenario "A command's git": `commands::tests::a_commands_core_runs_git_through_its_child_call` passed.

The scenarios "A command's git" and "flume host's git" read the branch through a `GitHistory` over the child call that the core's build was given, which is the child call that `core_over` gives the core's own `GitHistory`.

## Claims

The design's decision is in Boom as `flumes-git-calls-go-through-weir-residents-child-call@57cb10d7a357`, for flume.
