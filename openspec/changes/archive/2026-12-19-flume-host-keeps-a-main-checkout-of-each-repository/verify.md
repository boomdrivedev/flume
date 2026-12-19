# Verify

The verify stage of `flume-host-keeps-a-main-checkout-of-each-repository`, on `change/flume-host-keeps-a-main-checkout-of-each-repository` at `df4e85614`, cut from `bolt/flume-host-keeps-each-repositorys-main-checkout`.

## The checks

`sluice exec bolt/flume-host-keeps-each-repositorys-main-checkout`, run once with no command, read the base at `f3260e0` and ran the checks that the change affects. It exited 0 with `passed: 24 tasks` and `recorded 24 results under their keys for df4e856`:

- format: `conformance`, `core`, `events`, `fakes`, `flume`, `host-socket`, `nix`, `root` and `seams`
- lint: `conformance`, `core`, `events`, `fakes`, `flume`, `host-socket`, `nix`, `root` and `seams`. `root:lint` says `licenses ok`, and gives cargo-deny's `no-license-field` warnings alone, for the `livestore` crates.
- `nix:typecheck`
- `events:schema-generated` and `host-socket:schema-generated`
- `root:fence`: 8 passed
- `conformance:calls`: 1 passed. `flume:calls`: 5 passed.

## OpenSpec

- `openspec instructions apply --change flume-host-keeps-a-main-checkout-of-each-repository --json`: `state: all_done`, each of the 22 tasks of `tasks.md` done.
- `openspec validate flume-host-keeps-a-main-checkout-of-each-repository --strict`: `Change 'flume-host-keeps-a-main-checkout-of-each-repository' is valid`.

## The specs against the work

Each test that a scenario or a task names stands in the crate: the 90 names of the form `<module>::<test>` across the five deltas and `tasks.md`, and `git::tests::the_commits_origin_lacks`, `git::tests::a_main_checkouts_writes`, `clones::tests::each_clone_under_the_root`, `the_hosts_main_checkouts_root_is_the_managed_layers`, `the_modules_files_read_whole` and the `reads` test's `main_checkouts`. Each test was read against its scenario, and the code against each requirement. The stage ran no test of its own: the gate runs none but the count of the calls to a remote, and each task's own check is the apply stage's.

### main-checkouts

- **A main checkout of each kept repository.** `checkouts::keep` keeps each repository of `Drives::repositories`, in the drives' order, at `<main_checkouts>/<owner>/<name>`, a worktree of `<clones>/<owner>/<name>/<name>.git` (`clones::each`) detached at `refs/remotes/origin/<default>` (`view::decide`, `view::make`). The keep writes nothing of flume's store. Held by `views::the_first_view`, `views::origins_default_is_not_main` and `views::the_clone_is_not_under_the_repository_root`.
- **No root, no checkout.** `keep` returns before any read where `clones` or `main_checkouts` is none. `views::no_root_keeps_nothing` keeps each way and asserts no line, no folder and no record.
- **A repository with no clone has no checkout.** `Memory::no_clone` says the line once, and drops it once a keep finds the clone. `views::a_repository_with_no_clone` keeps twice, and asserts one line, then none, and no checkout and no clone.
- **A missing checkout is made, never over a folder.** `Stands::Missing { registered }` makes it, by `add_worktree_over` over a registration whose folder is gone. `Stands::Other` gives the `left: ... is not a worktree of the clone` line. Held by `views::a_view_the_user_deleted` and `views::a_folder_of_the_users`.
- **An empty origin has no checkout.** Where `default_branch` fails and the remotes read, the keep says the line at each keep. Held by `views::an_empty_origin`.
- **The clone records where flume host left the checkout.** `view::record` sets `refs/boomdrive/view` and `boomdrive.view` after each make and move. Held by `views::origin_moves_on`.
- **flume host reads the clone as sluice host fetched it.** The keep reads `refs/remotes/origin/<default>` alone, and no write of a keep calls a remote. `views::origin_moves_on_unfetched` asserts no line, the checkout unmoved, and the clone's `origin/main` where it stood.
- **A checkout moves only where flume host left it.** `view::decide` moves only a detached checkout at the recorded commit that holds no tracked change. Untracked files are not counted. Held by `views::origin_moves_on`, `made_and_moved_detached`, `an_untracked_file`, `back_where_flume_host_put_it` and the property test `view::a_view_is_left_where_it_is_not_moved_and_not_at_origin`.
- **A checkout flume host leaves is named with what it holds.** `view::left` names a checkout that `decide` leaves and that is not at origin's tip. `Kept::keep_at` says `view left at <path>, at <commit>, <n> behind origin/<default>, held by <holdings>`, the holdings of `view::holds` joined by `; `, once for each commit (`Memory::left`). Held by the thirteen `views` tests that the requirement names.
- **A checkout under an old root goes once it holds nothing.** `Kept::let_go_of_old_view` removes, holds and names, or forgets, by `view::decide_old`. Held by the five `views::a_new_root_*` tests.
- **A dropped repository's checkout goes once it holds nothing.** `remove_dropped` counts only `lacks::view_holdings`: the checkout's changes, untracked among them and ignored not, and its HEAD's commits that origin's refs lack (`Reader::origin_lacks`). It removes the worktree alone, then forgets `boomdrive.view`, `refs/boomdrive/view` and `boomdrive.drive`. A clone that records no view and no drive is passed over. Held by the eleven `dropped` tests that the requirement names.
- **An owner's folder goes only when empty.** `view::remove` removes the owner's folder by `remove_dir` alone, never the root. Held by `dropped::the_owners_last_view`, `the_owners_folder_holds_more` and `an_owners_workspace_from_before`.
- **A host.toml that does not read lets go of nothing.** `Drives::read` names each unread file. `keep` says it once (`Memory::unread`), lets go of no dropped repository's checkout while any file is unread, and keeps the repositories that the files that read name. Held by `dropped::an_unread_host_toml_lets_go_of_nothing`.
- **The keeper of the checkouts.** `checkouts::keeper` keeps at its start and each `EVERY` (60 seconds), one keep at a time on the blocking pool. It reads `keeping_of_host` at each keep, and says each line through `subject`. Stop sets the flag that `keep` reads between repositories. `resident::serves` starts it with flume host's children. Held by `views::flume_host_keeps_the_checkouts_at_its_start_and_each_minute` and `dropped::left_for_the_user`, each on a paused clock, and by `workspaces::a_stopped_pass_writes_no_workspace`.

