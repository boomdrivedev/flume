# tidying Specification

## Purpose
Removing a place whose work is over through its repository's teardown,
and keeping a place or a branch that holds what must not be lost (I4;
16, 62 to 68).

## Requirements

### Requirement: Only what is over, with no agent live

A tidy SHALL remove only places flume made, whose work is over and whose
agent has stopped, through the place seam's remove, which runs the
repository's teardown; and SHALL end every agent flume started in a
place it removes (16, 63, 64, 66).

#### Scenario: A place whose work is not over

- **WHEN** a tidy is asked of a place whose stages still run
- **THEN** the fake place records no remove and the answer names the place as not over

### Requirement: A place that holds work is kept

A tidy SHALL keep a place that the place seam reads as holding a change
not committed, a file neither committed nor ignored, or a lock, naming
what it holds; and SHALL keep a place whose teardown fails, naming the
failed step (65, 66).

#### Scenario: An untracked file and a failed teardown

- **WHEN** one place's read names a file neither committed nor ignored, and another's remove fails at a teardown step
- **THEN** both are kept, status names the file for the first and the step for the second (S10)

#### Scenario: A failed release of runs and ports

- **WHEN** the engine scenario `submitters: a failed release of runs and ports keeps the place` has the teardown's `sluice release` fail for a dropped fix, then pass
- **THEN** the first tidy keeps the place, naming `sluice release` and its words, and the next one removes it (`flume-releases-what-the-merge-queue-holds-for-a-place-before-it-removes-it`)

### Requirement: Only a place that its repository made ready goes through its teardown

The removal of a place that its repository made ready, all of it or a part, SHALL run the repository's teardown. The removal of any other SHALL run no command of the repository: the merge queue lets go of the ports and runs that it holds for the place, and one that does not SHALL keep the place, named with the step. The place's events SHALL say which it is, not its kind (`flume-removes-a-place-through-its-repositorys-teardown@0cc162608e94`).

#### Scenario: A teardown that would fail, and a hold that stays

- **WHEN** the engine scenarios `commands alone: a_removal_runs_no_teardown` and `a_release_that_fails_keeps_the_place` drop a place of commands alone in a repository whose teardown fails, and another whose merge queue does not let go of its hold
- **THEN** the first place is removed with no teardown run, and the second is kept with the step and its words until its hold is let go

#### Scenario: A place of commands alone that an earlier flume set up

- **WHEN** the engine scenario `commands alone: a_place_that_was_set_up_is_torn_down` drops a place of commands alone whose setup an earlier flume ran and which failed, as it stands and after a retry that set nothing up
- **THEN** each is removed through its repository's teardown

#### Scenario: A launch that died before its setup

- **WHEN** the engine scenario `commands alone: a_place_never_set_up_is_not_torn_down` settles the place of a fix whose launch died once its worktree stood, in a repository whose teardown fails
- **THEN** the place is removed, the merge queue lets go of its hold, and no teardown runs

### Requirement: A tidy reads git itself and never the kept status

Before flume removes a worktree or a branch, the tidy SHALL read the place's tree and judge its branch there and then, through the place seam. It SHALL NOT go by the status that `flume host` keeps, which can be older than what git holds (`flume-host-answers-status-from-the-status-it-keeps`, `a-branch-goes-only-when-its-base-holds-each-change-of-it`, `flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them`).

#### Scenario: A file made after the status was read

- **WHEN** the same test puts another file in a landed place with no word of it, and settles it
- **THEN** the place stays, and its held state names that file

### Requirement: A commit made after the landing keeps the place

A tidy SHALL keep a landed place, its worktree and its branch, where the branch stands at another head than the one that landed, as the merge queue's record gives it, and the base lacks a change of it. It SHALL name the commit. Once the base holds the change, the next settle SHALL remove the place (`a-branch-goes-only-when-its-base-holds-each-change-of-it`).

#### Scenario: A commit by hand after the landing

- **WHEN** the unit test `a_tidy_reads_git_itself_and_never_the_kept_status` commits by hand in a landed place whose kept status has the old head, takes away the file that kept the place, and settles it, and later has the base hold the commit's change and settles it again
- **THEN** the first settle keeps the worktree and the branch and names the commit, while a landed place with no such commit goes, and the second removes both

### Requirement: A branch goes only where remove-branch lets it go

When a place goes, its branch SHALL go through the place seam's remove-branch, which keeps one with a commit whose change its base lacks; a branch it keeps SHALL be named once, in the answer to the act that removed its place, and recorded in the store of the host with the place's repository, kind and name, the place and the branch's head. A branch that remove-branch removes or reads gone SHALL take its record with it (67; `one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A done round that keeps its branch

- **WHEN** a kind that does not land, its last stage manual, delivers a report under the place's own folder, is retried with words and delivers a second report by its write time, then is declared done
- **THEN** the place is removed with its folder, no submission is ever made, and the branch holding commits its base lacks is kept and named (S18, 123)

#### Scenario: A kept branch recorded

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied
- **THEN** the branch is kept and named, and the host's record of it, read by the repository and the branch, names the fix's repository, the kind `fix`, its name, its place and the branch's head (67; `one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A removed branch takes its record with it

- **WHEN** a record of a kept branch stands, a place on that branch goes with its base holding each change of it, and the tidy removes the branch
- **THEN** no record of the branch stands (67; `one-live-place-for-each-repository-kind-and-name`)

### Requirement: The branch of a launch granted again stays

