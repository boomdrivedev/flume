# Verify: a-launch-takes-up-the-branch-flume-kept-for-its-name

The work on `change/a-launch-takes-up-the-branch-flume-kept-for-its-name`, at `3ca105c27`, holds the change. The gate's checks pass, every task is done, the change is valid under `--strict`, and the code and the test that each scenario names meet each requirement and scenario of the change's specs.

## The checks

`sluice exec bolt/flume-takes-up-a-branch-it-kept` ran once, with no command after it. It ran the checks that the worktree's changes affect since `9a2140f` on `bolt/flume-takes-up-a-branch-it-kept`. **15 tasks passed and none failed.** sluice recorded the 15 results under their keys for `3ca105c`. The tasks were:

- `nix:typecheck` and `root:format`;
- `root:fence`;
- `seams:format`, `seams:lint`, `core:format`, `core:lint`, `fakes:format` and `fakes:lint`;
- `conformance:format` and `conformance:lint`;
- `flume:format` and `flume:lint`;
- `conformance:calls` and `flume:calls`.

`conformance:calls` ran `reads_under_load_call_no_remote`, which passed. `flume:calls` ran its five tests, which passed:

- `the_git_fetchers_launches_within_a_floor_call_once`;
- `a_bolt_the_copy_lacks_is_unlanded_with_no_call`;
- `a_launchs_record_of_the_default_branch_calls_once`;
- `the_sluice_fetcher_calls_no_remote`;
- `reads_of_status_settles_wakes_and_offers_call_no_remote`.

## OpenSpec

- `openspec instructions apply --change a-launch-takes-up-the-branch-flume-kept-for-its-name --json` gives `state: all_done`. All 14 tasks, 1.1 to 7.1, are done.
- `openspec validate a-launch-takes-up-the-branch-flume-kept-for-its-name --strict` gives `Change 'a-launch-takes-up-the-branch-flume-kept-for-its-name' is valid`.

## Requirements and scenarios

### launching

- **A launch is refused whole.** `Engine::resolve_launch` in `crates/flume-core/src/launch.rs` decides a take-up in `kept_branch` after the place's branch and location are given and before the held state is written, so each refusal there makes nothing. `make_resolved` asks the place seam's `take_up` in place of `make` where `Resolution::take_up` is given. A refused take-up goes through `refuse_launch` as a refused make does, and touches neither the branch nor the record.
  - *Two launches of one place at once* is unchanged, and its scenario stays.
  - *Two take-ups of one kept branch at once:* `two_take_ups_at_once` in `crates/flume-conformance/src/engine/kept_branches.rs` runs a second engine's take-up before the first one's next write. It asserts that the second launch is refused naming the place, that one take-up was asked, that the one live place is the fix's, that its worktree stands, and that `fix/one` stands at its head.
