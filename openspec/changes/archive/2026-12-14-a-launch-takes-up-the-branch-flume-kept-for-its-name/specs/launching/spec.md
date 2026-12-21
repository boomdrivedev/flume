## MODIFIED Requirements

### Requirement: A launch is refused whole

A launch SHALL be refused, naming why, and SHALL leave no worktree,
branch or held state that it made, when its place, branch or location
already stands, but for a kept branch that it takes up, when its kind
reads a change whose name its base or a live place already holds, or
when its base's revision cannot be read. No refusal SHALL remove or move
a branch that the launch did not make, and no launch SHALL be refused
for want of room (3, 9, 70).

#### Scenario: Two launches of one place at once

- **WHEN** two launches of one repository, kind and name run at once over one fake store
- **THEN** one place is made and the other launch is refused naming it (S11, 3, 75)

#### Scenario: Two take-ups of one kept branch at once

- **WHEN** two launches of one repository, kind and name, each naming the head of the branch that flume kept for them, run at once over one fake store
- **THEN** one place is made on that branch at that head, the other launch is refused naming it, and the branch stands at its head (3, 75; `one-live-place-for-each-repository-kind-and-name`)

## ADDED Requirements

### Requirement: A launch takes up the branch flume kept for its name

Where a launch's branch stands and flume's record of a kept branch names
that branch with the launch's repository, kind and name, a launch that
names the branch's head SHALL take the branch up: its place SHALL be a
worktree on that branch at that head, holding the change the branch
holds, no branch cut, and the record SHALL go. The place SHALL run its
kind from its first stage as any launch's place does
(`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A kept branch taken up at its head

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied, and a fix of the same repository and name is launched naming that branch's head
- **THEN** the fake place takes the branch up at that head and cuts no branch, the place's first stage starts, and no record of the kept branch stands (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A kept branch taken up again

- **WHEN** a place that took up a kept branch commits on it, is dropped and tidied, and a launch of the same repository, kind and name names the branch's new head
- **THEN** the tidy keeps the branch and records it at its new head, and the launch takes it up at that head (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A launch over a kept branch names its head or is refused

A launch whose branch flume kept for its repository, kind and name SHALL
be refused where it names no head, or names a head that is not the
branch's head now. The refusal SHALL name the kept branch and its head,
and SHALL leave the branch, its record and everything else as they
stood (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: No head named

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied, and a fix of the same repository and name is launched naming no head
- **THEN** the launch is refused naming `fix/<name>` and its head, no held state, worktree or branch is made, the branch stands at its head, and its record stands (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A head the branch no longer holds

- **WHEN** a fix's branch is kept at one commit, a commit is then made on the branch, and a fix of the same repository and name is launched naming the first commit
- **THEN** the launch is refused naming the branch and the head it stands at now, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A head no kept branch has refuses the launch

A launch that names a head SHALL be refused, with nothing made, where
its branch does not stand, or stands with no record that flume kept it
for the launch's repository, kind and name. A branch that stands with
no such record SHALL refuse a launch that names no head as before
(`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A branch flume did not keep

- **WHEN** the branch `fix/one` stands in the fake repository with no record of a kept branch, and a fix named `one` is launched naming that branch's head, and then naming none
- **THEN** the first launch is refused naming the branch and that flume kept it for no place of the fix `one`, the second is refused naming the branch as existing, nothing is made, and the branch stands at its head (3; `one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A kept branch of another name

- **WHEN** flume's record names the branch `fix/one` kept for the chore `one`, and a fix named `one` is launched naming that branch's head
- **THEN** the launch is refused naming the branch and that flume kept it for no place of the fix `one`, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: No branch to take up

- **WHEN** a fix named `one` is launched naming a head, and no branch `fix/one` stands
- **THEN** the launch is refused naming the head and the branch, no branch is cut, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)
