## MODIFIED Requirements

### Requirement: The default branch read through git

The repository's default branch SHALL be read through `git` as the one
`origin/HEAD` names in the host's copy, with no call to a remote, and as
the one its common git directory's `HEAD` names only where it has no
`origin`, never a branch that names no commit. Where `origin/HEAD` is
unset, it SHALL be none, with words saying so
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 20, 132, C.7).

#### Scenario: The default branch is the remote's

- **WHEN** a repository made by `git init --bare`, its `HEAD` naming `master`, a branch never made, is given `origin`, whose default branch is `main`, and is fetched with no `origin/HEAD` set, and its default branch is read, then again once `origin/HEAD` names `origin/main`, then again with `origin` removed, then again with its `HEAD` naming `main`
- **THEN** the first read gives none and runs no `git ls-remote`, leaving `origin/HEAD` unset, the second gives `main`, the third gives none, and the fourth gives `main` (20, 132, C.7)
