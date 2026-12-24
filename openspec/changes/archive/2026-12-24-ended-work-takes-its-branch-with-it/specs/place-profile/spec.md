# Spec Delta

## MODIFIED Requirements

### Requirement: A place is a plain git worktree

The place profile SHALL make a place by `git worktree add -b
<prefix>/<name> <location> <revision>` at the location it gives the
place with no hook run, read it in flume's own process with no git
process, remove it by the teardown it was handed and `git worktree
remove` with no force, and judge its branch by `git cherry` against the
base, removing it by `git branch -D` where that names no commit; every
operation all or nothing (78 to 83, C.1;
`flumes-reads-start-no-git-process`).

#### Scenario: Seam scenarios over the profile

- **WHEN** the place seam's scenarios run against the profile over scratch repositories
- **THEN** each passes: make touches no branch or location that exists, and each operation is all or nothing (83)

#### Scenario: An untracked file and a failed teardown

- **WHEN** one place holds a file neither committed nor ignored and another's teardown step fails
- **THEN** both are kept, naming the file and the step (S10)

#### Scenario: A branch with a commit its base lacks

- **WHEN** a dropped place's branch holds a commit whose change its base lacks, and another's commit was cherry-picked onto the base
- **THEN** the first branch is kept naming the commit, and the second deleted (67, S9)

#### Scenario: A place's work is what git status names

- **WHEN** the test `a_places_work_is_what_git_status_names` reads a table of places, one holding a staged file, one a changed file, one a renamed file, one a deleted file, one a file in conflict, one an untracked file in a new folder and an ignored file, one at a detached head, and one locked with words and one locked with none
- **THEN** each read gives the branch, the head, the uncommitted and untracked paths that `git status --porcelain=v2 --branch --untracked-files=all` gives in it, never the ignored file, and the lock's words, `locked` where the lock gives none

## ADDED Requirements

### Requirement: A branch at the commit its work ended at goes with no judgement

Where the place profile's remove-branch is given a commit and the branch's head, read in flume's own process, is that commit, the profile SHALL remove the branch by `git branch -D` and run no `git cherry`. A branch that git refuses to delete, such as one that a worktree has checked out, SHALL be kept (`a-branch-goes-only-when-its-base-holds-each-change-of-it`, `flumes-reads-start-no-git-process`).

#### Scenario: The branch made again from the commit

- **WHEN** the test `a_branch_of_ended_work_is_made_again_from_its_commit` removes a place whose branch holds a commit that its base lacks, has remove-branch remove the branch at that commit, and then runs `git branch` with the branch's name and that commit
- **THEN** the branch is gone after remove-branch, and the branch made again stands at that commit and holds its file

#### Scenario: A branch checked out elsewhere

- **WHEN** the test `a_branch_of_ended_work_checked_out_elsewhere_is_kept` removes a place, checks its branch out in another worktree, and asks remove-branch at the branch's head
- **THEN** the branch is kept, and stands at its head
