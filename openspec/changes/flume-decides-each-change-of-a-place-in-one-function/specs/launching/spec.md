# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A launch takes up the branch flume kept for its name`
- TO: `### Requirement: A launch takes up the branch that its kind and name give`
- FROM: `### Requirement: A launch over a kept branch names its head or is refused`
- TO: `### Requirement: A launch over a branch that stands names its head or is refused`

## ADDED Requirements

### Requirement: A launch goes on from the branch of its own unit

A launch of the drive that names no head SHALL take up a branch that flume kept for its own launch, or for an earlier launch of its unit, at the head where the branch stands. A launch that knows no unit SHALL take only its own launch's branch for its own (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: The branch of the launch's own unit

- **WHEN** the engine scenario `a_launch_goes_on_from_its_own_units_branch` drops a place of a launch of the drive with a commit that its base lacks, and then brings the same launch at its next lease, and in a second run another launch that names the same unit
- **THEN** each new place takes the branch up at its head with no head named, and starts at its kind's first stage (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A kept branch of a unit that ended moves aside

Where a launch of the drive names a unit and no head, and flume kept the branch of its kind and name for another unit or another bolt, flume SHALL rename that branch to `<branch>--<launch>-<lease number>` of the launch it was kept for, with every commit and with its record, and SHALL make the new place from its base. The launch's answer SHALL name the moved branch and its head (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A new unit of an old name

- **WHEN** the engine scenario `a_kept_branch_of_an_ended_unit_moves_aside` keeps `change/rows` for a dropped place of one unit, and launches the change `rows` for another unit with no head named
- **THEN** the old branch stands under its new name at the same head, its record names it so, the new place's branch is cut from the base, and the answer names the moved branch and its head

#### Scenario: A stop in the middle

- **WHEN** the test `a_branch_moved_aside_is_moved_once` stops flume host after the rename and before the worktree is made, and starts it again
- **THEN** the branch is renamed once, no commit is lost, and the place is made

### Requirement: A base place's branch moves aside by the merge queue alone

flume SHALL ask the merge queue seam to rename a base place's kept branch. Where the merge queue cannot, flume SHALL refuse the launch, naming the branch and its head (`a-base-places-branch-is-the-merge-queues-to-make-and-close`).

#### Scenario: A merge queue that renames nothing

- **WHEN** the engine scenario `a_base_places_kept_branch_that_cannot_move_refuses` launches a base place for another bolt over a kept `train/spring`, and the fake merge queue renames no branch
- **THEN** the launch is refused naming `train/spring` and its head, and the branch stands as it was

### Requirement: A launch makes one place and answers without waiting on an agent

A launch SHALL name a repository, a kind, a name and a base, a brief
where a stage asks for one, and may carry a priority and recipients; it SHALL resolve its kind to one declaration,
the launch's over the repository's over flume's (19). It SHALL make one
place on `<prefix>/<name>` at the base's current revision, record it,
ready it, and answer once its first stage is started, waiting on its caller, waiting
on readiness or waiting for room, never on an agent (2, 6, 8, 9, 70).

#### Scenario: A fix launched

- **WHEN** a fix is launched on a repository whose fakes bind a merge queue, with a brief
- **THEN** one place is made on `fix/<name>` at the merge queue's base revision, its readiness runs, its code stage's agent is started, and the answer gives the place with the stage started and its agent state unknown (S1, 2, 6, 35)

#### Scenario: A first stage that its kind has wait

- **WHEN** a launch's kind has its first stage wait for its caller
- **THEN** the place is made and readied, no agent is started, and the place waits on its caller to retry the stage (47, 130)

#### Scenario: A launch on a full host

- **WHEN** a launch with priority 5 finds the host at its bound
- **THEN** the place is made and readied, its first stage waits for room, and the answer gives its priority and its place in the queue (70)

### Requirement: A head with no branch refuses the launch

