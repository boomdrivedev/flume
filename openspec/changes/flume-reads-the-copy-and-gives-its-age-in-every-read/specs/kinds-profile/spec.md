## MODIFIED Requirements

### Requirement: The binding from the default branch

The profile SHALL read the `[profiles]` table at the default branch as
the host's copy holds it, `origin`'s as the copy last fetched it where
the repository has `origin` and the local branch's otherwise, with no
call to a remote, and nothing from another tool's files; a seam the
table leaves out SHALL be the place profile `git-worktree` or unbound
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 20, 105, C.2,
core.3).

#### Scenario: No table

- **WHEN** a scratch repository has no `.config/flume.toml` and fix is launched
- **THEN** the launch is refused naming the kind and the merge queue it needs (S33)

#### Scenario: A worktrunk binding

- **WHEN** a repository's table names `place = "worktrunk"`
- **THEN** the launch is refused naming the place profiles there are, and nothing is made (C.1, core.3)

#### Scenario: Origin moved after the copy's last fetch

- **WHEN** origin's default branch binds the merge queue after the clone's last fetch, and the binding is read, then read again once the clone's origin cannot be reached
- **THEN** each read gives the binding at the copy's `origin/main`, with no merge queue, and makes no call to the remote

### Requirement: The default branch is the remote's

The default branch the binding is read at SHALL be the one
`origin/HEAD` names in the host's copy, and the one the repository's
own `HEAD` names only where it has no `origin`; a branch that names no
commit, or an `origin/HEAD` the copy lacks, SHALL never give a
default, and the binding SHALL then be answered as could not be read,
never as empty (20, C.2).

#### Scenario: A bare repository's HEAD on a branch never made

- **WHEN** a repository made by `git init --bare`, its `HEAD` naming `master`, a branch never made, is given `origin`, whose `main` binds the merge queue, and is fetched with no `origin/HEAD` set, and its binding is read, then again once `origin/HEAD` names `origin/main`, then again with `origin` removed
- **THEN** the first read could not be read, naming `origin/HEAD`, the second is the binding at `origin`'s `main`, and the third could not be read, naming `master` (20, C.2)
