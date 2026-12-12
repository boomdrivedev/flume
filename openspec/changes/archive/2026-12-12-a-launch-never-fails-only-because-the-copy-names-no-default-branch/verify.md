# Verify

The change holds: the gate's checks pass, every task is done, the change
validates strictly, and the work meets each requirement and scenario of
its four delta specs. It is ready to archive.

## The checks

`sluice exec bolt/flume-launches-where-the-copy-names-no-default-branch`,
run once at `ed31e51e2` with no command after it: 14 tasks, 14 passed,
recorded under their keys for `ed31e51`. Among them are each touched
crate's format and lint, `conformance:calls`, which runs every scenario
of `engine::calls::scenarios()` and so the new "a fix launched where the
copy names no default branch" scenario, and `flume:calls`, whose three
tests pass, `a_launchs_record_of_the_default_branch_calls_once` among
them.

## OpenSpec

- `openspec instructions apply --change a-launch-never-fails-only-because-the-copy-names-no-default-branch --json`:
  `state: all_done`, the eight tasks 1.1 to 5.1 each `done: true`.
- `openspec validate a-launch-never-fails-only-because-the-copy-names-no-default-branch --strict`:
  the change is valid. The two MODIFIED requirements name headers that
  `openspec/specs/history-and-host/spec.md` (line 25) and
  `openspec/specs/command-line/spec.md` (line 83) hold.

## The specs against the work

### history-and-host

- **The default branch read through git** (modified). `Git::default_branch`
  in `crates/flume/src/git.rs` reads `origin/HEAD` from the copy alone. Its
  words where the ref is unset name `git -C <common git directory> remote
  set-head origin <branch>` through `Git::set_head`. "The default branch is
  the remote's": `the_default_branch_is_the_remotes` in
  `crates/flume/tests/host.rs` checks the first read's words for `remote
  set-head origin`, with `origin/HEAD` left unset.
- **A launch's fetch records the default branch through git** (added).
  `Git::record_default_branch` runs one `git -c
  remote.origin.followRemoteHEAD=create -c
  remote.origin.fetch=+refs/heads/*:refs/remotes/origin/* fetch --quiet
  origin`, then reads `origin/HEAD`. It is refused with git's words, or
  saying that the fetch set no `origin/HEAD`, and each refusal names the
  command. `GitHistory::record_default_branch` runs it in the common git
  directory. "A repository made by git init and a push" and "Origin out of
  reach": `a_launchs_record_of_the_default_branch_calls_once` in
  `crates/flume/tests/profiles/calls/main.rs` counts one `upload-pack`
  for the record, `origin/HEAD` then naming `refs/remotes/origin/main`,
  and none for 100 reads of the default branch and the binding. The
  binding is read at `origin/main`. With `origin` out of reach the record
  is refused, giving git's `fatal` words and `git -C <common> remote
  set-head origin <branch>`, and `origin/HEAD` stays unset.

### launching

- **A launch records the default branch its copy lacks** (added).
  `Engine::launch_default_branch` in `crates/flume-core/src/launch.rs`
  gives `History::default_branch` where it gives one, and otherwise
  `History::record_default_branch`. `resolve_launch` calls it before
  `read_binding` and refuses the launch as `Lack::Repository`. `offered_launch`,
  the role's base in `wake.rs` and `checkouts_of` in `standing_role.rs`
  call it. `refused_take` in `offers.rs` keeps `default_branch`, as design
  decision 4 says. The five scenarios are in
  `crates/flume-conformance/src/engine/default_branch.rs`. They run alone
  in `a_launch_records_the_default_branch_its_copy_lacks` and are cited in
  `suite.rs`:
  - "A copy that names no default branch": one record, logged before
    `origin_branch`; the place cut at origin's `main`, `BaseFrom::Origin`;
    no record by the second launch; and the history then gives `main` with
    no record.
  - "Origin out of reach": refused with git's words and `remote set-head
    origin`, with no `read_binding` and nothing made.
  - "An offer naming no base", "A role naming no base" and "A standing
    role's checkout": each is cut at, or checked out at, `main`, with one
    record.

### command-line

- **A launch naming no base is cut from the default branch** (modified).
  `commands::place::default_base` reads `GitHistory.default_branch`, and
  where it gives none, `record_default_branch`. In
  `crates/flume/tests/commands.rs`, `a_launch_naming_no_base_records_the_default_branch`
  checks three scenarios. "A bare repository's HEAD on a branch never
  made": two launches, each based on `main` and cut from origin's `main`.
  "A repository made by git init and a push": base `main`, cut from the
  remote's `main`, with `origin/HEAD` then `refs/remotes/origin/main`. "A
  default branch that cannot be recorded": exit 1 with git's words and
  `git -C <.git> remote set-head origin <branch>`, `origin/HEAD` unset and
  nothing made.

### seam-contracts

- **Git's history records the default branch for a launch alone** (added).
  `History::record_default_branch` is in `crates/flume-seams/src/history.rs`.
  `FakeHistory` logs `record_default_branch <repository>`, and
  `remote_calls` in `crates/flume-conformance/src/engine/calls.rs` counts
  those lines.
  - "The history's record": the history scenario
    `the_default_branch_recorded` runs against the fake harness and against
    git (`default_unrecorded` deletes `origin/HEAD`). The read before the
    record gives none. The record and the read after it give the default
    branch the harness made. The record with `origin` gone is refused
    naming `remote set-head origin`, and the read after it gives none.
  - "The calls of a launch over a copy with no default branch": the
    `calls` scenario counts one record at the first launch. It counts no
    call to a remote over 100 rounds, six seconds apart, of a settle and a
    status of every place. The second launch makes no record.

## Warning

`site/src/content/docs/reference/configuration.md` says that "status, a
settle and a wake never record it". On that page, "a wake" is a role's
wake. Under `launching`'s "A role naming no base" and "A standing role's
checkout", a role's wake whose copy names no default branch records it
with one call. The sentence repeats the proposal's own words ("Status,
the binding's read, a settle and a wake read `origin/HEAD` from the
copy"). Design decision 4 and its Non-Goals limit it to wakes that launch
nothing. No spec requirement or task is broken by this. A later edit of
the page can say "a wake that launches nothing".
