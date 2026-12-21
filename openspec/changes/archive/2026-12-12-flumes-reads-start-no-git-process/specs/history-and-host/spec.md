## RENAMED Requirements

- FROM: `### Requirement: Git's history read through git`
- TO: `### Requirement: Git's history read in flume's own process`

- FROM: `### Requirement: The default branch read through git`
- TO: `### Requirement: The default branch read in flume's own process`

- FROM: `### Requirement: The repository's origin read through git`
- TO: `### Requirement: The repository's origin read in flume's own process`

## MODIFIED Requirements

### Requirement: Git's history read in flume's own process

The core's reading of git's history SHALL be read in flume's own
process, starting no git process: a branch's head, whether a head holds
a commit a start does not, the newest commit at a head touching a path,
as `git log -1` gives it, and whether it is since a start, whether a
path is in a commit since a start, and whether a branch name is valid
(24, 25, C.1; `flumes-reads-start-no-git-process`).

#### Scenario: The history scenarios over git

- **WHEN** the history scenarios run against the reader over scratch repositories
- **THEN** each passes, a head reset to an ancestor of the start holding nothing since it

#### Scenario: The newest commit touching a path is git's

- **WHEN** the test `the_newest_commit_touching_a_path_is_gits` reads a table of scratch histories, a line of commits, a merge whose one side touches the path, a merge whose both sides touch it, a merge that changes it from both parents, and a commit that puts it back as it was, each at each of its heads
- **THEN** the newest commit touching the path, and whether it is since the start, equal what `git log -1 --format=%H <head> -- <path>` and `git merge-base --is-ancestor` give for each case

### Requirement: The default branch read in flume's own process

The repository's default branch SHALL be read in flume's own process,
starting no git process, as the one `origin/HEAD` names in the host's
copy, with no call to a remote, and as the one its common git
directory's `HEAD` names only where it has no `origin`, never a branch
that names no commit. Where `origin/HEAD` is unset, it SHALL be none,
with words saying so (`sluice-host-alone-fetches-and-only-when-an-act-asks`; 20, 132, C.7).

#### Scenario: The default branch is the remote's

- **WHEN** a repository made by `git init --bare`, its `HEAD` naming `master`, a branch never made, is given `origin`, whose default branch is `main`, and is fetched with no `origin/HEAD` set, and its default branch is read, then again once `origin/HEAD` names `origin/main`, then again with `origin` removed, then again with its `HEAD` naming `main`
- **THEN** the first read gives none and runs no `git ls-remote`, leaving `origin/HEAD` unset, the second gives `main`, the third gives none, and the fourth gives `main` (20, 132, C.7)

### Requirement: The repository's origin read in flume's own process

The repository's origin URL SHALL be read in flume's own process,
starting no git process, as `remote.origin.url` holds it in the
repository's configuration, a folder holding a bare repository beside
its worktrees reading the bare repository's, never rewritten by
`url.<base>.insteadOf`; none SHALL be read where the repository has no
`origin` (143, C.7).

#### Scenario: The origin's URL as written

- **WHEN** the history scenarios run against the reader over a scratch repository given the origin `https://user:token@github.com/acme/acme.git`, and again once `origin` is removed
- **THEN** the first read gives that URL as written and the second none (143)

#### Scenario: A rewritten origin read as configured

- **WHEN** a scratch repository's origin is `git@github.com:acme/acme.git` and its configuration rewrites that URL to a bare remote on the host by `url.<bare>.insteadOf`
- **THEN** its origin URL reads `git@github.com:acme/acme.git` (143, C.7)