A launch that names a head SHALL be refused, with nothing made, where
no branch of its kind and name stands. A branch that stands with no
record that flume kept it SHALL refuse a launch that names no head
(`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A branch flume did not keep

- **WHEN** the branch `fix/one` stands in the fake repository with no record of a kept branch, and a fix named `one` is launched naming none
- **THEN** the launch is refused naming the branch and its head, nothing is made, and the branch stands at its head (3; `one-live-place-for-each-repository-kind-and-name`)

#### Scenario: No branch to take up

- **WHEN** a fix named `one` is launched naming a head, and no branch `fix/one` stands
- **THEN** the launch is refused naming the head and the branch, no branch is cut, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)

## MODIFIED Requirements

### Requirement: A recipient a launch names

A recipient the launch names SHALL be a session's name, whether or not
a pane holds it, or a role's address of any stream written whole,
`<stream>/<role>`, and SHALL be recorded as from the launch, whatever
the place's own stream (7, 132, 193).

#### Scenario: Another stream's role named

- **WHEN** a launch in the stream `east` names the recipient `west/planner`, which the scratch source `acme` declares
- **THEN** the place's one recipient is `west/planner`, from the launch

#### Scenario: A role's address and a reader beside it

- **WHEN** a launch names the recipients `madswan/planner` and `boomdrive`, a name no pane holds
- **THEN** status gives the place's recipients `madswan/planner` and `boomdrive`, from the launch, and a retry after the launch leaves them as they were (7, 8)

### Requirement: A launch is refused whole

A launch SHALL be refused, naming why, and SHALL leave no worktree,
branch or held state that it made, when its place, branch or location
already stands, but for a branch that it takes up or a kept branch that it moves
aside, when its kind
reads a change whose name its base or a live place already holds, or
when its base's revision cannot be read. No refusal SHALL remove or rename
a branch that the launch did not make, and no launch SHALL be refused
for want of room (3, 9, 70).

#### Scenario: Two launches of one place at once

- **WHEN** two launches of one repository, kind and name run at once over one fake store
- **THEN** one place is made and the other launch is refused naming it (S11, 3, 75)

#### Scenario: Two take-ups of one kept branch at once

- **WHEN** two launches of one repository, kind and name, each naming the head of the branch that flume kept for them, run at once over one fake store
- **THEN** one place is made on that branch at that head, the other launch is refused naming it, and the branch stands at its head (3, 75; `one-live-place-for-each-repository-kind-and-name`)

### Requirement: A launch takes up the branch that its kind and name give

A launch that names a head SHALL take up the branch that its kind and
name give where the branch stands at that head, whoever made the branch: the place SHALL be a
worktree on that branch at that head, holding the change the branch
holds, no branch cut, and the record of a kept branch SHALL go where there is one. The place SHALL run its
kind from its first stage as any launch's place does
(`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A kept branch taken up at its head

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied, and a fix of the same repository and name is launched naming that branch's head
- **THEN** the fake place takes the branch up at that head and cuts no branch, the place's first stage starts, and no record of the kept branch stands (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A kept branch taken up again

- **WHEN** a place that took up a kept branch commits on it, is dropped and tidied, and a launch of the same repository, kind and name names the branch's new head
- **THEN** the tidy keeps the branch and records it at its new head, and the launch takes it up at that head (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A branch made by git alone

- **WHEN** the engine scenario `a_branch_made_by_git_alone_taken_up_at_its_head` makes `fix/one` by git in a repository with no record of it, and launches a fix named `one` naming that branch's head
- **THEN** the place stands on that branch at that head, and its first stage starts (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A launch over a branch that stands names its head or is refused

A launch whose branch stands SHALL be refused where it names a head that
is not the branch's head now, and where it names none and neither takes
the branch up as its own unit's nor moves it aside. The refusal
SHALL name the branch and its head,
and SHALL leave the branch, its record and everything else as they
stood (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: No head named

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied, and a fix of the same repository and name is launched naming no head
- **THEN** the launch is refused naming `fix/<name>` and its head, no held state, worktree or branch is made, the branch stands at its head, and its record stands (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A head the branch no longer holds

- **WHEN** a fix's branch is kept at one commit, a commit is then made on the branch, and a fix of the same repository and name is launched naming the first commit
- **THEN** the launch is refused naming the branch and the head it stands at now, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)

## REMOVED Requirements

### Requirement: A launch makes one place and answers

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "A launch makes one place and answers without waiting on an agent".

### Requirement: A head no kept branch has refuses the launch

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "A head with no branch refuses the launch".
