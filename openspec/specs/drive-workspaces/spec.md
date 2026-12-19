# drive-workspaces Specification

## Purpose
Each drive's VS Code workspace beside the main checkouts, where the host's own host.toml asks: its file, its folders, what is kept of the file, and when a drive's workspace goes (`flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked`).

## Requirements

### Requirement: The host's own host.toml asks for the workspaces

`flume host` SHALL keep the drives' workspaces only where the host's own `host.toml`, beside the accounts' folder, holds `format = "weir-host-drives/1"` and `[workspaces] vscode = true`. Where that file stands and does not read, or its `workspaces.vscode` is not a boolean, it SHALL write and remove no workspace, and say why at each keep.

#### Scenario: The ask read

- **WHEN** the unit test `drives::the_workspaces_are_asked_by_the_hosts_own_host_toml` reads the host's own `host.toml` holding `vscode = true`, `vscode = false`, no `[workspaces]`, no file, a file that is not TOML, a `vscode = "yes"`, and a file of another format
- **THEN** the first asks, the next three ask nothing, and the last three ask nothing and give the words naming the file and the key

#### Scenario: No workspace asked for

- **WHEN** the unit test `workspaces::no_workspace_asked_for` keeps a drive with no ask
- **THEN** the keep writes no workspace and says nothing

### Requirement: One workspace for each drive

Where asked, `flume host` SHALL keep, for each drive of the accounts' `host.toml` files, the workspace `<main_checkouts>/<word>.code-workspace`, whose `folders` are `<owner>/<name>` for each repository the drive keeps, as its file writes it, in its order, whether or not a checkout stands. A drive keeping none has no folders.

#### Scenario: The first workspaces

- **WHEN** the unit test `workspaces::the_first_workspaces` keeps two drives, `home` with two repositories and `work` with one
- **THEN** each drive's workspace is at the root, its `folders` its repositories in order, then an empty `settings`, no owner's folder holds a workspace, and the keep says `workspace written at <file>: <folders>` for each

#### Scenario: The drives' folders

- **WHEN** the unit tests `code_workspace::two_drives_sharing_an_owner`, `code_workspace::a_second_accounts_drive_follows_the_firsts`, `code_workspace::an_owner_written_in_two_cases`, `code_workspace::a_drive_keeping_none`, `workspaces::a_drive_keeping_none` and `workspaces::a_kept_repository_with_no_view` read the drives
- **THEN** each drive lists its own repositories as written, a second account's drives after the first's, a drive keeping none has its workspace with no folders and says `no folders`, and a repository with no checkout is listed all the same

### Requirement: A drive's workspace takes its name, else its id

A drive's workspace SHALL be named by the drive's `name` where it is 1 to 32 lower-case letters, digits and `-`, starting with a letter, and no other drive of the files has that name; else by the drive's id.

#### Scenario: A name out of form

- **WHEN** the unit test `code_workspace::a_drive_named_out_of_form_takes_its_id` reads drives named `Home Work`, none, `work` twice and `garden`, under five ids
- **THEN** each of the first four drives' workspaces is named by its id, and `garden`'s by its name

### Requirement: A workspace keeps all but its folders

Where nothing stands, `flume host` SHALL write `folders` and an empty `settings`. A JSON object whose `folders` are the wanted ones SHALL be left. Any other object SHALL have its `folders` set where they stand, or put first, every other member kept in its order. The file is written indented with tabs, with a newline at its end.

#### Scenario: The person's settings kept

- **WHEN** the unit tests `code_workspace::nothing_there_is_made`, `code_workspace::folders_already_wanted_are_left`, `code_workspace::folders_already_wanted_in_another_layout_are_left`, `code_workspace::other_folders_are_set_and_the_rest_kept`, `code_workspace::folders_are_set_where_they_stand`, `code_workspace::a_file_without_folders_gains_them_first`, `workspaces::the_users_settings_kept`, `workspaces::folders_edited_by_hand` and `workspaces::a_quiet_pass_leaves_the_workspaces` decide each workspace
- **THEN** each is written, set or left as this requirement says, and a workspace whose folders are the wanted ones is not written and says nothing

### Requirement: A workspace flume host cannot read is left and named

