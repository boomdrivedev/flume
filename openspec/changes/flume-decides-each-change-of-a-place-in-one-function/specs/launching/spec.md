# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A launch takes up the branch flume kept for its name`
- TO: `### Requirement: A launch takes up the branch that its kind and name give`
- FROM: `### Requirement: A launch over a kept branch names its head or is refused`
- TO: `### Requirement: A launch over a branch that stands names its head or is refused`

## ADDED Requirements

### Requirement: A launch whose branch's earlier submission cannot be read is refused

Where a place's kind lands and the merge queue cannot be read for the last submission of its branch, flume SHALL refuse the launch with the merge queue's words before anything is made, since an earlier place's landing would be taken for the new one's. A merge queue that holds no submission of the branch, and a launch that no merge queue lands, SHALL refuse nothing for it.

#### Scenario: A name used again while the merge queue cannot be read

- **WHEN** the engine's scenario "launching: a name used again after its place landed" launches a fix whose namesake landed, while the merge queue cannot be read and again once it can, and its work is queued
- **THEN** the first launch is refused with the merge queue's words and makes nothing, and the second place stays live with a submission of its own

### Requirement: A launch makes one place and answers without waiting on an agent

A launch SHALL name a repository, a kind, a name and a base, a brief where a stage asks for one, and may carry a priority and recipients; it SHALL resolve its kind to one declaration, the launch's over the repository's over flume's (19). It SHALL make one place on `<prefix>/<name>` at the base's current revision, record it, ready it, and answer once its first stage is started, waiting on its caller, waiting on readiness or waiting for room, never on an agent (2, 6, 8, 9, 70).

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