- **A launch takes up the branch flume kept for its name.** `kept_branch` reads the branch's head through `History::head` and the record under `HostKey::Kept { repository, branch }`. It answers `TakeUp { head, record }` only where the record names the launch's kind and name and the head named is the branch's head now. Once `take_up` answers `Made`, `make_resolved` removes the record at the version read, before the worktree claim, readiness and the first stage. A removal that moves is logged and refuses nothing, as design decision 3 says.
  - *A kept branch taken up at its head:* `a_kept_branch_taken_up_at_its_head` keeps `fix/one` with a commit its base lacks, then launches the fix naming that head. It asserts the place's branch `fix/one`, one `take_up <repository> fix/one <head> <location>` in the fake place's log, one make (the first fix's alone), the branch at its head, the worktree standing, no record left, and the `code` stage `Begun` after a settle.
  - *A kept branch taken up again:* `a_kept_branch_taken_up_again` takes the branch up, commits on it again, drops and tidies it. It asserts that the tidy keeps the branch and that the record's head is the new commit. A launch naming that new head takes it up, with two take-ups and one make in the log and no record left.
- **A launch over a kept branch names its head or is refused.** Where the record names the launch's kind and name and the launch names no head, or names another head, `kept_branch` refuses with "the branch `<branch>` that flume kept for `<kind>--<name>` stands at `<head>`; a launch takes it up only where it names that head", the words of design decision 3's table.
  - *No head named:* `no_head_named` asserts that the refusal names `fix/one` and its head. `nothing_made` asserts no held state, no worktree, no make beyond the first fix's, no take-up, the branch at its head and the record as it stood.
  - *A head the branch no longer holds:* `a_head_the_branch_no_longer_holds` keeps the branch, commits on it, and names the first commit. It asserts that the refusal names `fix/one` and "stands at" the new head, and `nothing_made` at the new head with the record as it stood.
- **A head no kept branch has refuses the launch.** Where the branch stands with no record for the launch's kind and name, a launch that names a head is refused: "the branch `<branch>` stands, and flume kept it for no place of the `<kind>` `<name>`, so no launch takes it up at `<head>`". One that names no head goes on to `make`, which refuses "the branch … already exists" as before. Where the branch does not stand, a launch that names a head is refused: "no branch `<branch>` stands to take up at `<head>`". A record that the store holds under another document refuses the launch naming the key, and is never read as absent. A standing role's launch that names a head is refused, since its place has no branch.
  - *A branch flume did not keep:* `a_branch_flume_did_not_keep` sets `fix/one` by hand with no record. It asserts that a launch naming its head is refused with "kept it for no place of the fix one" and `nothing_made`, that a launch naming none is refused with "the branch fix/one already exists", and that nothing is held, no worktree stands and the branch stands at its head.
  - *A kept branch of another name:* `a_kept_branch_of_another_name` puts a record of `fix/one` for the chore `one`. It asserts the same refusal and `nothing_made` with the chore's record as it stood.
  - *No branch to take up:* `no_branch_to_take_up` names a head where no `fix/one` stands. It asserts that the refusal names `fix/one` and the head, that no branch is cut, and that no held state, worktree, make or take-up stands.

The scenarios run alone as `a_launch_takes_up_the_branch_flume_kept` in `crates/flume-conformance/tests/engine.rs`. `kept_branches` is declared in `engine/mod.rs` and left out of `suite::every`, as task 3.1 says.

### tidying

- **A branch goes only when its base holds its work.** `Engine::tidy_place` in `crates/flume-core/src/tidy.rs` calls `record_kept` where `remove_branch` answers `Kept { commits }`. `record_kept` reads the head through the history seam and writes `HostDocument::Kept(KeptBranch { kind, name, place, head, kept_at })` by compare-and-set at the version read. Where the write does not land, or the head cannot be read, the tidy logs the store's words and returns with the place's held state kept, for the next settle to keep and record the branch again. The branch is named in `branches_kept` only once the record is written. Where `remove_branch` answers `Removed` or `Gone` for a place whose branch it judged, `forget_kept` removes a record that stands. A base place, whose branch the merge queue closes, and a standing role's place, which has no branch, never reach `Kept` and are not `judged`, so they get no record. The module's doc says so and cites `one-live-place-for-each-repository-kind-and-name` and `a-hosts-own-bookkeeping-stays-apart-from-every-drive`.
  - *A done round that keeps its branch* is unchanged, and its scenario stays.
  - *A kept branch recorded:* `a_kept_branch_recorded` drops and tidies a fix whose branch holds a commit its base lacks. It asserts that the branch is kept and named with that commit, that the record under `(repository, fix/one)` is `KeptBranch { kind: "fix", name: "one", place, head, kept_at: now }`, and that the branch stands.
  - *A removed branch takes its record with it:* `a_removed_branch_takes_its_record_with_it` keeps `fix/one`, removes the branch by hand, launches the fix again (which cuts a new branch), and drops it with its base holding each change of it. It asserts that no branch is kept, that `fix/one` is gone, and that no record stands.

### seam-contracts

- **The store keeps the host's own documents.** `HostKey::Kept { repository, branch }`, written "the kept branch `<branch>` of `<repository>`", and `HostDocument::Kept(KeptBranch)` are in `crates/flume-seams/src/store.rs`. Their docs cite `one-live-place-for-each-repository-kind-and-name` and `a-hosts-own-bookkeeping-stays-apart-from-every-drive`. `the_hosts_own_documents_and_their_keys` in `round_trip.rs` round-trips the key and a record, and asserts the key's words.
  - *A host document written at a moved version* is unchanged, and its scenario stays.
  - *A kept branch's record by its repository and branch:* the store seam's scenario `store: a kept branch's record is read and written by its repository and branch`, citing `102` and `103`, in `crates/flume-conformance/src/seams/store.rs`, writes a record of `fix/one` in two repositories. It reads each back under its own key, removes the first at its version, and asserts that the first reads none and the second reads as written. It runs against the fake store and the state directory profile. The state directory profile keeps each record at `kept/<repository>%3A<branch>.json`, each part escaped by `flat_name`, which escapes every `%`, so the joining `%3A` stands in no escaped part. `a_kept_branchs_record_lies_in_its_own_file` in `crates/flume/tests/profiles/store_state_dir.rs` asserts compare-and-set, a read through another process's store, the two files `%2Fr%2Fone%3Afix%2Fone.json` and `%2Fr%2Ftwo%3Afix%2Fone.json`, and mode 0600 for each.
- **The place seam takes up a kept branch.** `Place::take_up(repository, branch, head, location) -> TakenUp` is in `crates/flume-seams/src/place.rs`, with `TakenUp` as `Made`, `NotAt { head }`, `LocationExists` or `Refused { reason }`. The trait's doc says that take-up is apart from make, makes a worktree only at the head given, and refuses touching neither the branch nor the location, and that make still touches no branch that stands. `the_place_seams_answers` round-trips each `TakenUp`. The fake place in `crates/flume-fakes/src/place.rs` logs `take_up <repository> <branch> <head> <location>` and answers over the fake git.
  - *Take-up over each place profile:* the place seam's scenario `place: take-up makes a worktree on a branch that stands at the head named, and refuses another head, a branch that stands not and an occupied location`, citing `78` and `83`, in `crates/flume-conformance/src/seams/place.rs`, makes a place, commits, removes it and has remove-branch keep its branch. It asserts `NotAt { head: Some(head) }` at the base revision, `NotAt { head: None }` for `fix/none` (which is not cut), and `LocationExists` over an occupied location. After each refusal it asserts that the branch stands at its head and the location is as it stood. The take-up at the head is `Made`, and the place reads `Live` on the branch at the head with no holds. It runs against the fake (`crates/flume-conformance/tests/seams.rs`) and the git worktree profile (`crates/flume/tests/profiles/place_git_worktree.rs`).

### place-profile

- **A kept branch is taken up by a plain git worktree.** `GitWorktree::take_up` in `crates/flume/src/profiles/place/git_worktree/mod.rs` reads `refs/heads/<branch>` with `Reader::commit`, in flume's own process, and answers `NotAt` where it is not the head given or does not stand, and `LocationExists` where anything stands at the location. It then runs `Git::add_worktree_on`, `git -c core.hooksPath=/dev/null worktree add --quiet <location> <branch>`, with no `-b`, and reads the worktree's status after. A failed add, or a worktree not on the branch at the head, is undone: the location cleared, `git worktree prune`, and the empty group folder removed. No path deletes or moves the branch. The module's doc cites `one-live-place-for-each-repository-kind-and-name` and `flume-never-commits-merges-rebases-or-lands`.
  - *A branch kept by remove-branch taken up at its head:* `a_kept_branch_is_taken_up_at_its_head` makes a place over a scratch repository, commits `kept.rs`, removes the place and has remove-branch keep `fix/kept`, then installs a hook. It asserts that take-up at the head is `Made`, that the worktree is on `fix/kept` at the head with nothing uncommitted or untracked and `kept.rs` in it, and that no hook ran. At another location, take-up at the head's parent is `NotAt { head: Some(head) }`, `refs/heads/fix/kept` still reads the head, and nothing stands at that location.

### command-line

- **launch takes up a kept branch by its head.** `LaunchArgs` in `crates/flume/src/commands/mod.rs` takes `--take-up <HEAD>`, whose help says that it takes up the branch flume kept for the launch's repository, kind and name at that head, a commit's full id. `launch_at` passes it whole as `Launch::take_up`, and the binary reads no branch itself. `Launch::take_up` in `crates/flume-seams/src/launch.rs` is serialized only where given, and its doc cites `one-live-place-for-each-repository-kind-and-name`. `a_launch` round-trips a launch that names a head, and asserts that `Launch::default()` writes no `take_up`. The MCP tool `launch` in `crates/flume/src/commands/mcp.rs` takes `take_up`, a string, and turns it into `--take-up`.
  - *A head named on the command line:* `launch_passes_its_head_to_take_up_to_the_core` parses `flume launch --kind fix --name one --take-up 5598233e9f0c2b3a5598233e9f0c2b3a5598233e`. It asserts that the launch names that head, and that the launch parsed with no `--take-up` names none.
  - *A head named over MCP:* `the_launch_tools_input_takes_a_head_to_take_up` asserts that the input's `take_up` is a string, and that a call with `take_up` gives `launch --kind fix --name one --take-up <head>`.
  - *A kept branch refused and then taken up:* `a_launch_takes_up_the_branch_flume_kept_by_its_head` in `crates/flume/tests/command_line.rs` launches a fix with `--hold code` over the conformance world, commits on `fix/one`, and runs `drop --force`. It asserts that the tidy prints "kept the branch fix/one of `<place>`". It asserts that the launch with no `--take-up` exits non-zero naming `fix/one` and its head, with no held state, no worktree and no second make. It asserts that the launch with `--take-up <head> --json` answers the place on `fix/one`, with one take-up logged, the branch at its head and one make.

### The site

`site/src/content/docs/reference/commands.md` gains the `--take-up <head>` row of `flume launch`, the refusals over a branch that stands, a kept branch and a head where flume kept no branch, a console example of the refusal and then the take-up, the record that `flume tidy` keeps for a kept branch, and `take_up` among the MCP tool `launch`'s fields.
