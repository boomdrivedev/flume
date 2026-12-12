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
- **THEN** the first read gives none, with words naming `refs/remotes/origin/HEAD` and saying that a fetch sets it, and runs no `git ls-remote`, leaving `origin/HEAD` unset; the second gives `main`; the third gives none, with words saying that its `HEAD` names `master`, which holds no commit; and the fourth gives `main` (20, 132, C.7)

## ADDED Requirements

### Requirement: The branch at origin as the copy holds it

The history SHALL give a branch at `origin` as the host's copy holds it,
`refs/remotes/origin/<branch>` as the last fetch left it, with no call
to a remote: none where the repository has no `origin`, and lacking
where the copy holds no such branch. A read that is no act, as an
offer's decision, SHALL read origin's branch this way
(`sluice-host-alone-fetches-and-only-when-an-act-asks`,
`a-host-fetches-only-for-an-act-even-under-load`; 9, 126).

#### Scenario: The history scenarios of the held branch

- **WHEN** the history scenario "a branch at origin as the host's copy holds it" runs over the fakes and over git, reading a repository with no `origin`, then a branch that a fetch read at `origin`, then a branch the copy holds none of
- **THEN** the first is none, the second the revision the fetch left, and the third lacking

#### Scenario: A branch no fetch brought, and origin out of reach

- **WHEN** the unit test `the_branch_at_origin_held_is_the_copys` gives a repository an `origin` two commits ahead and reads the branch as the copy holds it, fetches it, makes `origin` unreachable and reads it again
- **THEN** the first read is lacking, and the second gives the revision the fetch left

#### Scenario: The held branch read with no call

- **WHEN** the test `reads_of_status_settles_wakes_and_offers_call_no_remote` reads `main` at `origin` as the copy holds it 100 times in each of three clones whose `origin` counts each `upload-pack`, one of them with `origin` out of reach
- **THEN** `origin` answers no call, and the clone with its `origin/HEAD` and the clone whose `origin` is out of reach each give `main` as their fetch left it