### drive-workspaces

- **The host's own host.toml asks for the workspaces.** `drives::workspaces_asked` reads `[workspaces] vscode` in a `weir-host-drives/1` file beside the accounts' folder. Where the file does not read, `keep` says the words at each keep and keeps no workspace. Held by `drives::the_workspaces_are_asked_by_the_hosts_own_host_toml` and `workspaces::no_workspace_asked_for`.
- **One workspace for each drive**, **a drive's workspace takes its name, else its id**, **a workspace keeps all but its folders**, **a workspace flume host cannot read is left and named** and **a workspace is written whole.** These are the runner's `code_workspace.rs`, moved with its unit tests. `wanted` takes the drives of `drives.rs`, and `word` takes a name in form that no other drive has, else the id. Held by the `code_workspace` and `workspaces` unit tests that each requirement names, `a_drive_named_out_of_form_takes_its_id` among them.
- **A repository's workspace follows its drive.** The wanted folders come from the drives as read at each keep. Held by `code_workspaces::a_dropped_repository_leaves_its_workspace`, `code_workspaces::a_repository_moved_to_another_drive` and `workspaces::its_repositories_moved`.
- **The clone records its drive.** `Kept::keep` sets `boomdrive.drive` where the clone records another word or none, and says nothing. Held by `drive_workspaces::the_clone_records_its_drive`.
- **A drive's workspace goes with its last checkout.** `take_departed` removes the workspace of a drive that a clone recorded, that no drive now has, and that no clone still records once the keep has kept and let go. It removes only a JSON object with its partial file, and names anything else. Held by `drive_workspaces::the_drives_last_view`, `a_view_still_holding_work`, `a_departed_drives_workspace_not_asked_for`, and `workspaces::a_workspace_of_the_persons_own` and `a_departed_drives_workspace_flume_host_cannot_read`.
- **A host.toml that does not read holds back the workspaces.** `wanted_workspaces` gives none while any file is unread, so no workspace is written or taken. Held by `workspaces::an_unread_host_toml_holds_back`.

### git-reads

- **A keep of the main checkouts reads in flume's own process.** Every read of a keep is `Reader`'s, `origin_lacks` among them. The `reads` test's `main_checkouts` keeps twice under the counting `git` a checkout at origin's tip, a left one holding a change and a dropped one holding a commit, and asserts no call.
- **A main checkout's acts start git.** Make, move, removal and records go through `Git` on the child call. The same test asserts three calls for a move and its two records, and the checkout at origin's new tip.

### host-configuration

- **The managed layer names the root of the host's main checkouts.** `main_checkouts_of` reads the key as `clones_of` reads `clones`, through the shared `root_of`. `the_hosts_main_checkouts_root_is_the_managed_layers` holds the four scenarios: a root under the home with its layer in status, none, the three refused forms naming `host.main_checkouts`, and a local layer not taken.

### host-module

- **settings declares the root of the host's main checkouts.** `nix/modules/options.nix` declares `host.main_checkouts` as `located`, with the description the delta gives. `nix/tests/options.nix` renders it set and unset, `fails.nix` adds `mainCheckoutsUnderNoHome`, and `scripts.sh` reads its failure's words naming `services.flume.settings.host.main_checkouts`.

## The commits

The 18 commits from `e374a7a22` to `df4e85614` each carry a DCO sign-off. The commits of tasks 4.1 and 4.2 name `flume-host-keeps-a-main-checkout-of-each-repository@05a6ee26be2f`, and each names the tests whose outcome it changes.

## Outcome

The checks pass, OpenSpec reads every task done and the change valid, and the work meets each requirement and scenario of the five deltas. The change is archived with `openspec archive flume-host-keeps-a-main-checkout-of-each-repository --yes`.
