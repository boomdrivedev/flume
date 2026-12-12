# Verify

The change holds. The gate's checks pass, every task is done, the change
validates strictly, and the work meets each requirement and scenario of
its four delta specs. It is ready to archive.

## The checks

`sluice exec bolt/flume-launches-where-the-copy-names-no-default-branch`
ran once at `7eb92d0` with no command after it. The base stands at
`3c43579`, which is an ancestor of `7eb92d0`. sluice ran the checks for
what the worktree changed since `3c43579`. 14 tasks ran and 14 passed, 9
of them replayed from sluice's cache. sluice recorded 5 results under
their keys for `7eb92d0`. The run exited with 0.

- Format: `conformance`, `core`, `fakes`, `seams` (replayed), `flume` and
  `root` (run).
- Lint: `conformance`, `core`, `fakes`, `seams` (replayed) and `flume`
  (run).
- `nix:typecheck` (run): "every case holds".
- `conformance:calls` (replayed): `reads_under_load_call_no_remote` runs
  every scenario of `engine::calls::scenarios()`. "a fix launched where
  the copy names no default branch" is one of them.
- `flume:calls` (run): 3 tests passed.
  - `a_launchs_record_of_the_default_branch_calls_once`
  - `a_bolt_the_copy_lacks_is_unlanded_with_no_call`
  - `reads_of_status_settles_wakes_and_offers_call_no_remote`

The gate runs no test outside the two counts of calls. The unit test
`the_record_of_the_default_branch_is_a_call_to_a_remote`, the engine's
default-branch scenarios, the history scenarios and the commands test are
in the fast layer. Each task names its own check, and the apply stage ran
them. This report checks them against the specs by reading them.

## OpenSpec

- `openspec instructions apply --change a-launch-never-fails-only-because-the-copy-names-no-default-branch --json`
  gives `state: all_done`. All ten tasks, 1.1 to 5.1, are `done: true`.
  2.4 takes in the base's child call and the family's limit.
- `openspec validate a-launch-never-fails-only-because-the-copy-names-no-default-branch --strict`
  says: "Change 'a-launch-never-fails-only-because-the-copy-names-no-default-branch' is valid".

## The specs against the work

### history-and-host

- **The default branch read through git** (modified). `Git::default_branch`
  in `crates/flume/src/git.rs` reads `origin/HEAD` from the copy alone.
  Where the ref is unset, its words name `refs/remotes/origin/HEAD` and
  the command `git -C <common git directory> remote set-head origin
  <branch>`, which `Git::set_head` gives. Where the repository has no
  `origin`, it reads the common git directory's `HEAD` and refuses a
  branch that holds no commit.
  - "The default branch is the remote's": `the_default_branch_is_the_remotes`
    in `crates/flume/tests/host.rs` points `origin` at a path that does not
    exist. The first read gives none, with words that name the ref and
    `remote set-head origin`, and `origin/HEAD` stays unset. The next
    three reads give `main`, then none naming `master`, which holds no
    commit, then `main`.
- **A launch's fetch records the default branch through git** (added).
  `Git::record_default_branch` runs one `git -c
  remote.origin.followRemoteHEAD=create -c
  remote.origin.fetch=+refs/heads/*:refs/remotes/origin/* fetch --quiet
  origin`. Then it reads `origin/HEAD`. It is refused with git's words, or
  with words that say the fetch set no `origin/HEAD`. Each refusal names
  the command. `GitHistory::record_default_branch` runs it in the common
  git directory.
  - "A repository made by git init and a push" and "Origin out of reach":
    `a_launchs_record_of_the_default_branch_calls_once` in
    `crates/flume/tests/profiles/calls/main.rs` passed in `flume:calls`.
    It counts one `upload-pack` for the record, and `origin/HEAD` then
    names `origin/main`. It counts none for 100 reads of the default
    branch and the binding, which reads at `origin/main`. With `origin` out
    of reach, the record is refused with `fatal` and `git -C <common>
    remote set-head origin <branch>`, and `origin/HEAD` stays unset.
