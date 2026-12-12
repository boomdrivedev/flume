# Verify

The change holds. The gate's checks pass, every task is done, the change
validates strictly, and the work meets each requirement and scenario of
its four delta specs. It is ready to archive.

## The checks

`sluice exec bolt/flume-launches-where-the-copy-names-no-default-branch`
ran once at `ac6a541f4` with no command after it. It ran the checks for
what the worktree changed since `468a9b1` on the base. The base now stands
at `3c43579`. 14 tasks ran, 14 passed, and sluice recorded them under their
keys for `ac6a541`:

- The format of `conformance`, `core`, `fakes`, `flume`, `seams` and `root`.
- The lint of `conformance`, `core`, `fakes`, `flume` and `seams`.
- `nix:typecheck`.
- `conformance:calls`: `reads_under_load_call_no_remote` passed. It runs
  every scenario of `engine::calls::scenarios()`, which include "a fix
  launched where the copy names no default branch".
- `flume:calls`: 3 tests passed:
  - `a_launchs_record_of_the_default_branch_calls_once`
  - `a_bolt_the_copy_lacks_is_unlanded_with_no_call`
  - `reads_of_status_settles_wakes_and_offers_call_no_remote`

## OpenSpec

- `openspec instructions apply --change a-launch-never-fails-only-because-the-copy-names-no-default-branch --json`
  gives `state: all_done`. Each of the nine tasks, 1.1 to 5.1, is
  `done: true`. Among them is 3.3, which takes in the base's
  `History::default_branch` words and its offer decisions.
- `openspec validate a-launch-never-fails-only-because-the-copy-names-no-default-branch --strict`
  says that the change is valid.

## The specs against the work

### history-and-host

- **The default branch read through git** (modified). `Git::default_branch`
  in `crates/flume/src/git.rs` reads `origin/HEAD` from the copy alone.
  Where the ref is unset, its words name `refs/remotes/origin/HEAD` and
  `git -C <common git directory> remote set-head origin <branch>`, through
  `Git::set_head`. Where the repository has no `origin`, it reads the
  common git directory's `HEAD` and refuses a branch that holds no commit.
  - "The default branch is the remote's":
    `the_default_branch_is_the_remotes` in `crates/flume/tests/host.rs`
    points `origin` at a path that does not exist, so a call would fail.
    The first read gives none, with words naming the ref and `remote
    set-head origin`, and `origin/HEAD` stays unset. With `origin/HEAD` set
    to `origin/main`, the read gives `main`. With `origin` removed, the
    read gives none and says `master, which holds no commit`. With `HEAD`
    naming `main`, the read gives `main`.
- **A launch's fetch records the default branch through git** (added).
  `Git::record_default_branch` runs one `git -c
  remote.origin.followRemoteHEAD=create -c
  remote.origin.fetch=+refs/heads/*:refs/remotes/origin/* fetch --quiet
  origin`, then reads `origin/HEAD`. It is refused with git's words, or
  saying that the fetch set no `origin/HEAD`. Each refusal names the
  command. `GitHistory::record_default_branch` runs it in the common git
  directory.
  - "A repository made by git init and a push" and "Origin out of reach":
    `a_launchs_record_of_the_default_branch_calls_once` in
    `crates/flume/tests/profiles/calls/main.rs` passed in `flume:calls`.
    It counts one `upload-pack` for the record and none for 100 reads of
    the default branch and the binding. With `origin` out of reach, the
    record is refused with git's words and the command, and `origin/HEAD`
    stays unset.

### launching

- **A launch records the default branch its copy lacks** (added).
  `Engine::launch_default_branch` in `crates/flume-core/src/launch.rs`
  gives `History::default_branch` where it gives one. Where it gives
  words, it gives `History::record_default_branch`. `resolve_launch` calls
  it before `read_binding` and refuses the launch as `Lack::Repository`.
  `offer_resolves` runs `resolve_launch` with `Resolving::Offered`, so a
  host's decision of an offer records the default branch where the copy
  lacks it (design decision 6). `offered_launch`, the role's base in
  `wake.rs` and `checkouts_of` in `standing_role.rs` call
  `launch_default_branch`. `refused_take` keeps `default_branch`. The five
  scenarios are in `crates/flume-conformance/src/engine/default_branch.rs`.
  They run alone in `a_launch_records_the_default_branch_its_copy_lacks`
  and `suite.rs` cites them:
  - "A copy that names no default branch": the launch makes one record,
    logged before `origin_branch`. The place is cut at origin's `main`,
    with `BaseFrom::Origin`. The second launch makes no record. The
    history then gives `main` with no record.
  - "Origin out of reach": the launch is refused with git's words and
    `remote set-head origin`. It makes one record, reads no binding and
    makes nothing.
  - "An offer naming no base": `launched_from` makes the host's decision
    and then its take. The place is cut at `main`, with one record over
    the decision and the take together.
  - "A role naming no base" and "A standing role's checkout": each is cut,
    or checked out, at `main`, with one record.

### command-line

- **A launch naming no base is cut from the default branch** (modified).
  `commands::place::default_base` reads `GitHistory.default_branch`. Where
  it gives words, it calls `record_default_branch`, and its refusal names
  git's words and the command.
  `a_launch_naming_no_base_records_the_default_branch` in
  `crates/flume/tests/commands.rs` holds the three scenarios:
  - "A bare repository's HEAD on a branch never made"
  - "A repository made by git init and a push"
  - "A default branch that cannot be recorded"

### seam-contracts

- **Git's history records the default branch for a launch alone** (added).
  `History::record_default_branch` in `crates/flume-seams/src/history.rs`
  is documented as a call that a launch, or a host's decision of an offer
  to launch, alone makes. `FakeHistory` logs `record_default_branch
  <repository>`. `remote_calls` in
  `crates/flume-conformance/src/engine/calls.rs` counts those lines.
  - "The history's record": the history scenario
    `the_default_branch_recorded` in
    `crates/flume-conformance/src/seams/history.rs` runs against the fake
    harness and against git, whose `default_unrecorded` deletes
    `origin/HEAD`.
  - "The calls of a launch over a copy with no default branch": the
    `calls` scenario passed in `conformance:calls`. The first launch makes
    one record. The 100 rounds of a settle and a status make none, and the
    second launch makes none.

## Warnings

- **A conflict with the base's new head.** The base moved from
  `468a9b1` to `3c43579`, which lands
  `flumes-git-calls-go-through-the-child-call`. sluice reports that
  `crates/flume/src/commands/place.rs` would conflict with it. The base
  gives `Git::at` a `ChildCall` and threads one through `commands::place`.
  This branch's `default_base` calls `GitHistory` with no call path, and
  `Git::record_default_branch` runs its fetch through `Git`'s own path.
  When the two branches are merged, the merge must route the record's
  fetch through the command's child call as the base does
  (`each-process-a-tool-starts-goes-through-weir-residents-child-call`).
  The gate's checks ran on this branch as it stands and passed. No
  requirement of this change is broken.
- **The site page leaves out offer decisions.**
  `site/src/content/docs/reference/configuration.md` says that "status, a
  settle and a wake never record it". The page does not say that a host's
  decision of an offer records it too. It also does not say that a wake
  which launches a role's run or a standing role's checkout records it,
  with one call. Task 5.1 asks for neither, and the page does not
  contradict a requirement. A later edit can say "a wake that launches
  nothing", and add the decision of an offer beside the launch.