A file that is not JSON that flume host reads, JSON that is not an object, a link or a folder at a workspace's path SHALL be left as it is and named, `workspace left at <file>: <what is wrong>`, never with the file's text. A workspace that cannot be read or written SHALL be named.

#### Scenario: What is left

- **WHEN** the unit tests `code_workspace::a_comment_is_named_and_never_quoted`, `code_workspace::a_trailing_comma_is_named`, `code_workspace::json_that_is_not_an_object_is_named`, `code_workspace::a_link_is_named`, `code_workspace::a_folder_is_named`, `workspaces::a_comment_in_the_workspace`, `workspaces::a_link_at_the_workspaces_path` and `workspaces::a_workspace_that_cannot_be_written` meet each
- **THEN** each is left as it stands and named, the words begin `it is not JSON flume host reads: ` for a file that does not parse, and quote none of the file

### Requirement: A workspace is written whole

A workspace SHALL be written whole to `.<file name>.partial` beside it, then renamed over it, so VS Code never reads half a file. The root is made where it is missing, an old file's permissions are kept, and no partial file is left.

#### Scenario: The partial file

- **WHEN** the unit tests `code_workspace::a_write_keeps_the_old_files_permissions_and_leaves_no_partial_file`, `code_workspace::a_write_makes_the_repository_root` and `code_workspace::what_stands_is_read_without_following_a_link` write and read workspaces
- **THEN** the file holds the text whole with its old mode, the root is made, no partial file stays, and a link is read as a link

### Requirement: A repository's workspace follows its drive

A repository that leaves a drive, or moves to another, SHALL leave the first drive's workspace at the same keep, and join the other's, whatever becomes of its checkout.

#### Scenario: A dropped repository

- **WHEN** the test `code_workspaces::a_dropped_repository_leaves_its_workspace` drops a repository whose checkout holds a change
- **THEN** the keep names the checkout held and writes the drive's workspace without the repository, and the checkout and its change stay

#### Scenario: A repository moved to another drive

- **WHEN** the tests `code_workspaces::a_repository_moved_to_another_drive` and `workspaces::its_repositories_moved` move a repository from `home` to `work`
- **THEN** each workspace lists its own drive's repositories, and the checkout and the clone stay as they were

### Requirement: The clone records its drive

On each keep of a repository's checkout, `flume host` SHALL record in the clone the word that names its drive's workspace, as `boomdrive.drive` in the clone's own configuration, and the next drive's where that changes, saying nothing.

#### Scenario: The drive recorded

- **WHEN** the test `drive_workspaces::the_clone_records_its_drive` keeps a repository in `home`, then in `work`
- **THEN** the clone records `home`, then `work`, and the second keep says nothing

### Requirement: A drive's workspace goes with its last checkout

Where asked, `flume host` SHALL remove the workspace of a drive that no `host.toml` names and no clone records any more, where it is a file flume host reads as a JSON object, with its partial file, saying `workspace removed at <file>: its drive <word> has left host.toml`. Anything else there SHALL be left and named.

#### Scenario: The drive's last checkout

- **WHEN** the test `drive_workspaces::the_drives_last_view` drops a drive whose one checkout holds nothing
- **THEN** the keep removes the checkout and then the drive's workspace, saying each, and the next keep says nothing

#### Scenario: A checkout still holding work

- **WHEN** the test `drive_workspaces::a_view_still_holding_work` drops the drive while its checkout holds a change, then reverts the change
- **THEN** the first keep leaves the workspace as it was, and the next removes the checkout and the workspace

#### Scenario: Not asked for

- **WHEN** the tests `drive_workspaces::a_departed_drives_workspace_not_asked_for`, `workspaces::a_workspace_of_the_persons_own` and `workspaces::a_departed_drives_workspace_flume_host_cannot_read` drop a drive with no ask, or with a file at its workspace's path that is the person's or does not read
- **THEN** the checkout goes, the workspace is left as it was, and a file that does not read is named

### Requirement: A host.toml that does not read holds back the workspaces

Where an account's `host.toml` does not read, `flume host` SHALL write and remove no workspace, since that file may name a drive or its repositories.

#### Scenario: A file that does not read

- **WHEN** the unit test `workspaces::an_unread_host_toml_holds_back` keeps the workspaces with one account's `host.toml` that does not read
- **THEN** the keep names the file, and no workspace is written or removed; once the file reads, the next keep writes the workspace