- **The record's fetch stops at the family's limit** (added). The record's
  fetch runs through `Git::reach` as `git fetch` of `origin`, so it runs
  through the child call with weir-bounded's `TRY_FOR`. Where the limit
  stops it, the refusal gives weir-bounded's words and the command.
  - "The record's limit": the unit test
    `the_record_of_the_default_branch_is_a_call_to_a_remote` deletes
    `origin/HEAD` in a clone and records the default branch through a
    child call that records each call. It checks that the record gives
    `main`, that exactly one call is a `git fetch` with the limit
    `TRY_FOR`, and that every other call has no limit.

### launching

- **A launch records the default branch its copy lacks** (added).
  `Engine::launch_default_branch` in `crates/flume-core/src/launch.rs`
  gives `History::default_branch` where it gives a branch, and
  `History::record_default_branch` where it gives words. `resolve_launch`
  calls it before `read_binding` and refuses the launch as
  `Lack::Repository`. `offer_resolves` runs `resolve_launch`, so a host's
  decision of an offer records the default branch where the copy lacks
  it (design decision 6). `offered_launch`, the role's base in `wake.rs`
  and `checkouts_of` in `standing_role.rs` call `launch_default_branch`.
  `refused_take` keeps `default_branch`. The five scenarios are in
  `crates/flume-conformance/src/engine/default_branch.rs`. They run alone
  in `a_launch_records_the_default_branch_its_copy_lacks`, and `suite.rs`
  cites them.
  - "A copy that names no default branch": the first launch makes one
    record, which the log holds before `origin_branch`. The place is cut
    at origin's `main`, with `BaseFrom::Origin`. The second launch makes
    no record. The history then gives `main` with no record.
  - "Origin out of reach": the launch is refused with git's words and
    `remote set-head origin`. It makes one record, reads no binding and
    makes nothing.
  - "An offer naming no base": `launched_from` makes the host's decision
    and then its take. The place is cut at `main`, with one record across
    the decision and the take.
  - "A role naming no base" and "A standing role's checkout": the run is
    cut at `main`, and the checkout is at `main`. Each makes one record.

### command-line

- **A launch naming no base is cut from the default branch** (modified).
  `commands::place::default_base` reads `GitHistory::default_branch`
  through the command's `ChildCall`. Where it gives words, it calls
  `record_default_branch`. Its refusal gives git's words and the command.
  `a_launch_naming_no_base_records_the_default_branch` in
  `crates/flume/tests/commands.rs` holds the three scenarios:
  - "A bare repository's HEAD on a branch never made": two launches, each
    based on `main` and cut from origin's `main`.
  - "A repository made by git init and a push": the place is based on
    `main` and cut from the remote's `main`, and `origin/HEAD` names
    `refs/remotes/origin/main`.
  - "A default branch that cannot be recorded": the launch exits 1 naming
    `fatal` and `git -C <git directory> remote set-head origin <branch>`.
    `origin/HEAD` stays unset and nothing is made.

### seam-contracts

- **Git's history records the default branch for a launch alone** (added).
  `History::record_default_branch` in `crates/flume-seams/src/history.rs`
  is documented as a call that only a launch, or a host's decision of an
  offer to launch, makes. `FakeHistory` logs `record_default_branch
  <repository>`. `remote_calls` in
  `crates/flume-conformance/src/engine/calls.rs` counts those lines.
  - "The history's record": the history scenario
    `the_default_branch_recorded` in
    `crates/flume-conformance/src/seams/history.rs` runs against the fake
    harness and against git. Over git, `default_unrecorded` deletes
    `origin/HEAD`.
  - "The calls of a launch over a copy with no default branch": the
    `calls` scenario passed in `conformance:calls`. The first launch makes
    one record. The 100 rounds of a settle and a status make no call to a
    remote, and the second launch makes no record.

## Warnings

- **The site page says that a wake never records the default branch.**
  `site/src/content/docs/reference/configuration.md` says "status, a
  settle and a wake never record it". A wake that launches a role's run,
  or a standing role's checkout, does record it with one call, as
  `launching` requires. A host's decision of an offer records it too, and
  the page does not say so. Task 5.1 asks for neither, and no requirement
  covers the page. A later edit can say "a wake that launches nothing"
  and name the decision of an offer beside the launch.
