# Design

## Context

See proposal.md for why. The runner's code is boomdrive's `crates/boomdrive` at `c370f866`:

- `src/view.rs` decides and does a checkout's make, move and removal, and records it in the clone.
- `src/lacks.rs` reads what a clone and its checkout hold that the forge lacks.
- `src/code_workspace.rs` decides and writes each drive's workspace.
- `src/pass.rs` calls them: `keep_view`, `let_go_of_old_view`, the checkout's part of `remove_dropped`, `keep_workspaces` and `take_departed`. Its `workspaces` test module tests that part.

The runner reads its drives from its own `config.toml` with a layer of `host.toml` over it. It runs git for every read, keeps the clones, and runs all of it at its pass.

flume host already reads each account's `host.toml` (`host/attach.rs`). It writes each drive's registered repositories into that file (`host/socket.rs`, `flume-host-keeps-each-drives-registered-repositories-in-host-toml`). It finds a clone at `<clones>/<owner>/<name>/<name>.git` (`host/clones.rs`). It reads git in its own process with gix (`git.rs`'s `Reader`), and starts git only to write (`Git`, `flumes-reads-start-no-git-process`). It clones nothing and fetches nothing on a host with sluice (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`, `sluice-host-alone-fetches-and-only-when-an-act-asks`).

The claims this design rests on are these:

- `flume-host-keeps-a-main-checkout-of-each-repository@05a6ee26be2f`
- `one-live-place-for-each-repository-kind-and-name@96bd66e9aee7`
- `flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked@851472c51ad8`
- `a-host-has-no-runner`
- `flume-host-keeps-only-the-repositories-its-drives-name`
- `flume-host-keeps-each-drives-registered-repositories-in-host-toml`
- `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`
- `sluice-host-alone-fetches-and-only-when-an-act-asks`
- `a-host-fetches-only-for-an-act-even-under-load`
- `flumes-reads-start-no-git-process`
- `flume-host-changes-a-clone-only-through-the-hosts-git`
- `each-process-a-tool-starts-goes-through-weir-residents-child-call`
- `the-hosts-clones-hold-only-what-is-made-again`
- `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`
- `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over`
- `code-outside-a-profile-names-no-tool`
- `a-rule-over-every-input-is-one-property-test`
- `a-code-comment-says-its-point-or-names-a-claim`

No seam is reached. git is no tool that a profile chooses (`git.rs`), and VS Code's workspace is a file that flume host writes, with no program started.

## Goals / Non-Goals

**Goals:**

- The runner's checkout and workspace code runs in flume host, with its tests, changed only where flume's reads, paths and tick need it, and where the decision differs from the runner.
- A host takes up the runner's checkouts, workspaces and records as they stand, with no migration: the same paths, refs and keys of the clone's configuration.

**Non-Goals:**

- The clone's own keeping: making a clone, its fetch, its HEAD, its pack, its removal, and the drain of a clone that a launch holds. It stays with the runner until another unit gives it an owner.
- Reading the host's own drives, the ones that no account holds, through weir-attach's `read_host_drives`. flume's weir pin, `47487cc`, does not have it.
- Removing boomdrive's copies. crew-drops-the-runner's switch does that.
- `flume status` listing the checkouts left. The decision asks flume host to name them, and its lines do.

## Decisions

### 1. Move the code, then change it in named steps

`view.rs`, `lacks.rs` and `code_workspace.rs` move to `crates/flume/src/host/checkouts/` under their own names, with their unit tests. The checkout and workspace parts of `pass.rs` move to `checkouts/mod.rs`, with its `workspaces` tests. `tests/views.rs`, `tests/dropped.rs`, `tests/code_workspaces.rs` and `tests/drive_workspaces.rs` move to `crates/flume/tests/` under their own names. Their scratch host moves to `crates/flume/tests/common/checkouts.rs`.

The adaptation to flume comes first, and each difference from the runner comes after it in a commit of its own that names the test it changes. So a review sees each departure from the runner apart from the move. A name changes only where it says the runner, or where it names a program of a profile, which `code-outside-a-profile-names-no-tool` keeps out of flume's tests. So `a_new_root_while_sluice_keeps_the_default_branch` becomes `a_new_root_while_the_merge_queue_keeps_the_default_branch`, and the tests' repository `agentplot/sluice` becomes `agentplot/eddy`.

- Not taken: write flume's own checkout code from the decision. The person ruled it out, and the runner's tests already pin its cases.

### 2. Reads through the Reader, writes through Git

Every read of a keep goes through `git::Reader`: the clone's `origin/HEAD` and its default branch's head (`default_branch`, `reference`), `refs/boomdrive/view`, the clone's own `boomdrive.view` and `boomdrive.drive` (`config`), the clone's worktrees (`worktrees`), whether a folder is the clone's worktree (`common_dir`, `top`), a checkout's status (`status`), and how far behind origin it is (`between`).

The Reader gains one read: the commits that a revision holds and no ref under `refs/remotes/origin/` reaches, which `lacks` counts. A checkout's tracked changes are its status's `uncommitted`, and what it holds is `uncommitted` and `untracked`. So ignored files count for nothing, as before.

`Git` gains the writes that a keep makes, each through the child call (`each-process-a-tool-starts-goes-through-weir-residents-child-call`):

- a detached worktree added over a registration whose folder is gone, by `--force`;
- `update-ref` and its delete;
- `config` set and unset in the clone's own file.

`add_worktree`, `move_checkout` and `remove_worktree` serve as they stand.

- Not taken: the runner's own `Git`, which reads by starting git. Every minute's keep would then start git for each repository (`flumes-reads-start-no-git-process`).

### 3. The drives from flume's own reading of host.toml

A keep lists the drives from each account's `host.toml` under flume's accounts folder (`attach.rs`'s `account_files` and `read_attachment`). The accounts are read in the order of their ids, and a drive is listed once, at its first file. A drive keeps the repositories that its file's `registered_repositories` gives it (`socket.rs`'s reading). A drive with the id `host` is left out, as `attached_drives` leaves it out. A file that does not read gives no drive, and is named. It also holds back every removal and every workspace (decision 7).

This follows weir's rule for listing drives, so that a later move to weir-attach's `read_host_drives` changes no outcome.

- Departs from `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml`: flume lists the drives with its own reading. weir-attach's `read_host_drives` is not at flume's pin, and the person's words for this unit say "through flume's own code". The reading is the one that the socket already uses, so flume still holds one reading of its own, not two.

### 4. `[host] main_checkouts`, the managed layer's alone

The root comes from a new key of flume's managed layer, read as `[host] clones` is read: an absolute path, or one under `~`. A local layer that sets it is not taken (C.7). A host with no `main_checkouts`, or no `clones`, keeps no checkout and no workspace. So nothing changes on a host until its configuration names the root.

- Not taken: `checkouts`. A standing role's run already has checkouts in its place (`host/roles.rs`).
- Not taken: `repository_root`, the runner's word. `clones` is a root of repositories too.
- Not taken: the runner's default of `~/Code`. Then every flume host would start to make and remove worktrees at its upgrade, the runner's hosts among them.

### 5. The ask in the host's own host.toml

The decision and the workspace claim say "where host.toml asks". The ask is `[workspaces] vscode = true` in the host's own `host.toml`, at the top of the folder that holds flume's `accounts/`. It is a tool's own key of that file, beside `format = "weir-host-drives/1"`. weir's own tests use this table as a tool's key of that file. flume reads that one key with `toml`, and checks the file's `format`. A file there that does not read holds back the workspaces, and is named.

- Not taken: an ask in each account's file, for that account's drives. A drive that leaves its file leaves no file that asks for its workspace's removal, and the attach writes an account's file.
- Not taken: `[host]` of flume's configuration. The claims name host.toml.

### 6. The runner's records in the clone

flume host records what the runner records, under the same names: `refs/boomdrive/view`, which the decision names, and `boomdrive.view` and `boomdrive.drive` in the clone's own configuration. None of the names says the runner. So on a host whose root is the runner's, flume host finds each checkout where the runner left it, and moves it. The records are made again at each make or move (`the-hosts-clones-hold-only-what-is-made-again`).

`boomdrive.drive` holds the word that names the drive's workspace (decision 9). It is written only where it differs, and said nowhere.

### 7. What a dropped repository's checkout waits on

A repository is dropped where no drive keeps it and its clone records a checkout path or a drive. The decision differs from the runner here. flume host removes the checkout once the checkout holds nothing that GitHub lacks: its changes, untracked files among them, and its HEAD's commits that origin's refs do not reach (`lacks::view_holdings`). A branch, a tag, the stash or another worktree of the clone does not hold it, since removing a detached worktree loses none of them. flume host removes no clone.

On removal it forgets `boomdrive.view`, `refs/boomdrive/view` and `boomdrive.drive`. Where the folder is gone or is not the clone's worktree, it forgets them and touches nothing. While anything holds the checkout, every record stays, so the drive's workspace waits too (decision 9).

`lacks.rs` keeps the checkout's holdings and their words. Its clone's holdings, `Holding::Ref`, `Holding::Worktree`, `Facts`, `holdings` and `read`, go with their unit tests, in the commit that makes this change.

A clone's address is its folders, `<owner>/<name>`, compared with the drives' without case, as GitHub names a repository.

### 8. The keeper of the checkouts

flume host spawns the keeper on its `Tasks` in `resident::serves`, beside the keeper of the follows. The keeper keeps once at its start and once each minute. Each keep runs on the blocking pool, and reads the configuration (`HostConfig::of_host`) and the `host.toml` files as they stand. A keep reads only the host's own files, and calls no remote (`residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`). It stops between repositories once flume host stops, as the runner's pass stopped. Its git runs through flume host's children. Each line goes through `subject`, so it starts with `flume host: `.

So a landing moves a clean checkout within a minute of the clone's fetch, whichever act fetched: a submission's landing, a launch's fetch, or sluice's refresh of the copies.

- Not taken: keeping after each settle of the watch. That ties a git write of every repository to the places' settle, and a change that the merge queue's subscription hears comes only for the repositories of live places.
- Not taken: watching each clone's refs. A fetch may write `packed-refs` alone, and the minute reads the same files with no watcher.

### 9. The words of a keep

A keep says the runner's lines, without the runner's `boomdrive: ` before a workspace's line, since `flume host: ` comes before each. Three words change:

- A drive's workspace that goes says `its drive <word> has left host.toml`, where the runner said "the configuration". flume's configuration is another file.
- A file that does not parse says `it is not JSON flume host reads`.
- A checkout that flume host leaves is named with what holds it, as the decision asks: `view left at <path>, at <commit>, <n> behind origin/<default>, held by <holdings>`. The holdings are joined by `; `. They are `the branch <name>`, the checkout's changes, its HEAD's commits that the forge lacks, or, where none of these holds it, `its HEAD, away from where flume host left it`.

The keeper holds each left checkout's commit in memory and names it again only at another commit, as the runner's status file let it. A restart names each left checkout once more.

A repository with no clone says so once, and again only after a keep found its clone. The runner made the clone, so it had no such line.

A drive's workspace is named by its `name` where the name is in the runner's form and no other drive has it, else by its id. The clone records that word.

### 10. A main checkout is no place

The keeper writes nothing to flume's store and reads none of it. A checkout lies under `[host] main_checkouts`, never under a clone's `places/`. So no launch, settle, list or tidy reads it as a place (`one-live-place-for-each-repository-kind-and-name@96bd66e9aee7`).

### 11. What a keep settles where the runner had no case

- An account's `host.toml` that does not read is named once while it does not read, as a left checkout is, since the keeper runs each minute. Not taken: naming it at each keep, as the host's own `host.toml` that does not read is named, which the decision asks for.
- A `registered_repositories` that is not a table of arrays of names makes its file not read, so it holds back every removal (`a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over`). An entry that is no `<owner>/<name>` is passed over, as the runner passed it over. Not taken: dropping only that drive's repositories, which would let go of a checkout the file may name.
- A drive that two files name keeps its first file's repositories, as it is listed at its first file.
- A dropped repository's records are forgotten with no line where its folder is no longer the checkout, since nothing is removed. The runner said `removed: clone`.
- A departed drive's workspace is taken only for a recorded word of letters, digits, `-` and `_`, so an id names it too and no word names a path outside the root.
- The configuration that does not read is said once while its words stay the same, and that keep keeps nothing.
- `resident::serves` takes what the keeper reads at each keep, so a test's flume host keeps nothing and reads no file of the host's.

## Risks / Trade-offs

- [A drive that only the host's own host.toml lists keeps no checkout. On deneb, the runner's `willdan` drive is in no account's host.toml. Once the root is named, flume host would remove that drive's clean checkouts.] → The root is off until named. crew-drops-the-runner's switch names it only on a host whose every kept drive is in an account's host.toml, or once flume reads the host's own drives through weir.
- [Where the runner and flume host both keep one root, both move a checkout to the same commit and record the same things. git refuses one of two writes at once.] → The one refused says `view not moved` once, and the next keep finds the checkout moved. The switch names the root when it stops the runner.
- [No tool makes the clone of a new repository, or removes a dropped one, once the runner goes.] → Out of this change. A repository with no clone is named, so the gap shows. crew-drops-the-runner must give the clones an owner.
- [Each minute's keep reads each checkout's status, a walk of its files.] → The runner read it at each pass too. gix reads it in-process with no index refresh, and a keep runs one at a time on the blocking pool.
- [A folder of the person's at a checkout's path, or an empty origin, is said at each keep, as the runner said it at each pass.] → The runner's tests pin these lines. They are kept as they are.
- [A left checkout is named again after a restart.] → One line for each left checkout at each restart.

## Migration Plan

This change is off on every host until the configuration names `[host] main_checkouts`. At crew-drops-the-runner's switch, the host's configuration names it with the runner's `repository_root`, `[host] clones` with the runner's root of clones, and the host's own `host.toml` asks for the workspaces where the runner's configuration did. flume host then takes up the runner's checkouts, records and workspaces as they stand. To roll back, unset `main_checkouts`. flume host then leaves every checkout and workspace as it stands.
