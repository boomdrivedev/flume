## MODIFIED Requirements

### Requirement: Git's history records the default branch for a launch alone

Git's history SHALL give the record of a repository's default branch: a
call to `origin` that a launch alone makes, never an offer's decision,
and only where the copy names none, after which the default branch
reads from the copy with no call. It SHALL be refused, naming the
remote's words and the command that records it, where `origin` is out
of reach. The count of the calls to a remote SHALL count each record
(`a-host-fetches-only-for-an-act-even-under-load`; 20, 126).

#### Scenario: The history's record

- **WHEN** the history scenarios give a repository whose `origin` holds the made default branch and whose copy names none, record its default branch, then read it, then make its copy name none again with `origin` out of reach and record it
- **THEN** the first read before the record gives none, the record gives the made default branch, the read after it gives the same, and the last record is refused naming `remote set-head origin` while the read gives none, against the fake history and against git (20, 126)

#### Scenario: The calls of a launch over a copy with no default branch

- **WHEN** 100 decisions of an offer naming no base into a stream with no room run over the fakes in a repository whose copy names no default branch, then a fix is launched there, then 100 rounds of a settle, a status of every place and a decision run, six seconds of the fake host's clock apart, then a second fix is launched there
- **THEN** the fakes log one `record_default_branch`, at the first launch, and none for the decisions, the rounds or the second launch

## ADDED Requirements

### Requirement: Git's history names a branch the copy holds

Git's history SHALL give a branch the host's copy names, with no call to a remote and no git process: the branch the repository's own `HEAD` names where it or origin's copy of it holds a commit, else the first by name of origin's branches the copy holds, else the first of its own, and none where it holds no branch (`flumes-reads-start-no-git-process`; 20).

#### Scenario: The history scenarios of a named branch

- **WHEN** the history scenario "a branch the copy names" runs over the fakes and over git, reading a repository whose copy names no default branch of `origin`
- **THEN** the default branch is none and the named branch is the one the repository was made with, `main`

#### Scenario: A bare clone whose HEAD names no branch it holds

- **WHEN** the unit test `a_named_branch_is_heads_else_origins_first` reads a bare clone made by `git init --bare` and a fetch of `main` and `train`, its `HEAD` naming `master`, then names `train` as its `HEAD`, then reads a bare repository that holds no branch
- **THEN** the clone names `main`, then `train`, and the empty repository names none

### Requirement: The kinds seam reads a binding at a named branch

The kinds seam SHALL give a repository's binding at a named branch as the host's copy holds it, `origin/<branch>` as the last fetch left it, else the repository's own branch, with no call to a remote; a profile that reads none SHALL refuse (`flumes-reads-start-no-git-process`; 20).

#### Scenario: A binding at a branch the copy names

- **WHEN** the test `the_binding_is_read_at_a_branch_the_copy_names` reads the binding of a clone whose copy names no default branch of `origin`, which is out of reach, at its default branch, then at `main`
- **THEN** the first read is refused naming no default branch, the second gives origin's `main`'s binding as the copy holds it, and the tracking ref does not move