A launch that names a head SHALL be refused, with nothing made, where no branch of its kind and name stands. A branch that stands with no record that flume kept it SHALL refuse a launch that names no head (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A branch flume did not keep

- **WHEN** the branch `fix/one` stands in the fake repository with no record of a kept branch, and a fix named `one` is launched naming none
- **THEN** the launch is refused naming the branch and its head, nothing is made, and the branch stands at its head (3; `one-live-place-for-each-repository-kind-and-name`)

#### Scenario: No branch to take up

- **WHEN** a fix named `one` is launched naming a head, and no branch `fix/one` stands
- **THEN** the launch is refused naming the head and the branch, no branch is cut, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A launch with an id is one launch

A launch that its caller gave an id SHALL make one place for that id, at whatever moment and however often it is asked. A second ask SHALL make nothing, and SHALL be answered with the place that the id has, or with how it ended, and with each fact of the ask that differs from the first (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: The place stands

- **WHEN** the engine scenario `a_second_ask_answers_with_the_place_that_stands` launches twice with one id
- **THEN** one place is made, and the second answer names it

#### Scenario: The place ended

- **WHEN** the engine scenario `a_second_ask_answers_with_how_it_ended` asks again after the end
- **THEN** nothing is made, and the answer says how the place ended

#### Scenario: Two asks at once

- **WHEN** the engine scenario `two_asks_with_one_id_make_one_place` asks two times at one moment
- **THEN** one place is made

#### Scenario: An ask that differs

- **WHEN** the engine scenario `an_ask_that_differs_changes_nothing` asks again with another name and brief
- **THEN** the first place stands as it was, and the answer names what differs

### Requirement: A refused launch leaves its id free

A launch refused before its events are committed SHALL leave its id free for the next ask. After any end of its place the id SHALL be spent.

#### Scenario: A refused ask

- **WHEN** the engine scenario `a_refused_ask_leaves_its_id_free` launches with an id, is refused, and launches again with it
- **THEN** the second makes its place

### Requirement: An id is for a drive of this host alone

A launch with an id on an attached drive SHALL be refused, since another host can hold the id, and nothing SHALL be made. An id given before the drive was attached SHALL still be found.

#### Scenario: An attached drive

- **WHEN** the engine scenario `an_id_on_an_attached_drive_is_refused` launches with an id on an attached drive
- **THEN** the launch is refused, and nothing is made

#### Scenario: A drive attached later

- **WHEN** the engine scenario `an_id_is_found_after_its_drive_is_attached` attaches the drive after the launch and asks again
- **THEN** the answer names the first place

### Requirement: A launch with an id is finished by flume host

Where flume host stopped while it made the place of a launch with an id, it SHALL finish that place after its start, or end it refused with why where it cannot. So SHALL it finish a base place's fix, and a place whose first stage was started, whether its launch has an id or none. Any other launch with no id SHALL be undone and ended refused (`a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: Finished

- **WHEN** the engine scenario `a_launch_with_an_id_is_finished` leaves a launch half made, and settles
- **THEN** the place is whole, made once, and its first stage starts

#### Scenario: Its first stage started

- **WHEN** the engine scenario `a_making_whose_first_stage_started_is_finished` has the store refuse the last write of a launch with no id, whose agent then commits, and settles, once with flume host started again and once without
- **THEN** the place is whole, its branch holds the commit, and no second agent is opened

#### Scenario: One with no id

- **WHEN** the engine scenario `a_launch_that_died` leaves a launch with no id half made, and settles
- **THEN** the store holds it ended `refused`, and no worktree of it stands

### Requirement: A place's folder stands before its first stage

A launch SHALL make the place's own folder before its first stage starts, and SHALL first remove what stands there of a place that was tidied or whose making was cut off, but never where a place stands.

#### Scenario: A folder with files of an earlier place

- **WHEN** the engine scenario `a_launch_clears_what_stands_at_its_folder` launches over such a folder
- **THEN** the new place's folder holds its own files alone

## MODIFIED Requirements

### Requirement: A recipient a launch names

A recipient the launch names SHALL be a session's name, whether or not a pane holds it, or a role's address of any stream written whole, `<stream>/<role>`, and SHALL be recorded as from the launch, whatever the place's own stream (7, 132, 193).

#### Scenario: Another stream's role named

- **WHEN** a launch in the stream `east` names the recipient `west/planner`, which the scratch source `acme` declares
- **THEN** the place's one recipient is `west/planner`, from the launch

#### Scenario: A role's address and a reader beside it

- **WHEN** a launch names the recipients `madswan/planner` and `boomdrive`, a name no pane holds
- **THEN** status gives the place's recipients `madswan/planner` and `boomdrive`, from the launch, and a retry after the launch leaves them as they were (7, 8)

### Requirement: A launch is refused whole

A launch SHALL be refused, naming why, and SHALL leave no worktree, branch or place that it made, when its place, branch or location already stands, but for a branch that it takes up, when its kind reads a change whose name its base or a live place already holds, or when its base's revision cannot be read. No refusal SHALL remove or rename a branch that the launch did not make, and no launch SHALL be refused for want of room (3, 9, 70).

#### Scenario: Two launches of one place at once

- **WHEN** two launches of one repository, kind and name run at once over one fake store
- **THEN** one place is made and the other launch is refused naming it (S11, 3, 75)

#### Scenario: Two take-ups of one kept branch at once

- **WHEN** two launches of one repository, kind and name, each naming the head of the branch that flume kept for them, run at once over one fake store
- **THEN** one place is made on that branch at that head, the other launch is refused naming it, and the branch stands at its head (3, 75; `one-live-place-for-each-repository-kind-and-name`)

### Requirement: A launch takes up the branch that its kind and name give

A launch that names a head SHALL take up the branch that its kind and name give where the branch stands at that head, whoever made the branch: the place SHALL be a worktree on that branch at that head, holding the change the branch holds, no branch cut, and the record of a kept branch SHALL go where there is one. The place SHALL run its kind from its first stage as any launch's place does (`one-live-place-for-each-repository-kind-and-name`).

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

A launch whose branch stands SHALL be refused where it names a head that is not the branch's head now, and where it names none. The refusal SHALL name the branch and its head, and SHALL leave the branch, its record and everything else as they stood (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: No head named

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied, and a fix of the same repository and name is launched naming no head
- **THEN** the launch is refused naming `fix/<name>` and its head, no place, worktree or branch is made, the branch stands at its head, and its record stands (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A head the branch no longer holds

- **WHEN** a fix's branch is kept at one commit, a commit is then made on the branch, and a fix of the same repository and name is launched naming the first commit
- **THEN** the launch is refused naming the branch and the head it stands at now, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A place keeps its drive

A place SHALL keep the drive its launch gave it for its whole life, and nothing after the launch SHALL change it. A launch that names no drive SHALL make a place of `local`.

#### Scenario: The drive after a restart

- **WHEN** a fix is launched over the fakes naming an attached drive, the fake host's attachments then name no drive, and a core built afresh over the same held state starts its next stage
- **THEN** the stage's `StageStarted` is committed in the fake store of the place's drive

#### Scenario: A place of local

- **WHEN** a fix is launched over the fakes naming no drive
- **THEN** status gives its drive as `local`

### Requirement: A launch carries parameters

A launch MAY give parameters, a caller's text. flume SHALL keep them whole in the place's own folder as `params` before its first stage starts, read and rewrite no word of them, and let them go with the folder at the tidy. A kind with no command stage SHALL be launched with parameters or without (`a-launch-carries-parameters-that-flume-never-reads`, `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).

#### Scenario: Parameters kept whole

- **WHEN** update@1 is launched with parameters that hold quotes, `{{brief}}`, `$HOME` and a line that is not JSON
- **THEN** the fake store holds the place's `params` file with that text byte for byte, and no event of the place holds any of it

#### Scenario: A kind with no command stage

- **WHEN** fix@1 is launched with no parameters, and again under another name with parameters
- **THEN** both launches are taken, and only the second place's folder holds `params`

#### Scenario: A launch refused after its parameters were read

- **WHEN** update@1 is launched with parameters on a repository whose binding names no merge queue
- **THEN** the launch is refused, and the fake store holds no `params` file and no folder of the place

### Requirement: A place keeps its address and its starts take its tables

A place SHALL keep the address its launch read. Its stream SHALL take
the host's selectors for that address at its launch, and its starts'
settings and its label the host's tables and selectors for it as the
configuration stands at each, a place held with no address taking its
folder's (8, 32, 143, 180).

#### Scenario: Its starts take the address's tables

- **WHEN** a place launched in a repository whose address is `acme/acme` starts its stage, the host giving `[repos."acme/acme".kinds.chore.agents] model = "haiku"` and a selector of `match = { repository = "acme/acme", kind = "chore" }` with `label = "construction"`
- **THEN** its agent starts with the model `haiku` from `host-repository`, and the place's label is `construction` from `host-repository-kind` (32, 180)

#### Scenario: A place held with no address

- **WHEN** a place launched in a repository with no origin, so its record has no address, starts its stage once the repository's origin is `git@github.com:acme/acme.git`, the host giving its folder's `[repos."<folder>".kinds.chore.agents] model = "opus"` and `[repos."acme/acme".kinds.chore.agents] model = "haiku"`
- **THEN** its agent starts with the model `opus` from `host-repository` (32)

#### Scenario: A launch over git

- **WHEN** a launch runs in a scratch clone whose origin is `git@github.com:acme/acme.git`, fetched from a bare remote on the host by `url.<bare>.insteadOf`, the host declaring `work` and giving a selector of `match = { repository = "acme/acme" }` with `stream = "work"`
- **THEN** the place runs in `work` from `host-repository` and `flume status --json` gives its address `acme/acme` (56, 143)

## REMOVED Requirements

### Requirement: A launch makes one place and answers

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "A launch makes one place and answers without waiting on an agent".

### Requirement: A head no kept branch has refuses the launch

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "A head with no branch refuses the launch".
