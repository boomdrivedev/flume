## MODIFIED Requirements

### Requirement: The default branch read through git

The repository's default branch SHALL be read through `git` as the one
`origin/HEAD` names in the host's copy, with no call to a remote, and as
the one its common git directory's `HEAD` names only where it has no
`origin`, never a branch that names no commit. Where `origin/HEAD` is
unset, it SHALL be none, with words saying so and naming the command
that records it, `git -C <git directory> remote set-head origin
<branch>` (`sluice-host-alone-fetches-and-only-when-an-act-asks`; 20,
132, C.7).

#### Scenario: The default branch is the remote's

- **WHEN** a repository made by `git init --bare`, its `HEAD` naming `master`, a branch never made, is given `origin`, whose default branch is `main`, and is fetched with no `origin/HEAD` set, and its default branch is read, then again once `origin/HEAD` names `origin/main`, then again with `origin` removed, then again with its `HEAD` naming `main`
- **THEN** the first read gives none, with words naming `refs/remotes/origin/HEAD` and the command that records it, `remote set-head origin`, and runs no `git ls-remote`, leaving `origin/HEAD` unset; the second gives `main`; the third gives none, with words saying that its `HEAD` names `master`, which holds no commit; and the fourth gives `main` (20, 132, C.7)

## ADDED Requirements

### Requirement: A launch's fetch records the default branch through git

The record of a repository's default branch SHALL be one `git fetch` of
`origin`, taking each of its branches to `refs/remotes/origin/`, that
sets `origin/HEAD` where it is unset, then the default branch read from
the copy. Where the fetch fails, or sets no `origin/HEAD`, it SHALL be
refused with git's words and the command that records it, the copy's
`origin/HEAD` left unset (`sluice-host-alone-fetches-and-only-when-an-act-asks`;
20, 126).

#### Scenario: A repository made by git init and a push

- **WHEN** a repository made by `git init`, its `main` pushed to an `origin` that counts each call, with no `origin/HEAD`, has its default branch recorded, then its default branch and its binding read 100 times
- **THEN** the record gives `main` with one call to `origin` and leaves `origin/HEAD` naming `origin/main`, and the reads give `main` and the binding at `origin/main` with no call (20, 126)

#### Scenario: Origin out of reach

- **WHEN** such a repository whose `origin` is out of reach has its default branch recorded
- **THEN** it is refused with git's words and `git -C <its git directory> remote set-head origin <branch>`, and `origin/HEAD` stays unset (20, 126)

### Requirement: The record's fetch stops at the family's limit

The fetch that records the default branch SHALL run through the child
call, for weir-bounded's `TRY_FOR` at most, as each call to a remote
does. Past it, the record SHALL be refused with weir-bounded's words
and the command that records it with no call
(`each-process-a-tool-starts-goes-through-weir-residents-child-call`,
`weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`).

#### Scenario: The record's limit

- **WHEN** the unit test `the_record_of_the_default_branch_is_a_call_to_a_remote` records the default branch of a clone whose copy has no `origin/HEAD`, through a child call that records each call
- **THEN** the record gives `main`, its one `git fetch` has the limit `TRY_FOR`, and every other call has no limit