The branch of a dropped place whose launch the drive offers at a newer lease SHALL be kept and recorded, whatever its base holds (`a-launch-granted-again-starts-from-its-base`).

#### Scenario: A fix whose launch is offered again

- **WHEN** the engine scenario `a_newer_lease_goes_on_from_a_kept_branch` offers a fix's launch at lease 2
- **THEN** the old place goes with no branch removal asked of the place seam, and the new one stands on the branch

### Requirement: A branch that git does not delete is said once and tried again

Where a branch may go and git refuses to delete it, the place SHALL stay held with its worktree gone. Its status and one line of flume's log SHALL say that the branch stays and give git's words, cleaned of secrets. Each later settle SHALL try again, and the log SHALL say nothing more while the words are the same. A branch that is gone already SHALL be no failure (`no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name`, `no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A branch that git does not delete

- **WHEN** a fix lands, git refuses to delete its branch over several settles with words that hold a token and then the secret of a start, then with other words that hold the two the other way around, and then deletes it
- **THEN** status gives each cause in git's words with `<secret>` in place of each of the two, the log holds one line for each cause, and the settle after git deletes the branch removes the place

### Requirement: Each secret in a tool's words is hidden

In a tool's words that flume's log or a status gives, `<secret>` SHALL stand in place of each secret, whatever its kind, the order the secrets stand in and how often each stands there: the secret of a start, and a value with the form of a credential. All else SHALL stay as the tool said it, each path among it. Words in which a secret would still be found SHALL be hidden whole (`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: Secrets of each kind, in each order

- **WHEN** the unit test `each_secret_is_hidden_whatever_its_kind_and_order` gives words that hold a token and a start's secret, and two starts' secrets, each pair in both orders
- **THEN** no secret is left, the rest stands as it was, and the first secret found is the one that stands first

### Requirement: Nothing removed while over cannot be read

A tidy SHALL remove nothing while the merge queue seam cannot be read
for a place whose kind lands (68).

#### Scenario: The merge queue unreadable

- **WHEN** the fake merge queue answers that it could not be read
- **THEN** no place is removed and status names what could not be read

### Requirement: A place whose conversation a process runs is kept

A tidy SHALL keep a place whose kind holds a conversation while the
agent profile's live answers that a process runs the conversation of
its last conversation start, or cannot read whether one does, naming
each process as `kept while its session runs`; the next tidy after the
process ends SHALL remove it as any place (64, 207; core.18).

#### Scenario: A dropped place whose session a person runs

- **WHEN** a place whose talk is lost is dropped while its session is scripted live, then the session ends and the place is tidied again
- **THEN** the first tidy keeps it naming the process, and the fake place records a remove only at the second (64, 207, S117)

### Requirement: A place read gone is removed all the same

A tidy SHALL hand a place whose work is over and that the place seam
reads gone to the place seam's remove, as it does a place read live and
holding nothing, so nothing of it stands at its location; a remove it
refuses SHALL keep the place in its held state, named with its step,
and each later settle SHALL tidy it again, with no caller's word, until
its remove passes (62, 66, 76, 81; record 0057).

#### Scenario: A place read gone

- **WHEN** a place whose worktree the fake place no longer holds is declared done while the fake refuses its remove, then the refusal is mended and the place settled
- **THEN** the done keeps it naming the step after one remove, and the settle removes it after a second remove, with no tidy asked (76; `a_place_read_gone` in `crates/flume-conformance/src/engine/tidying.rs`)

### Requirement: A standing role's place is tidied by its checkouts

A standing role's place whose work is over SHALL be tidied by reading
each checkout: one that cannot be read, or that holds a change not
committed, a file neither committed nor ignored, or a lock, SHALL keep
the place whole, named; otherwise every checkout and the location SHALL
be removed with no teardown, and no branch removed or kept for it. A
wake undone SHALL remove what it made the same way (2, 62, 65, 76;
core.18).

#### Scenario: Finished and removed

- **WHEN** `east/ops`'s talk is finished and its checkouts hold nothing
- **THEN** the tidy removes both checkouts and the location, removes no branch, and gives no branch kept

#### Scenario: A checkout holding a file

- **WHEN** `east/ops`'s place is done while its `blueprints` checkout holds an untracked file
- **THEN** the place is kept, neither checkout removed, and status names the file under `blueprints` (65)

#### Scenario: The waking command gone

- **WHEN** the command that woke `east/ops` is gone while its place was being made, one checkout made
- **THEN** the next settle removes that checkout and the location, and no held state of the place stands (2, 76)

### Requirement: The branch of ended work goes at the commit that its end names

Where a place ended with nothing left to do, its tidy SHALL give remove-branch the commit that the end recorded, which each such end names, and the branch SHALL go where its head is still that commit, whatever commits it holds. A branch at another head SHALL be judged by its commits as any other. So SHALL the branch of a place that ended in any other way (`a-branch-goes-only-when-its-base-holds-each-change-of-it`).

#### Scenario: A commit made after the end

- **WHEN** a place of a landing kind that holds a conversation ends with nothing left to do, its branch holding commits that add up to no change, a process that runs its session keeps the place, a commit is made on the branch, and the session then ends
- **THEN** the next settle removes the place, and the branch is kept and named with its commits, its record holding the new head

#### Scenario: A dropped place whose commits add up to nothing

- **WHEN** a fix's agent commits a change and then a commit that takes it back, and its caller drops the fix before its stage ends
- **THEN** the place is removed, its end is `over/dropped`, and its branch is kept and named
