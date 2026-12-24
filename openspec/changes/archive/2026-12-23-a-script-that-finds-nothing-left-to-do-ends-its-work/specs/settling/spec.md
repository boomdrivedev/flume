# Spec Delta

## ADDED Requirements

### Requirement: A landing place with no change ends in place of its submission

Where a landing place would be submitted, due or by a retry, and the files at its head are those of the base's revision that it last took in, flume SHALL make its work over as `done` and submit nothing. A change SHALL be read by content, never by commits. A base place, a place whose own entry is open in the queue, and one whose files cannot be compared SHALL be submitted as before (`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: A script with nothing to do

- **WHEN** update@1 reads its move's exit 4 to `passed`, and the move exits 4 with nothing committed
- **THEN** the place's work is over as `done`, no agent opens, the merge queue is asked for no submission, the store holds `PlaceEnded` `done`, and the worktree and the branch are removed

#### Scenario: Commits that add up to nothing

- **WHEN** a fix's agent commits a change and then a commit that takes it back, and its stage delivers
- **THEN** the place's work is over as `done` with nothing submitted, and its branch is kept and named

#### Scenario: The base moved on

- **WHEN** a place changed nothing, and its base gained a commit that the place never took in
- **THEN** the place's work is over as `done` with nothing submitted

#### Scenario: The base's own change taken in

- **WHEN** a place holds a change of one file, and merged a newer revision of its base that changed another
- **THEN** the place is submitted

#### Scenario: A submission on hold

- **WHEN** the launch holds the submission of a place that changed nothing, and its caller then retries naming the submission
- **THEN** the place's work is not over before the retry, and is over as `done` after it, with nothing submitted

#### Scenario: Files that cannot be compared

- **WHEN** git's history cannot give the files at the place's head
- **THEN** the place is submitted

#### Scenario: A store that refuses the end

- **WHEN** the fake drive store refuses the end of a place that changed nothing, and then takes events again
- **THEN** the place stays live with nothing submitted, and the next settle makes its work over as `done`, once

### Requirement: A script that merged its base and left no change ends its place

Where a command took in the base's revision that its place conflicted with, and the files at the head are then that revision's own, the place SHALL end as one with no change, though its branch holds commits its base lacks. Where a change is still in the files, the place SHALL be submitted. The branch SHALL be kept as any whose commits its base lacks (`no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`).

#### Scenario: Two quick versions of one tool

- **WHEN** two places of update@1 each commit a version of one pin, the newer lands first, the older conflicts and its move runs again; the move merges the revision that the conflict was tested against, takes that revision's side, commits the merge and exits 4, which the kind reads to `passed`, while the copy's `origin/<base>` still lags behind that revision
- **THEN** the older place's work is over as `done`, the merge queue got one submission of it and no second, no agent opened, and its branch is kept and named

#### Scenario: An agent's repair is still in the files

- **WHEN** the older place's branch also holds an agent's repair of another file, and its move merges, takes the revision's side of the pin, commits and exits 4
- **THEN** the files differ from the revision's, and the place is submitted again at its head

## MODIFIED Requirements

### Requirement: A landing kind's place is submitted at its head

Once a landing kind's last stage has delivered and its agent has ended,
a settle SHALL submit the place's own branch at its head to its base
through the merge queue seam, holding no wait on the verdict, unless the
launch holds the submission, the place holds no change against its base
or the place's work is over. A landed place
SHALL be tidied by flume, the merge queue removing nothing of it. A kind
that does not land SHALL never reach the merge queue (66, 111, 113).

#### Scenario: A fix lands and the merge queue removes it

- **WHEN** a fix's code stage delivers, its agent goes quiet, the place is submitted, and the fake merge queue lands it
- **THEN** the merge queue removes nothing; the next settle collects the landing, and flume removes the place through the place seam and its branch when it holds nothing its base lacks, and keeps no held state of it (S1, 66, 67, 113)

#### Scenario: A landing before flume submits

- **WHEN** a held submission's place is landed by a hand's submission of its own branch
- **THEN** the core reads the work over, never makes the held submission, and tidies the place (S30, 63)

#### Scenario: Another place's landing

- **WHEN** a place's work reaches its base inside another place's landing
- **THEN** the place stays and its next stage waits on its caller (S8, 63)
