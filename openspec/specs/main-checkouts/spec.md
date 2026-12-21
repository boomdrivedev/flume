# main-checkouts Specification

## Purpose
flume host's main checkout of each repository of each drive that host.toml names: where it stands, when flume host makes, moves, leaves and removes it, what it records in the clone, and what it says (`flume-host-keeps-a-main-checkout-of-each-repository`).

## Requirements

### Requirement: A main checkout of each kept repository

For each repository that a drive keeps, `flume host` SHALL keep a main checkout at `<main_checkouts>/<owner>/<name>`: a worktree of the clone at `<clones>/<owner>/<name>/<name>.git`, detached at `refs/remotes/origin/<default>`, the branch that the clone's `refs/remotes/origin/HEAD` names. A drive keeps the repositories that its account's `host.toml` registers to it. A main checkout is no place (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: The first checkout

- **WHEN** the test `views::the_first_view` keeps `agentplot/flume`, registered to a drive in an account's `host.toml`, whose clone stands under the clone root
- **THEN** the keep says `agentplot/flume: view made at <path>, at origin/main <commit>`, and the checkout at `<main_checkouts>/agentplot/flume` is detached at origin's `main`, is a worktree of the clone, and holds origin's files

#### Scenario: Origin's default is not main

- **WHEN** the test `views::origins_default_is_not_main` keeps a repository whose clone's `refs/remotes/origin/HEAD` names `trunk`
- **THEN** the checkout is made detached at origin's `trunk`

#### Scenario: The checkout lies apart from the clone

- **WHEN** the test `views::the_clone_is_not_under_the_repository_root` keeps a repository
- **THEN** the root of the main checkouts holds the owner's folder and the checkout alone, the checkout's `.git` is a file naming the clone's worktree, and the clone stays under the clone root

### Requirement: No root, no checkout

Where the host's configuration names no `[host] main_checkouts` or no `[host] clones`, `flume host` SHALL make, move, remove and record no main checkout and write no workspace.

#### Scenario: No root named

- **WHEN** the test `views::no_root_keeps_nothing` keeps a host whose `host.toml` registers a repository whose clone stands, once with no `main_checkouts` and once with no `clones`
- **THEN** the keep says nothing, and no folder and no record is written

### Requirement: A repository with no clone has no checkout

A kept repository with no clone under the clone root SHALL have no main checkout. `flume host` makes no clone and fetches nothing. The keeper SHALL say `<address>: no clone under <clones>, so it has no view` once, and again only after a keep found its clone.

#### Scenario: No clone

- **WHEN** the test `views::a_repository_with_no_clone` keeps a repository registered to a drive with no clone under the clone root, twice
- **THEN** the first keep says that line, the second says nothing, and no checkout and no clone is made

### Requirement: A missing checkout is made, never over a folder

Where nothing stands at a checkout's path, `flume host` SHALL make the checkout, over a registration whose folder is gone. Where a folder that is not a worktree of the clone stands there, it SHALL leave it untouched, make no checkout elsewhere, and say `<address>: left: <path> is not a worktree of the clone, so no view is made`.

#### Scenario: A checkout the person deleted

- **WHEN** the test `views::a_view_the_user_deleted` removes the root of the main checkouts after a keep, and keeps again
- **THEN** the keep makes the checkout again at origin's tip, detached

#### Scenario: A folder of the person's

- **WHEN** the test `views::a_folder_of_the_users` keeps a repository whose checkout's path holds a folder of the person's, then origin moves and the clone is fetched, and it keeps again
- **THEN** each keep says the folder's line, the folder holds the person's file alone, and the clone registers no worktree

### Requirement: An empty origin has no checkout

Where the clone's origin names no default branch, `flume host` SHALL make no checkout, and SHALL say `<address>: origin names no default branch, so it has no view` at each keep.

#### Scenario: An empty origin

- **WHEN** the test `views::an_empty_origin` keeps a repository whose origin holds no branch, twice, then origin gains `main`, the clone is fetched and its `origin/HEAD` names `main`, and it keeps again
- **THEN** the first two keeps say that line and make nothing, and the third makes the checkout at origin's `main`

### Requirement: The clone records where flume host left the checkout

On each make and move, `flume host` SHALL record in the clone the commit it left the checkout at, as `refs/boomdrive/view`, and the checkout's path, as `boomdrive.view` in the clone's own configuration.

#### Scenario: The records of a make and a move

- **WHEN** the test `views::origin_moves_on` keeps a repository, origin moves, the clone is fetched, and it keeps again
- **THEN** after each keep the clone's `refs/boomdrive/view` is the commit the checkout is at, and `boomdrive.view` names the checkout's path

### Requirement: flume host reads the clone as sluice host fetched it

A keep SHALL make no call to a remote. It reads the clone's `refs/remotes/origin/<default>` as the last fetch left it (`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: Origin moves and no fetch brings it

- **WHEN** the test `views::origin_moves_on_unfetched` keeps a repository, origin moves, and it keeps again with no fetch of the clone
- **THEN** the second keep says nothing, and the checkout stays at the commit it was made at

### Requirement: A checkout moves only where flume host left it

Where the clone's default branch moved, `flume host` SHALL move the checkout, detached, to its head, only while the checkout is detached at the commit `refs/boomdrive/view` records and holds no change to a tracked file. Untracked files SHALL not stop a move, and are carried across.

#### Scenario: Origin moves on

- **WHEN** the test `views::origin_moves_on` keeps a repository, origin moves, the clone is fetched, and it keeps twice
- **THEN** the first says `agentplot/flume: view moved to origin/main at <commit>` and the checkout holds origin's new files, detached, and the second says nothing

#### Scenario: Made and moved detached

- **WHEN** the test `views::made_and_moved_detached` makes a checkout and moves it
- **THEN** the checkout names no branch after each

#### Scenario: An untracked file

- **WHEN** the test `views::an_untracked_file` writes an untracked file in a checkout, origin moves and the clone is fetched
- **THEN** the keep moves the checkout, and the file stays as written

#### Scenario: Back where flume host put it

- **WHEN** the test `views::back_where_flume_host_put_it` has the person move a checkout away and back to the commit flume host left it at, and origin moves
- **THEN** the keep moves the checkout to origin's tip

#### Scenario: Every view's facts

- **WHEN** the property test `view::a_view_is_left_where_it_is_not_moved_and_not_at_origin` decides every view's facts
- **THEN** a checkout is moved exactly where it is detached at the recorded commit, holds no tracked change and is not at origin's tip

### Requirement: A checkout flume host leaves is named with what it holds

Where a checkout stands away from its clone's default branch and is not moved, `flume host` SHALL say once, for each commit it is left at: `<address>: view left at <path>, at <commit>, <n> behind origin/<default>, held by <holdings>`, the holdings joined by `; `. A checkout at origin's tip SHALL not be named.

#### Scenario: A tracked change

- **WHEN** the test `views::an_uncommitted_change` changes a tracked file of a checkout, origin moves and the clone is fetched, and it keeps twice
- **THEN** the first keep says `... held by the view's changes in 1 file`, the second says nothing, and the checkout and its change stay as they were

#### Scenario: On a branch

- **WHEN** the test `views::on_a_branch` switches a checkout onto the branch `mine`, and origin moves twice
- **THEN** the first keep says `... held by the branch mine`, the second says nothing, and the checkout stays on `mine`

#### Scenario: Moved by the person

- **WHEN** the test `views::the_user_moved_it` has the person detach a checkout at an earlier commit, and origin moves
- **THEN** the keep says `... held by its HEAD, away from where flume host left it`, once

#### Scenario: A commit of the person's

- **WHEN** the tests `views::on_a_branch_of_the_users` and `views::ahead_of_origin` commit in a checkout, on a branch and at origin's tip
- **THEN** the line names the branch, and `the view's HEAD, 1 commit the forge lacks`, and how far behind origin the checkout stands, `0` where it is ahead

#### Scenario: Each commit named once

- **WHEN** the tests `views::origin_moves_on_past_a_left_view`, `views::moved_again_by_the_user`, `views::moved_again_by_flume_host`, `views::put_at_origins_tip_by_the_user`, `views::never_recorded_as_flume_hosts`, `views::left_with_an_uncommitted_change`, `views::moved_by_the_user` and `views::a_view_at_origins_tip_is_not_left` move origin and the checkout in turn
- **THEN** a left checkout is named once at each new commit it is left at, never again while it stays there, and never while it stands at origin's tip

### Requirement: A checkout under an old root goes once it holds nothing

Where `boomdrive.view` names a path that the root no longer gives, `flume host` SHALL remove the old checkout once it holds nothing the forge lacks, and its owner's folder where that is then empty, and make the checkout at the new path. While it holds anything, it SHALL leave it, name each holding, and make none at the new path.

#### Scenario: The old checkout clean

- **WHEN** the tests `views::a_new_root_the_old_view_clean` and `views::a_new_root_while_the_merge_queue_keeps_the_default_branch` keep a repository under a root, then under another, the second with the clone's `main` guarded as a merge queue guards a branch it keeps
- **THEN** the keep says `agentplot/flume: view removed from <old path>` and makes the checkout at the new path, and no branch of the clone is written

#### Scenario: The old checkout holding work

- **WHEN** the test `views::a_new_root_the_old_view_holding_work` changes a file of the old checkout, then keeps under a new root
- **THEN** the keep says `agentplot/flume: view left at <old>, so none is made at <new>: held by the view's changes in 1 file`, and makes nothing at the new path

#### Scenario: The old folder replaced

- **WHEN** the tests `views::a_new_root_the_old_folder_replaced` and `views::a_new_root_an_owners_workspace_from_before` replace the old checkout with a folder of the person's, or put an owner's workspace from before beside it
- **THEN** the folder of the person's is left untouched and forgotten, the owner's folder holding a workspace stays with it, and the checkout is made at the new path

### Requirement: A dropped repository's checkout goes once it holds nothing

Where no drive keeps a repository whose clone records a checkout, `flume host` SHALL remove the checkout once it holds nothing the forge lacks, say `<address>: removed: view`, and forget the clone's records. It SHALL count only the checkout's changes, untracked files among them and ignored files not, and its HEAD's commits. It SHALL remove no clone.

#### Scenario: Nothing of its own

- **WHEN** the tests `dropped::dropped_with_nothing_of_its_own` and `dropped::only_ignored_files` keep a repository, then keep with no drive keeping it, twice
- **THEN** the first says `agentplot/flume: removed: view`, the checkout is gone, the clone stays with no `boomdrive.view`, `boomdrive.drive` or `refs/boomdrive/view`, and the second says nothing

#### Scenario: A clone flume host never kept

- **WHEN** the test `dropped::a_stranger_in_the_data_directory` puts a clone under the clone root that records no checkout and no drive, and keeps with no drive keeping it
- **THEN** the keep says nothing, and the clone stays as it was

#### Scenario: Held by the checkout's work

- **WHEN** the tests `dropped::a_change_in_the_view`, `dropped::a_commit_in_the_view` and `dropped::emptied_later` leave a change or a commit in the checkout, then drop its repository
- **THEN** each keep says `agentplot/flume: left: held by <holding>` and leaves the checkout and its work as they were, and once the work is gone the next keep removes the checkout

#### Scenario: A branch or a place of the clone

- **WHEN** the tests `dropped::a_branch_the_forge_lacks`, `dropped::dropped_while_holding_work` and `dropped::a_place_in_the_clone` hold a branch or a worktree of the clone that the forge lacks, then drop the repository
- **THEN** the keep removes the checkout, and the clone keeps its branch and its worktree as they were

#### Scenario: The checkout's folder is not the checkout any more

- **WHEN** the tests `dropped::the_views_folder_is_not_the_view_any_more` and `dropped::an_old_views_folder_of_the_users_holds_nothing` replace the checkout with a folder of the person's, then drop the repository
- **THEN** the keep leaves the folder untouched and forgets the clone's records

### Requirement: An owner's folder goes only when empty

On removing a checkout, `flume host` SHALL remove the owner's folder above it only where that leaves it empty, and SHALL leave the root of the main checkouts.

#### Scenario: The owner's last checkout

- **WHEN** the tests `dropped::the_owners_last_view`, `dropped::the_owners_folder_holds_more` and `dropped::an_owners_workspace_from_before` drop a repository whose owner's folder holds nothing else, a file of the person's, or a workspace from before
- **THEN** an emptied owner's folder goes, the root stays, and an owner's folder holding anything else stays with it as it was

### Requirement: A host.toml that does not read lets go of nothing

Where an account's `host.toml` does not read, `flume host` SHALL remove and forget no checkout, since that file may name its repository, and name the file once while it does not read. It SHALL still keep the checkouts of the repositories that the files that read name.

#### Scenario: A file that does not read

- **WHEN** the test `dropped::an_unread_host_toml_lets_go_of_nothing` keeps a repository, then keeps with that account's `host.toml` no longer TOML and a second account's file naming another repository
- **THEN** the keep names the file that does not read, the first repository's checkout and records stay, and the second's checkout is made

### Requirement: The keeper of the checkouts

`flume host` SHALL keep the main checkouts in a task of its own, once at its start and once each minute, one keep at a time. Each keep reads the configuration and the `host.toml` files as they stand. Each line SHALL start with `flume host: `, and a keep stops between repositories once flume host stops.

#### Scenario: A landing on a scratch host

- **WHEN** the test `views::flume_host_keeps_the_checkouts_at_its_start_and_each_minute` starts the keeper over two repositories on a paused clock, origin's `main` of each moves and the clone is fetched, a tracked file of one checkout is changed, and a minute passes
- **THEN** the keeper says `flume host: agentplot/flume: view moved to origin/main at <commit>` for the clean checkout and `flume host: agentplot/eddy: view left at ...` naming the change for the edited one, and the edited checkout and its change stay as they were

#### Scenario: Left for the person

- **WHEN** the test `dropped::left_for_the_user` starts the keeper over a dropped repository whose checkout holds a commit the forge lacks
- **THEN** the keeper says `flume host: agentplot/flume: left: held by the view's HEAD, 1 commit the forge lacks`, and the checkout and the clone stay

#### Scenario: A stopped keep

- **WHEN** the unit test `workspaces::a_stopped_pass_writes_no_workspace` keeps with flume host stopping from its start
- **THEN** no checkout is made and no workspace is written
