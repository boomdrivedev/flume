# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A branch goes only when its base holds its work`
- TO: `### Requirement: A branch goes only where remove-branch lets it go`

## MODIFIED Requirements

### Requirement: A branch goes only where remove-branch lets it go

When a place goes, its branch SHALL go through the place seam's
remove-branch, which keeps one with a commit whose change its base lacks;
a branch it keeps SHALL be named once, in the answer to the act that
removed its place, and recorded among the host's own documents with the
place's repository, kind and name, the place and the branch's head. A
branch that remove-branch removes or reads gone SHALL take its record
with it (67; `one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A done round that keeps its branch

- **WHEN** a kind that does not land delivers a report under the place's own folder, is retried with words and delivers a second report by its write time, then is declared done
- **THEN** the place is removed with its folder, no submission is ever made, and the branch holding commits its base lacks is kept and named (S18, 123)

#### Scenario: A kept branch recorded

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied
- **THEN** the branch is kept and named, and the host's record of it, read by the repository and the branch, names the fix's repository, the kind `fix`, its name, its place and the branch's head (67; `one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A removed branch takes its record with it

- **WHEN** a record of a kept branch stands, a place on that branch goes with its base holding each change of it, and the tidy removes the branch
- **THEN** no record of the branch stands (67; `one-live-place-for-each-repository-kind-and-name`)

## ADDED Requirements

### Requirement: The branch of ended work goes at the commit compared

Where a place ended with nothing left to do, its tidy SHALL give remove-branch the commit that the end recorded, and the branch SHALL go where its head is still that commit, whatever commits it holds. A branch at another head, and one whose end recorded no commit, SHALL be judged by its commits as any other. So SHALL the branch of a place that ended in any other way (`a-branch-goes-only-when-its-base-holds-each-change-of-it`).

#### Scenario: A commit made after the end

- **WHEN** a place of a landing kind that holds a conversation ends with nothing left to do, its branch holding commits that add up to no change, a process that runs its session keeps the place, a commit is made on the branch, and the session then ends
- **THEN** the next settle removes the place, and the branch is kept and named with its commits, its record holding the new head

#### Scenario: An end that recorded no commit

- **WHEN** the held end of such a place, kept by an untracked file, names no commit, as an older flume wrote it, and the file is then gone
- **THEN** the next settle removes the place, and the branch is kept and named, since its base lacks its commits

#### Scenario: A dropped place whose commits add up to nothing

- **WHEN** a fix's agent commits a change and then a commit that takes it back, and its caller drops the fix before its stage ends
- **THEN** the place is removed, its end is `over/dropped`, and its branch is kept and named
