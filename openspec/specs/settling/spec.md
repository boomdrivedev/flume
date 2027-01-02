# settling Specification

## Purpose
What moves a place on with no process of flume's own: a settle run when
its agent goes quiet, when the merge queue decides and when the
terminal watches, or before every acting command where nothing watches;
and a landing kind's submission, waited on and sent back when it fails
(I7, I8; 40, 46, 111 to 113, 119 to 122, 124).

## Requirements

### Requirement: A settle takes every step the place allows

A settle of a place SHALL read every fact of it again and take each
step Part A then allows: collect the outcomes of its submission, read
its current stage's end, end a delivered stage's quiet agent and start
its next stage unless that stage waits on its caller, submit a landing
kind's place whose last stage delivered, and tidy a place whose work is
over; and then start the stages waiting for room on the host, as many
as there is room for. A settle SHALL be safe to repeat (40, 46, 70,
74).

#### Scenario: A commit and a quiet agent

- **WHEN** a code stage's fake agent commits, goes quiet, and the agent seam's on-quiet settles the place
- **THEN** the agent is ended and the next stage started in that settle, before any watch runs (S29, 121)

#### Scenario: A held next stage

- **WHEN** a construct delivers and the launch holds every later stage and the submission
- **THEN** the settle ends the agent and starts nothing more (S7, 47)

#### Scenario: Room freed by a settle

- **WHEN** a settle ends one place's agent on a full host while another place waits for room
- **THEN** the same settle starts the waiting place's stage (46, 70)

### Requirement: Attended and watched

While a caller keeps watch over the host, its settles SHALL settle the
places where something is pending on its stated bound, and between
flume's commands nothing else SHALL settle a place but its agent's own
quiet. While no caller keeps watch, whatever terminals the host binds,
every command of flume's that acts on places SHALL settle the places
on the host where something is pending before it acts. Status and a
prompt's rendering SHALL settle nothing (119, 121, 122, 190, 208, 225).

#### Scenario: Killed with nobody watching

- **WHEN** no caller keeps watch, a code stage's agent stops with nothing delivered, and later a caller drops another place
- **THEN** nothing reads the stage until the drop, which settles the places where something is pending first, the killed stage's among them, and status then reports the stage lost (S27, 225)

#### Scenario: Crashed under a watch

- **WHEN** a caller keeps watch, and a code stage's agent stops with nothing delivered and its on-quiet never runs
- **THEN** the caller's next settle reads the stage lost within its bound, with no other caller asking, and starts no agent; nothing settled the place before it (122, S28)

#### Scenario: A watched host with one stream unwatched

- **WHEN** a caller keeps watch, the host's terminal is `fake`, its `trial` names the terminal `other`, and a caller drops a place on `work`
- **THEN** the drop settles nothing first, and `trial`'s places move at the caller's settles (119, 190, 208, S91)

#### Scenario: A host with no runner

- **WHEN** no caller keeps watch, a chore's code stage delivers and the settle its agent's quiet runs submits the place, ten minutes of the fake clock pass with nothing asked, a caller then drops another place, and later settles with a bound of two minutes
- **THEN** the fake merge queue logs no step of `main` in the ten minutes, one in the drop, which settles the places where something is pending first, the submitted chore's among them, and one in the caller's settle, after which status gives the watch and its bound (46, 119, 121, 122, 124, 208, 225, S118)

### Requirement: A place whose kind lands nothing is over at its kind's end

Once the last stage of a kind that lands nothing delivered, or was finished by its caller, and its agent has ended, the settle that reads it SHALL make the place's work over as `done`, with no caller's word (`a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done`).

#### Scenario: A good end

- **WHEN** the one stage of a kind that lands nothing delivers its commit, its agent quiet, and the place has the recipient `ops`
- **THEN** the place's work is over as `done` in words that name no caller, nothing is submitted, the place is removed, its branch is kept, and `ops` still collects the stage's end

#### Scenario: A launch that reaches its kind's end

- **WHEN** a statechart kind lands nothing, and the settle that its launch runs moves its every region to its final state
- **THEN** each region that reads another's state moved before the place was over, the launch is answered as launched, its place over as `done`, and no place stands

#### Scenario: A bad end and a question

- **WHEN** the agent of such a stage is lost, and in another place asks its caller a question
- **THEN** each place stands and waits on its caller, for a retry and for the answer

#### Scenario: A place that waited under an earlier version

- **WHEN** a place of such a kind, its last stage auto, stands delivered and waits for its caller's done as an earlier version of flume left it, and a caller's watch settles the host
- **THEN** that settle ends its wait and then makes its work over as `done`, each once; until it, status gives the wait, and the stall that the earlier version recorded of it, as they stood

#### Scenario: A place that an earlier version left with no wait

- **WHEN** such a place's store holds the end of its last stage, and no wait after it, as an earlier version of flume that stopped there left it, and a caller's watch settles the host
- **THEN** that settle makes its work over as `done`, once

### Requirement: A run that failed at its kind's end is told as failed

Where a kind that lands nothing takes `failed` to its end, and a command's run that a top region ran last failed, the words of the place's end SHALL be `its run failed: ` and that run's words. The inbox, a wait and status SHALL give them with no `done` before them. The end SHALL stay keyed `over/done`, its outcome `done` (`a-command-stages-failure-goes-on-only-where-its-kind-reads-it`).

#### Scenario: A failed run whose kind ends there

- **WHEN** the move of a kind that lands nothing reads `failed` to its final state, and its run exits 2, for the recipient `ops`
- **THEN** the place is over with no caller's word, `ops` collects `main.move#1/1 failed` and then `its run failed: ` with the run's name, its exit 2 and its output's path, status gives the same last end, and the line's state is `failed`

### Requirement: A stage's last words are in the store before its place is over

The good end of a place's last stage, with its agent's last words, SHALL be committed to the store of the place's drive before the place's end, and the place SHALL not be over while the store refuses that commit. A drive that is out of reach SHALL get both later, in that order, though the place is gone (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A drive out of reach

- **WHEN** the last stage of a kind that lands nothing delivers while the store's commits do not reach the drive, and they reach it once the place is gone
- **THEN** the drive then has the stage's last words, and after them the place's end

#### Scenario: A store that refuses the stage's end

- **WHEN** the store refuses the stage's end, and takes it at a later settle
- **THEN** the place is live until then, and the store holds the last words before the place's end

#### Scenario: A drop while the words wait

- **WHEN** such a place, its last stage delivered while the drive is out of reach, is dropped, and the store's commits then reach the drive
- **THEN** the drive has the stage's last words, and after them the drop

### Requirement: A stage that flume ended is no end of its place

A place whose kind lands nothing SHALL stand where flume ended its last stage short itself, its question taking `retry` and `drop` (`a-stuck-stage-ends-short-in-flumes-words-with-one-notice`).

#### Scenario: A quiet agent

- **WHEN** flume ends the last stage of a kind that lands nothing for its quiet agent, and its caller retries it, and in another place drops it
- **THEN** each place stands until that act; the first is over as `done` once its stage delivers, and the second as `dropped`

### Requirement: A manual last stage waits for its caller's done

Where the last stage of a kind that lands nothing is manual and delivers something, its place SHALL wait on its caller's done at its kind's end, unless its caller finished that stage (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A manual last stage

- **WHEN** such a kind's last stage is manual and delivers
- **THEN** the place waits on its caller, whose done makes its work over

### Requirement: A manual last stage of a kind that lands waits for its caller's finish

Where the last stage of a kind that lands is manual and delivers something, its place SHALL be submitted only once its caller finished that stage, at the head that its branch has then. A failed submission that sends the place back to that stage SHALL have it wait for a finish of its own. A simple kind's manual stage with another after it SHALL wait on the retry that starts the next one (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: Submitted on the finish

- **WHEN** such a stage delivers, settles and a restart of flume follow, its branch gains a commit, and its caller finishes the place
- **THEN** nothing is submitted before the finish, and the finish submits the place once, at the newer commit

#### Scenario: Sent back

- **WHEN** the submission fails, and the stage it goes back to, the same one, delivers again
- **THEN** nothing is submitted until the caller finishes it again

#### Scenario: A landing behind a place that waits

- **WHEN** an earlier commit of the branch lands, by a hand or as the submission made before that stage ran again, while the place waits for its caller's finish
- **THEN** nothing is submitted until the finish, which submits the newer head

### Requirement: A finish holds for the commit at the head when it was given

The finish of a manual stage SHALL hold for the commit that stood at the branch's head when it was given, alone. Where a commit came after it, before a statechart went on from that stage or before the place was submitted, flume SHALL submit nothing and start nothing, and the place SHALL wait for that finish again (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A commit after the finish

- **WHEN** the engine scenario `a_commit_after_the_finish_waits_for_another` commits after the finish, while the merge queue gives no answer, after it refused the submission, or once it holds the finished commit, which then lands
- **THEN** no settle, retry or restart submits the later commit, and another finish submits it

#### Scenario: A submit cut off

- **WHEN** the engine scenario `a_commit_after_a_finish_cut_off` ends flume in the submit that follows the finish, and commits
- **THEN** an entry that the merge queue made of the finished commit stays the place's submission, and the later commit is submitted only on another finish

### Requirement: An entry of a commit that the finish does not hold for is withdrawn

Where the merge queue has an entry of the place's branch on its base at a commit that is neither the one the caller's finish was given at nor one before it, whoever sent it, flume SHALL NOT take it as the place's submission. Where the branch left the commit of the finish, flume SHALL ask the merge queue to withdraw the entry, again at each settle until its end is known, and the place SHALL wait for that finish again (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A commit while the merge queue takes the finished one

- **WHEN** the engine scenario `a_commit_while_the_merge_queue_takes_the_finished_one` commits between the ask of the submit and its taking, and the answer comes
- **THEN** the entry of that commit is withdrawn, nothing else is submitted until another finish, and that finish submits the commit

### Requirement: A finish stands while the branch stands at its commit

Where the merge queue has such an entry and the branch, read anew, stands at the commit of the finish, that finish SHALL stand. flume SHALL submit that commit, which takes the entry's place in the merge queue, and where nothing may be submitted then, it SHALL have the entry alone withdrawn (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: An amended commit, or one undone

- **WHEN** the engine scenario `an_amended_commit_finished_over_a_held_landing_goes_on_one_finish` finishes an amended commit while the entry of the one before is held or waits, or finishes the first commit again once a later one was undone
- **THEN** that one finish submits the commit, the entry before is withdrawn, and the place waits on nobody

#### Scenario: The finished commit waits for a retry

- **WHEN** the engine scenario `a_later_entry_goes_while_the_finished_commit_cannot_be_sent` has a hand submit a later commit and undo it, while the place waits for the retry of its withdrawn submission
- **THEN** the entry of the later commit is withdrawn, and nothing is submitted

### Requirement: An entry before the finished commit stays

flume SHALL leave an entry of the place's branch at a commit before the one of the finish in the merge queue. Its landing SHALL end nothing while the branch holds more, and the finished commit SHALL then be submitted with no other finish (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: The earlier commit lands

- **WHEN** the engine scenario `an_entry_before_the_finished_commit_lands_and_the_finished_one_is_sent` lands it
- **THEN** the place stays live, and the finished commit is submitted

### Requirement: Each way to an entry compares it with the finish

flume SHALL compare an entry with the caller's finish wherever it comes to one: in the answer to a submit, after a submit with no answer, a refused one or one that a stop cut off, and in the merge queue's records, which it SHALL go on reading while the place waits for a finish that a later commit passed (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: The answer is lost, or the entry comes later

- **WHEN** in the same scenario the answer is lost or a refusal, flume ends before it, or the merge queue makes the entry only once the place waits for another finish
- **THEN** the entry is withdrawn as it is where the answer comes

### Requirement: A landing that no finish held for ends nothing by itself

Where such an entry lands before it is withdrawn, flume SHALL record the landing, and the place SHALL stay live and wait for the finish again. That finish SHALL end the work as landed where the branch holds nothing more, and submit its head otherwise (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: The withdrawal comes too late

- **WHEN** the engine scenario `a_commit_that_lands_before_it_is_withdrawn` lands the entry of a commit that came after the finish
- **THEN** the place stays live, also after flume starts again, and another finish ends it as landed with no other entry made

### Requirement: What a later stage commits asks for no earlier finish

The finish of a manual stage SHALL count for its own stage alone: what a later stage of the kind commits SHALL ask for none of an earlier stage (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: Between two stages, and after them

- **WHEN** the engine scenario `a_commit_between_two_stages` commits after the finish of a statechart's manual stage and before the run goes on, finishes it again, and has the next stage commit
- **THEN** no agent starts before the second finish, and the next stage's commit is submitted with no other finish

### Requirement: A landing kind's place is submitted at its head

Once a landing kind's last stage has delivered and its agent has ended, a settle SHALL submit the place's own branch at its head to its base through the merge queue seam, holding no wait on the verdict, unless one of its amendments has reached no agent, the place holds no change against its base, or its work is over. A landed place SHALL be tidied by flume, the merge queue removing nothing of it. A kind that does not land SHALL never reach the merge queue (66, 111, 113).

#### Scenario: A fix lands and the merge queue removes it

- **WHEN** a fix's code stage delivers, its agent goes quiet, the place is submitted, and the fake merge queue lands it
- **THEN** the merge queue removes nothing; the next settle collects the landing, and flume removes the place through the place seam and its branch when it holds nothing its base lacks, and keeps no held state of it (S1, 66, 67, 113)

#### Scenario: A landing before flume submits

- **WHEN** a hand submits and lands a place's own branch before its last stage has ended, and that stage then ends with no later commit
- **THEN** the core reads the work over, submits nothing, and tidies the place (S30, 63)

#### Scenario: Another place's landing

- **WHEN** a place's work reaches its base inside another place's landing
- **THEN** the place stays and its next stage waits on its caller (S8, 63)

#### Scenario: An amendment that no agent has

- **WHEN** the engine scenario `amendments: one kept before the claim keeps the place from the merge queue` settles a place whose last agent ended and whose amendment reached no agent
- **THEN** the merge queue is asked for nothing, and the place waits on its caller

### Requirement: A place's work is over once its head has landed

A landing of the place's branch on its base SHALL end the place's work only where the base then holds each change of the branch and no stage of the place goes on, whether flume finds the landing in the merge queue's record, in the inbox or in the read before a submit. While the branch's head cannot be read, flume SHALL do nothing for the landing.

#### Scenario: A commit made after the submit

- **WHEN** the engine scenario `a_landing_behind_the_head` commits to a fix whose submission is open, and the entry lands, read from the inbox in one run and from the record in another
- **THEN** the place is submitted a second time at the new commit, and its work is over once that one landed

### Requirement: A submission with no known commit is compared by its entry

Where flume kept no commit of its submission, as of one that an older flume made, it SHALL compare the branch with the head that the merge queue's record of the entry names, also where the inbox tells of the landing.

#### Scenario: No commit known to be sent

- **WHEN** the engine scenario `a_landing_told_by_the_inbox_with_no_commit_known_to_be_sent` has the inbox tell the landing of a submission whose commit flume does not know, after another commit on the branch, its entry read by its id in one run and not in another
- **THEN** the place is submitted again at that commit, and the landing is told once

### Requirement: The changes say whether a landing holds the whole branch

Where the commit of a landed entry is not the branch's head, the changes SHALL say whether the branch holds more, as they do when the branch is removed, since a merge queue may write a commit anew (`a-branch-goes-only-when-its-base-holds-each-change-of-it`). An entry that names no head SHALL be compared by the commit that flume sent, and SHALL count as one of the head where flume knows none.

#### Scenario: A change that the base holds by another commit

- **WHEN** the engine scenario `a_change_the_base_holds` lands an entry behind the head of a branch whose later change the base holds by a commit of its own
- **THEN** the place's work is over, with one submit

#### Scenario: An entry that names no head

- **WHEN** the engine scenario `an_entry_with_no_head` lands an entry whose record names no head, after another commit on the branch
- **THEN** the place is submitted again at that commit

### Requirement: A place that landed behind its head is submitted again

Where the branch holds more than what landed, the place SHALL stay live, the landing SHALL be the end of its submission, told once, and the place SHALL be submitted again at its head once its stages are over. A base place SHALL be submitted again at its caller's ask alone (`a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live`).

#### Scenario: A base place behind its head

- **WHEN** the engine scenario `a_base_place_behind_its_head` lands a base place's submission after another commit on its branch
- **THEN** the base place stays live and nothing is submitted until its caller retries the submission

#### Scenario: The head refused

- **WHEN** the engine scenario `a_refusal_after_a_landing` has the merge queue refuse the head after a landing behind it
- **THEN** the place waits on its caller, and the settles after submit nothing

#### Scenario: A drop past a landing

- **WHEN** the engine scenario `a_drop_past_a_landing` drops a place whose submission landed behind its branch's head
- **THEN** the place is over as dropped, and its branch is kept

### Requirement: No landing ends the work while a stage goes on

Whoever sent the entry, a landing SHALL NOT end the place's work while a stage of it runs, or comes with no move of its caller's, since an agent may have written what no commit holds. While a stage waits on the caller, a landing SHALL NOT end the work where the place's worktree holds a file that is changed or new.

#### Scenario: A hand's landing under a working agent

- **WHEN** the engine scenario `a_hand_landing_while_the_stage_has_committed_nothing_more` has a hand land a fix's branch at its head while the agent of code works, and the agent then commits
- **THEN** code runs on past the landing, and the fix is submitted at the new commit

#### Scenario: Files that no commit holds

- **WHEN** the engine scenario `a_held_landing_that_lands_while_the_retry_holds_uncommitted_files` lands a held entry while the worktree of the place's retry holds a changed file, its agent at work in one run and stopped in another
- **THEN** the place stays live with its stage as it stood, the landing is told once, and the commit made of the file is submitted

### Requirement: Each settle reads again whether a stage goes on

While the worktree of a stage that waits on the caller cannot be read, flume SHALL do nothing for a landing. Each settle SHALL read again whether a stage goes on, so that the landing ends the work once none does and the branch holds nothing more.

#### Scenario: A worktree that cannot be read

- **WHEN** the engine scenario `a_landing_with_the_worktree_unread` lands the held entry of a place whose retry was stopped, while its worktree cannot be read
- **THEN** the place stays live, and its work is over once the worktree reads with no change

### Requirement: A landing while a stage runs again ends nothing

Where a stage of the place runs again while its submission is open, a landing of that submission SHALL be recorded and told, and SHALL end neither the stage nor the place. Once the last stage has ended, the place SHALL be submitted at its head, or be over where the base holds each change of the branch.

#### Scenario: The older entry lands meanwhile

- **WHEN** the engine scenario `a_landing_while_a_stage_runs_again` retries the code stage of a fix whose submission is open, lands the entry, and then commits
- **THEN** the stage runs on past the landing, the notice says that the work goes on, and the new commit is submitted when the stage delivers

### Requirement: A refused landing that lands ends its retry

Once a held landing that the forge refused lands, the place's work SHALL be over as soon as its retry no longer goes on and the branch holds nothing more, with no submission made. Where the retry has committed, the place SHALL go on and its head SHALL be submitted.

#### Scenario: A refused landing that lands during the retry

- **WHEN** the engine scenario `a_held_landing_that_lands_during_a_retry` lands a held entry while its place's retry runs, once with no commit of the retry and once with one
- **THEN** the first place's retry runs on, its work is over once the retry is stopped, and nothing is submitted; the second is submitted again at its head

### Requirement: A request's entry is the place's only at the commit sent

An entry that an intake took in from the place's request SHALL be the place's submission only where its head is the commit that flume sent, or where either is not known. For an entry at another commit, flume SHALL take no outcome of it as the place's and SHALL submit the head.

#### Scenario: A request's entry at another commit

- **WHEN** the engine scenario `a_requests_entry_at_another_commit` takes a fix's request in as an entry at an earlier commit, open in one run and landed in another
- **THEN** the entry is not the place's submission, the fix is submitted again, and the entry taken in at the head is its submission

### Requirement: A failed submission sends the place back

A failed or conflicting submission SHALL send the place back to the
stage its kind's last stage names, that last stage where it names none,
started with a fresh agent and the merge queue's words as its words, the
stages after it run again and the place submitted again, while the
place's goings-back, by submission and by finding together, are fewer
than the kind allows, after which the place SHALL wait for its caller
(112, 131).

#### Scenario: A failure, then a landing

- **WHEN** the fake merge queue fails a change's submission with its words, then lands the second
- **THEN** code starts with a fresh agent and those words, code and verify deliver again, the place is submitted again, it lands, and its work is over (S19, S35)

#### Scenario: The count reached

- **WHEN** a kind allows one send-back and the fake merge queue fails both submissions
- **THEN** after the second failure the place waits for its caller's retry or drop and starts nothing (112)

### Requirement: A withdrawn or refused submission leaves the place waiting

A withdrawn submission SHALL leave the place waiting for its caller, and
a submission refused at submit likewise, status naming why (112).

#### Scenario: A withdrawn submission

- **WHEN** the fake merge queue gives a place's submission withdrawn
- **THEN** the place waits for its caller, starts nothing, and status names the withdrawal (112)

### Requirement: A submission's outcome is collected at the settles that follow

Every settle of a place whose submission is open SHALL collect the
outcomes pending for it through the merge queue seam's inbox and act on
each once, and SHALL drive its base one round through step, once per
repository and base in one command; a settle SHALL never submit the
place anew for an open submission. An outcome handed again, one already
acted on, SHALL count as no step taken, so it never keeps a settle from
reading the place's stage (40, 46, 111, 124, 125, 133).

#### Scenario: A restart while under test

- **WHEN** the core is rebuilt over the same fakes while a change's submission is under test, and the fake merge queue lands it before the next settle
- **THEN** that settle collects the landing, never submits anew, and tidies the place (S34)

#### Scenario: Two places on one base

- **WHEN** one settle of every place finds two places' submissions open on one base
- **THEN** the fake merge queue's log holds one step for that base

#### Scenario: An outcome handed again

- **WHEN** a change's submission fails, the merge queue hands that failure again at every inbox after, and code, sent back, ticks every task and goes quiet
- **THEN** the settle that sent code back reads its prompt received, the next settle ends code and starts verify, and the failure is acted on once: one submission and one going-back (40, 46, 74, 133)

### Requirement: One settle of a place at a time

No two settles of one place SHALL run at once, in any command: a second
SHALL wait for the one that runs, and for no other place's, while the
settles of two places run side by side. While a caller keeps watch, a
caller's retry or message of a place, an answer by either among them,
SHALL first settle that place alone where a stage of it runs
(flume-host-decides-each-places-events-in-turn, places-are-independent).

#### Scenario: A retry while another place's settle waits

- **WHEN** flume host keeps watch, one place's settle waits at the fake merge queue's submit, and a caller retries another place whose first stage delivered
- **THEN** the retry settles that place first, reading its first stage delivered, while the first place's submit still waits (places-are-independent)

### Requirement: A place's turn is held for that place alone

A settle SHALL let go of its place's turn while it hands a delivery to
another agent or launches a role's run, and take it again after. A stop
SHALL settle its own place alone, also while no caller keeps watch, and
while one does, a caller's retry or message SHALL start nothing of
another place that waits for room (places-are-independent).

#### Scenario: A stop beside a settle that launches a role's run

- **WHEN** a settle of a place launches a role's run for an end of it, the launch hangs, and a caller stops the place
- **THEN** the stop ends the place's agent while the launch still hangs, and the settle starts nothing of the place again

### Requirement: A caller keeps watch over the host

A settle a caller asks with a bound SHALL record in the host's state, by
compare-and-set, when it began, the command running it and its bound,
and when it ended. A caller SHALL keep watch while that settle runs and
until twice its bound after it ended, or after it began where its
command died first, renewed by that settle alone, and SHALL decide
nothing of what it does; no terminal or plugin of one SHALL keep watch
or settle (46, 119, 120, 122, 208; core.13, core.16).

#### Scenario: A watch kept, then lapsed

- **WHEN** a caller settles with a bound of two minutes, and the fake clock then passes three minutes, then two more
- **THEN** the host's watch holds when that settle began, the command that ran it, when it ended and two minutes; flume runs unattended at three minutes, and attended at five, with no other settle between (119, 208, S118)

#### Scenario: No terminal keeps watch

- **WHEN** no caller has settled with a bound, and agents of the fake terminal's change state
- **THEN** flume runs attended, nothing settles at those changes, and a caller's drop settles the places where something is pending first (119, 122, 208, 225)

#### Scenario: A settle that runs past its bound

- **WHEN** a caller settles with a bound of one minute, and while that settle reads the host's places the fake clock passes five minutes
- **THEN** flume runs unattended throughout that settle and a minute after it ended, and attended once two minutes have passed since it ended (119, 208)

#### Scenario: A watch whose settle died

- **WHEN** the host's watch names a settle with a bound of one minute begun by another command, which has not ended it
- **THEN** flume runs unattended while that command lives, ten minutes on among it, and attended once the command has died, two minutes having passed since that settle began (76, 119, 208)

### Requirement: A watch's settle moves every place, an agent in it or none

A watch's settle SHALL settle each place where something is pending
whether or not an agent is in it, a submitted place and a base place
among them, and SHALL drive one round of each
open submission's base once per command where the merge queue moves
only while something drives it, a base place's onto its base and the
places on its branch onto it alike, so a submitted place moves on
within the watch's bound with no agent and no other caller (46, 120,
124, 125, 208, 225, I8, S109).

#### Scenario: A submitted chore with no agent

- **WHEN** a caller keeps watch with a bound of two minutes, a chore's code stage delivers, its agent ends, the place is submitted, and the fake merge queue lands it only after three rounds
- **THEN** each of the caller's settles logs one `step main` of the fake merge queue's, with no agent of the place live and no other caller's act; after the third the next settle reads the landing, delivers it and tidies the place (46, 124, 208, S109)

#### Scenario: A queue that moves on its own

- **WHEN** the same chore is submitted to a fake merge queue whose `main` moves on its own, as beside a live driver, and it lands there
- **THEN** each settle's step answers that the queue moves on its own, nothing else of the settle changes, and the next settle after the landing tidies the place (124, 125; sluice 135)

#### Scenario: Two depths in one settle

- **WHEN** a base place's submission to `main` and a change's submission to the base place's branch are open together, and a caller keeping watch settles once
- **THEN** the fake merge queue logs one `step main` and one `step <the base place's branch>`, each once in the command (124, 125, 202, 225)

### Requirement: A submission whose landing the forge refused leaves the place waiting on its caller

A settle that reads the place's submission held, from its inbox or the merge queue's record, SHALL have the place wait on its caller to retry the stage its kind names for a failed submission, with the forge's words, while it waits on that submission alone, the wait's words and since standing as first written. It SHALL start no stage, launch no fix, count no going-back, take no verdict and drive no round for it (112, 130, 131, 133, 203; core.58).

#### Scenario: Held, nothing started

- **WHEN** the fake merge queue holds a fix's submitted landing with the forge's words, and three settles run
- **THEN** the first after the round has the place wait on its caller to retry code, its words the forge's, since that settle; the place opens no agent, takes no verdict, counts no send-back and its base is stepped no round after that settle; its submission reads held and open; and the wait's since is unchanged at the third (112, 130, 133; core.58)

#### Scenario: A base place's held submission

- **WHEN** a base place whose kind names a fix is submitted at its caller's retry, and the fake merge queue holds its landing with a record that carries no words
- **THEN** the base place waits on its caller with words saying the merge queue's record gives none, and launches no fix (203; core.53, core.58)

#### Scenario: A held landing stalls

- **WHEN** a fix's landing is held and five minutes pass
- **THEN** the place is stalled, and its recipient is delivered once that it stalls, the move a retry of code (130)

### Requirement: A held submission stays open until it lands, returns, leaves or is replaced

A held submission SHALL stay the place's open one, read again at each
settle. Its landing SHALL make the work over; its return to the queue
SHALL end the wait; its withdrawal SHALL leave the place waiting as any
does; and a caller's retry naming a stage SHALL run it and the stages
after it, the submission that follows withdrawing the held one (112,
113, 124; sluice 67, 152).

#### Scenario: Pushed again

- **WHEN** a fix's held landing is pushed again and lands
- **THEN** the next settle reads it landed, the place's work is over, and the place is tidied (113, 124)

#### Scenario: Back in the queue

- **WHEN** a fix's held landing is dropped, its submission back in the queue, and the queue then lands it
- **THEN** the settle that reads it waiting ends the wait and steps the base, and a later settle reads it landed (112, 124)

#### Scenario: A retry past a held landing

- **WHEN** a change whose kind allows one send-back has its landing held, its caller retries code with words, code and verify deliver, and the fake merge queue fails the submission that follows
- **THEN** code starts with a fresh agent and the caller's words, the submission that follows withdraws the held one, and its failure sends the place back to code with the merge queue's words, the one send-back the kind allows (112, 131; sluice 67)

#### Scenario: A held landing withdrawn

- **WHEN** a hand withdraws a fix's held submission
- **THEN** the next settle leaves the place waiting for its caller, status naming the withdrawal, and starts nothing (112)

### Requirement: No inbox for a place with no submission open

A settle of a place that Flume has not submitted, or whose submission's outcome it holds, SHALL ask the merge queue's inbox nothing, but at two times: once as it submits the place anew after an outcome, when nothing pending is the new submission's outcome, and once before it tidies a place that landed.

#### Scenario: The inbox is asked only while the submission is open

- **WHEN** a fix is settled before its submission, while its submission is open, while its fix round runs after the fake merge queue failed it with an outcome left pending for the place, and as its next delivery submits it anew
- **THEN** no inbox is asked before the submission or while the fix round runs, one is asked at each settle while it is open, the inbox is collected as it is submitted anew, the outcome left pending sends the place back no more, and the new submission lands (111, 133, 99, 101)

#### Scenario: A decided submission asks no inbox

- **WHEN** the fake merge queue withdraws a place's submission, or refuses it, and the place is settled again
- **THEN** the place waits for its caller and that settle asks the inbox nothing (112, 133)

### Requirement: Each outcome is confirmed once acted on

A settle SHALL confirm each outcome of its inbox or of a decided submit,
through the merge queue seam's confirm, once the place's state holds
what it decided. One of an earlier submission SHALL move the place no
more and be confirmed once told, and one of a submission the place never
made with no act. One whose act was not written, or whose confirm the
merge queue could not take, SHALL be left for the next inbox, acted on
there no more than once (74, 111, 112, 124, 133).

#### Scenario: A second settle is given no outcome already acted on

- **WHEN** a fix's submission fails, a settle sends code back, and the place is settled again
- **THEN** the first settle confirms the failure once code's start is held, and the second asks the inbox nothing, confirms nothing and sends nothing back (111, 133)

#### Scenario: An earlier submission's outcome given again

- **WHEN** the fix is submitted anew and the inbox gives the first submission's failure again, as a flume that never confirmed it left it
- **THEN** the settle sends nothing back, holds no verdict for the open submission, and confirms the earlier failure (99, 133)

#### Scenario: An outcome not acted on, or not confirmed

- **WHEN** the second submission fails while every write of the place is refused, then a settle acts on it while the merge queue refuses confirms, then a settle runs with confirms taken, and then the fix round delivers and flume submits the place anew
- **THEN** the first settle confirms nothing and leaves the failure pending, the second sends code back once and leaves it pending, the third asks no inbox and leaves it pending, and the fourth's inbox gives it again, which sends nothing back and is confirmed (74, 111, 124, 133)

#### Scenario: An outcome of a submission the place never made

- **WHEN** the engine scenario "submit: an outcome of a submission the place never made is confirmed and told to nobody" has the fake inbox give a fix the failure of an entry that no submit of the fix made
- **THEN** the settle confirms it, the fix's ends hold none of it, and its recipient is delivered nothing

### Requirement: A watch reads only the places where something is pending

A watch's settle, and the settle an acting command or a wait runs first
where none keeps watch, SHALL read only the places where something is
pending, read from each place's held state, the host's deliveries and
the clock alone, and SHALL read nothing of a place that waits only on
an answer, its caller's word or a drop and holds no room. A start that
holds room, in any state, SHALL make its place pending whatever the
place waits on (119, 208, 225; core.62).

#### Scenario: Places with nothing pending

- **WHEN** a host holds a fix waiting on an answer whose agent has ended, a chore whose launch held its submission, waiting on its caller, a fix whose code stage was read lost, and a fix whose code agent runs, and a caller settles with a bound
- **THEN** the fake merge queue, terminal and agent program are asked nothing of the first three, the running fix is read, and status gives each of the first three as it gave it before that settle (42, 45, 47, 225)

#### Scenario: An unwatched drop

- **WHEN** no caller keeps watch, a fix waits on an answer whose agent has ended, and a caller drops another place
- **THEN** the drop's settle asks the fake merge queue, terminal and agent program nothing of the waiting fix (119, 225)

#### Scenario: A never-begun start whose agent still runs

- **WHEN** the unit test `a_start_that_holds_room_is_pending_whatever_its_place_waits_on` holds a fix whose code start closed never begun after two sendings, its fake agent working, the place waiting on its caller's retry, then sends that agent's exit and settles the place
- **THEN** the fix is pending while its start's record holds no exit, and once the settle writes the exit it is pending no more

### Requirement: A change of the merge queue settles the places on its branch

flume host SHALL settle, for the changes it hears of the merge queue, the
places on a branch that moved and no other: each live place that lands on it
whose submission is in flight, and each live base place that lands on it or
that has it as its own (flume-host-decides-each-places-events-in-turn,
a-settle-reads-only-the-places-where-something-is-pending).

#### Scenario: One decided branch

- **WHEN** the unit test `one_decided_branch_settles_the_places_on_it` holds two base places in two repositories and work on both branches, the merge queue decides the entry of one of two places at work on one of the branches, and flume host hears that branch
- **THEN** the base place that has the branch and the place whose entry was decided settle once each, and no other place settles

#### Scenario: A change in one repository

- **WHEN** the unit test `a_change_in_one_repository_settles_no_base_place_of_another` holds two repositories with one base place each, work on both branches, and hears a change of the base branch of one
- **THEN** that one's base place settles and not the other's

#### Scenario: A take read as its change is heard

- **WHEN** the unit test `a_take_the_merge_queue_made_is_read_as_its_change_is_heard` has the fake merge queue make a take in conflict after a landing, with no work on the branch and with work on it, and the branch's change is heard
- **THEN** the base place holds the conflict; with no work it launches the fix, and with work the fix waits and is launched once the work ends

#### Scenario: A held landing goes on

- **WHEN** the unit test `a_held_landing_that_goes_on_settles_its_place_at_once` pushes the held landing of one of two places again, and flume host hears its branch
- **THEN** that place settles at once and reads its landing, and the place that lands on another branch does not settle

### Requirement: Each change heard is kept by its branch until it is served

Each change heard SHALL be kept by its repository and its branch until flume
host took it, and those heard within two seconds of the first SHALL be taken
together. The first reading of a repository SHALL count as a change of each
of its branches, since one may have been missed. A change heard while a
place's settle runs SHALL settle the place once more after it, and a settle
that did not run SHALL serve no change
(flume-host-decides-each-places-events-in-turn).

#### Scenario: Changes heard while its settle runs

- **WHEN** the unit test `a_change_heard_while_a_base_places_settle_runs_settles_it_again` hears two changes while the base place's settle waits at the readiness of the fix it launches
- **THEN** the base place settles once more after that settle

#### Scenario: A settle that did not run

- **WHEN** the unit test `a_settle_another_command_kept_from_running_serves_no_change` hears a change while another command holds the base place's settle
- **THEN** no settle of it ends, and the host's next settle begins it again

### Requirement: One clock rings for the place whose time comes

flume host SHALL keep in memory, for each place, the next time at which
something can be pending on it with no event, and SHALL have one clock, set to
the earliest of those times, which rings for that place alone. It SHALL work a
place's time out again only once something of the place changed, and SHALL
ring for no place twice within a minute, unless it settled meanwhile
(flume-host-decides-each-places-events-in-turn).

#### Scenario: The earliest time

- **WHEN** the unit test `the_clock_rings_at_the_earliest_time_alone` has a place wait for a time, and then one for an earlier time
- **THEN** the clock rings once, at the earlier time, and flume host takes no look over the host for it

### Requirement: The clock rings for a stall that is over

A place can hold a stall of a move that it waits on no more, as one does that an earlier version of flume left stalled at its kind's end. No event and no time tells of it, so the clock SHALL ring for such a place at flume host's first look, and its settle SHALL take the step that the place then allows (`a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: A decided place that stalled for its caller's done

- **WHEN** the person accepted the claim of the one stage of a kind that lands nothing, an earlier version of flume left the place stalled waiting for its caller's done, and flume host starts again
- **THEN** its clock rings for the place, and that settle makes the place's work over as `done`; the stage's delivered end and the accept that ended its round stand as they were, and nothing is withdrawn

#### Scenario: Any other place that stalled there

- **WHEN** a place of a simple kind, one of a statechart kind and one whose last stage is a command, each `auto` and landing nothing, were left stalled so, and in another run no store holds the exit of the last stage's agent
- **THEN** the clock rings for each at the first look, and that settle makes its work over as `done`

### Requirement: A place that nothing tells of is settled each minute

The clock SHALL ring for a place a minute after its last settle began while
something is pending on it that nothing tells flume host of, as for an agent
at work and for work that is over
(a-settle-reads-only-the-places-where-something-is-pending).

#### Scenario: A minute with no event

- **WHEN** the unit test `a_minute_with_no_event_settles_no_place_with_no_agent_at_work` holds two base places, a place whose entry is in the merge queue, one that waits on its caller and one whose agent works, their merge queue heard, and three minutes pass with no event
- **THEN** each minute settles the place whose agent works and no other, and reads the events of no other

### Requirement: The settle of a place that its folder keeps ends at its first step

While a place is over and kept for what lies in its folder, flume host SHALL
settle it once a minute, and that settle's first step SHALL be one read of the
folder. Where something still keeps the place, the settle SHALL record what
does, if that changed, and end there. Where nothing does, it SHALL go on to the
tidy. A tidy that somebody asks for SHALL settle the place at once
(a-settle-reads-only-the-places-where-something-is-pending).

#### Scenario: Five minutes of a kept place

- **WHEN** the unit test `a_kept_places_settle_each_minute_ends_at_its_first_step` holds two places kept for a file nobody committed, five minutes pass while other places settle, then the file is another one, and then the folder is empty
- **THEN** each folder is read five times and no settle of either place goes past its first step, the place's state names the other file by such a settle too, and the place is gone within the minute after its folder is empty

#### Scenario: A kept place whose tidy is asked

- **WHEN** the same test empties the folder of the second place and asks for its tidy
- **THEN** that place is gone at once

### Requirement: A word that an agent left settles its place at once

What a hook or a run's wrapper says writes no event of the place. As flume
host takes in a message that a settle has something to read of, at its look, at
an ask or at its start, it SHALL settle that place at once and no other,
unless a settle of the place began after it. A report of the account's usage
windows SHALL settle no place
(flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it,
a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).

#### Scenario: A word taken in

- **WHEN** the unit test `a_word_taken_in_settles_its_place_at_once` has the word of one of two agents taken in, with no minute passed
- **THEN** that agent's place settles once and the other's does not, a word that a settle began after settles nothing more, and one taken in while the place's settle runs settles it once more

#### Scenario: Words left while flume host was silent

- **WHEN** the test `a_start_goes_on_by_itself_after_flume_host_was_silent` leaves an agent's two words while flume host is stopped, and flume host runs again
- **THEN** the stage reads begun within 30 seconds, with no act asked

### Requirement: A wait of known length ends at its own time

The clock SHALL ring for a place that waits on its caller at the second that
its wait stalls, for a request to the merge queue that no intake took in five
minutes after it was last read, and for a tidied place as a delivery of its
ends expires.

#### Scenario: A place's own time

- **WHEN** the unit test `the_clock_rings_for_the_place_whose_time_comes` holds two base places that wait on their caller, the merge queue of one heard
- **THEN** the one settles at the second that it stalls and not before, and each minute once the subscription ended; the other settles each minute

### Requirement: A place whose merge queue is heard waits for its change

The clock SHALL ring for no place because its submission is in flight or it is
a base place, while the standing subscription hears its merge queue. While that
queue answers and no subscription hears it, each such place SHALL be settled
each minute. A base place SHALL settle at once where a place on its branch came, went or ended
(a-settle-reads-only-the-places-where-something-is-pending).

#### Scenario: Each base place once after a break

- **WHEN** the unit test `a_subscription_held_again_settles_each_base_place_once` ends the subscription of flume host over two repositories whose base places have work on them
- **THEN** both repositories are followed, and once it is held again each base place is settled once, though each had rested for two minutes as it ended

### Requirement: The end of a subscription settles no place by itself

Once a subscription that heard a merge queue ended, or the queue is reached again
after it was away, each place that waits for the queue SHALL be left 75 seconds
for the next first reading, and SHALL then be settled each minute until one
comes. A further end with no reading between SHALL NOT put that off
(a-settle-reads-only-the-places-where-something-is-pending).

#### Scenario: Only the subscription is gone

- **WHEN** the unit test `a_merge_queue_that_answers_and_is_not_heard_settles_its_places_each_minute` ends the subscription over a queue that answers, and each one held again ends before its first reading
- **THEN** no place that waits for the queue settles in the first minute, each settles once in every minute after, and none for it once it is heard again

### Requirement: A merge queue that cannot be reached wakes no place

While nothing answers where the merge queue is, flume host SHALL try to reach it
once a minute, and the clock SHALL ring for no place because its submission is in
flight, it is a base place or the queue did not answer it. The first reading once
the queue is back SHALL settle each followed place once
(a-settle-reads-only-the-places-where-something-is-pending,
flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).

#### Scenario: A merge queue away for five minutes

- **WHEN** the unit test `a_merge_queue_that_cannot_be_reached_wakes_no_place` has a held landing, a base place with an open take and a base place at rest, and nothing answers for five minutes
- **THEN** none of them settles in those minutes, and each settles once at the first reading of the queue that is back

#### Scenario: Moved by hand while it is away

- **WHEN** the same test moves the base of one of the base places by hand meanwhile
- **THEN** a look settles that base place once, and no other

#### Scenario: Tried again by the resident

- **WHEN** the unit test `a_merge_queue_that_is_back_settles_each_base_place_once` runs the resident over a merge queue that it can't reach at several tries
- **THEN** neither the subscription's end nor a try settles a base place that rested for two minutes, and each settles once as the queue is back

#### Scenario: A time that comes while it is away

- **WHEN** the unit test `a_time_that_comes_settles_a_place_whose_merge_queue_is_away` has a held landing stall while the queue is away
- **THEN** its place settles once, at its time, and holds the stall

### Requirement: What a settle left undone is settled again

A place SHALL be settled again a minute after a settle of it began, where a store
refused a write of that settle, its merge queue did not answer it, a take ended
behind which another can stand, or the wait that a forecast began ended in it. A
live place SHALL be settled each minute while a start of it that is over has
processes left (a-settle-reads-only-the-places-where-something-is-pending,
every-process-of-a-stages-agent-ends-with-the-agent).

#### Scenario: A second take that failed

- **WHEN** the unit test `a_take_that_failed_behind_another_is_read_within_the_minute` has a second take fail before the settle that reads the first one's end
- **THEN** the second is read a minute later, and its fix is launched

#### Scenario: A conflict with entries that left

- **WHEN** the unit test `a_forecast_whose_entries_left_is_asked_again_within_the_minute` has a forecast name an entry that the merge queue holds no more
- **THEN** the branch is forecast again a minute later

#### Scenario: A write that the store refused

- **WHEN** the unit test `a_write_that_the_store_refused_is_made_within_the_minute` has the store refuse the writes of one place as its take is heard
- **THEN** that place settles once a minute, no other for it, and the take is written once the store takes writes again

#### Scenario: A merge queue that does not answer

- **WHEN** the unit test `a_merge_queue_that_does_not_answer_is_asked_once_a_minute` leaves the queue unanswered for five minutes while its subscription stands
- **THEN** each place that asked it settles once a minute, no other place does, and none for it once the queue answers

#### Scenario: Processes left by a start

- **WHEN** the unit test `the_processes_that_a_start_left_are_asked_to_end_each_minute` ends an agent whose processes do not all end
- **THEN** they are asked to end again once a minute until none is left

### Requirement: A forecast refused again is asked later each time

Where the merge queue refuses a base place's forecast, the place SHALL be settled
again a minute after that settle began, and after twice as long each time that
the same words come again, at most an hour. A forecast that reads, or a branch
with work on it, SHALL begin the count anew. A move of its branch or base SHALL
settle the place as ever
(a-settle-reads-only-the-places-where-something-is-pending).

#### Scenario: A forecast that is always refused

- **WHEN** the unit test `a_forecast_that_is_always_refused_is_asked_later_each_time` refuses a base place's forecast in the same words for ten minutes, and then a hand moves its branch
- **THEN** the place settles after one minute, two more and four more, and the look settles it as the branch moves

#### Scenario: The longest wait

- **WHEN** the unit test `a_refused_forecast_waits_longer_each_time_and_an_hour_at_most` reads the wait after each of many refusals
- **THEN** each is twice the one before, and none is longer than an hour

### Requirement: A place at rest costs at most one short read a minute

A settle that left a place as it was SHALL NOT make the place due again. Until a
sign of it comes, the place SHALL be settled at most once a minute, and one that
waits only on its caller and has no process left SHALL NOT be settled
(a-settle-reads-only-the-places-where-something-is-pending).

#### Scenario: A kept place at rest

- **WHEN** the unit test `a_kept_place_at_rest_costs_one_read_a_minute` leaves alone for five minutes a place that is over and kept for a file
- **THEN** its folder is read at most once a minute, and no settle of it goes past that read

#### Scenario: A delivered place at rest

- **WHEN** the unit test `a_delivered_place_at_rest_is_not_settled` leaves alone for five minutes, in the resident's loop, a place that delivered, whose agent ended and which waits on its caller
- **THEN** it does not settle

#### Scenario: A lost place at rest

- **WHEN** the unit test `a_lost_place_at_rest_is_settled_only_for_what_its_agent_left` leaves alone for five minutes a lost place, once with processes left and once with none
- **THEN** it settles at most once a minute with processes left, and not at all with none

#### Scenario: A take under way at rest

- **WHEN** the unit test `a_base_place_with_a_take_under_way_is_settled_at_most_once_a_minute` leaves alone for five minutes a base place whose take stays open
- **THEN** it settles at most once a minute

#### Scenario: A stage not reached at rest

- **WHEN** the unit test `a_place_whose_stage_is_not_reached_is_settled_at_most_once_a_minute` has the store refuse for five minutes the start of a place whose first start left processes
- **THEN** it settles at most once a minute

#### Scenario: A place that ended short at rest

- **WHEN** the unit test `a_place_that_ended_short_is_settled_only_for_what_its_agent_left` leaves alone for five minutes a place that ended short, once with processes left and once with none
- **THEN** it settles at most once a minute with processes left, and not at all with none

### Requirement: A look settles a base place whose branch a hand moved

At each look, flume host SHALL read once, for each repository of a live base
place, the refs of its base places' branches and bases in the host's
copy. It SHALL settle each base place whose refs differ from those it last
read, and no other for it. The read SHALL open no worktree and call no remote
(residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).

#### Scenario: Many places that wait

- **WHEN** the unit test `a_quiet_minute_settles_none_of_many_places_that_wait` holds 26 places whose landing is held and 96 base places, their merge queue heard, and a minute passes in which nothing moves
- **THEN** no place settles, and the refs of the one repository are read once

#### Scenario: A base moved by hand

- **WHEN** the unit test `a_base_moved_by_hand_settles_its_base_place_within_the_minute` moves the base, the branch and origin's copy of the base of one of two base places, each with no word
- **THEN** the next look settles that base place once for each, and the other never

#### Scenario: Refs that do not read

- **WHEN** the unit test `refs_that_do_not_read_settle_no_place_and_lose_no_move` has the base's refs not read for some minutes, and the base moves meanwhile
- **THEN** no base place settles while they do not read, and its own settles once as they read again

#### Scenario: A base moved with its merge queue's word

- **WHEN** the same test moves the base and flume host hears it
- **THEN** the base place settles at once, and the next look settles it no second time

#### Scenario: A restart in between

- **WHEN** the unit test `a_restart_loses_no_base_moved_by_hand_and_no_held_landing` moves a base by hand and lets a held landing land while flume host does not run
- **THEN** its first look and ring settle the base place and the held landing's place once each

### Requirement: A ref that does not read is said once and hides no other

Where a ref of a base place's branch or base, or its repository, does not read,
the look SHALL compare each other ref all the same, and SHALL say in flume's log
what did not read, once until it reads again. It SHALL settle no place for what
did not read, and SHALL compare it with what was read before once it reads
(residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).

#### Scenario: One ref that does not read

- **WHEN** the unit test `one_ref_that_does_not_read_hides_no_move_of_the_others_and_is_said_once` has origin's ref of a base not read for some minutes, moves the base itself by hand, and then has the whole repository not read
- **THEN** the base place settles once for the move, each thing that does not read is said once until it reads again, and none settles a place

### Requirement: The seats of the host have a queue of their own

flume host SHALL start the stages that wait for room in a queue of their own,
beside every place's settle. It SHALL wake where a start holds its room no
more, where a stage comes to wait for room, and at each look while a stage
waits, for room that comes with no event. A place's settle SHALL look over no
other place for room
(how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it,
flume-host-decides-each-places-events-in-turn).

#### Scenario: One seat comes free

- **WHEN** the unit test `a_seat_that_comes_free_starts_one_stage` has two stages wait for the one seat of a host, and the agent that holds it ends
- **THEN** the end's place settles, one of the two stages starts, the other still waits, and neither of their places settles

### Requirement: The messages of the host have a queue of their own

flume host SHALL tell each recipient of what waits for it, wake each role with
a delivery it has not read, and tell the sender of each message left at a
place that ended, in a queue of their own. It SHALL wake as a delivery is
recorded, handed over or confirmed, as a place ends, and once a minute
(flume-host-decides-each-places-events-in-turn).

#### Scenario: A message

- **WHEN** the unit test `a_delivery_that_moves_wakes_the_messages_once` records a delivery in the store of a drive, with nothing else moved
- **THEN** the round of the messages wakes once, and no place settles

### Requirement: A wake of the lead runs over what woke it alone

Each wait on the members' moves, the live controls, the offers or the requests
to merge of a store SHALL wake a run over that one thing of that store. The
offers SHALL wake too as a start gives its room back, and the requests as a
place's settle ends while one is not over
(flume-host-decides-each-places-events-in-turn).

#### Scenario: One wait of the lead

- **WHEN** the unit test `a_wake_of_the_lead_runs_over_what_woke_it_alone` wakes the lead of the stores for the live controls of one store
- **THEN** the lead does the controls, and neither the members' moves nor the requests to merge

### Requirement: The rest of the host is read once a minute

The lead SHALL open the stores again and run over each of them once a minute.
At each look, flume host SHALL read the person's sends of notes, claim again
the worktrees whose claim was refused, and read the host for its telemetry. No
settle of a place SHALL cause any of these
(flume-host-decides-each-places-events-in-turn).

#### Scenario: The lead's own minute

- **WHEN** the unit test `the_lead_runs_at_its_start_and_each_minute_whatever_settles` runs the lead beside flume host's looks
- **THEN** the lead runs over every store at its start and a minute after that run ended, and no look makes it run

### Requirement: A base place's own state asks a settle

A live base place SHALL be pending while a take of it is open or was cut
off, its take's fix waits and its branch is free, it waits on entries a
conflict named, a fix of it is written live and does not stand, the wait it
holds is not the one its branch's places give now, or nobody hears a merge
queue that answers. Each SHALL be read from one reading of the places
(a-settle-reads-only-the-places-where-something-is-pending).

#### Scenario: A base place stalled again

- **WHEN** the unit test `a_stalled_base_place_waits_five_whole_minutes_after_new_work_ends` launches work on a stalled base place's branch and drops it
- **THEN** its wait is cleared while the work stands, and it stalls once more five whole minutes after the work ended

### Requirement: flume host keeps watch over the host

`flume host`, flume's resident, SHALL look over the host at once, and again a
minute after each look ended. A look SHALL write the host's watch, and SHALL
read from the stores only the places not yet read. No change heard, agent's
end or ring of the clock SHALL make or move a look (208, 225; record 0082;
core.13).

#### Scenario: A minute with nothing heard

- **WHEN** the resident runs over a paused clock and hears no change for four minutes
- **THEN** it settled at once and then once each minute

#### Scenario: A change heard

- **WHEN** the unit test `a_change_heard_is_told_by_its_branch_and_moves_no_backstop` has the resident hear a change thirty seconds after its first settle
- **THEN** it takes the change two seconds later, by its branch, and settles the host next a minute after that first settle

#### Scenario: Many changes heard together

- **WHEN** the unit test `changes_heard_together_are_told_once_by_their_branches` hears twenty changes at once, one more of another repository a second after, and one more later
- **THEN** the first ones are taken once, each by its repository and branch, and the last by itself

#### Scenario: A stop

- **WHEN** the resident is stopped
- **THEN** it ends within a second, its subscription and every watch it armed with it

### Requirement: flume host writes when its own watch ended

At a stop by its service manager or a person, flume host SHALL write by `WatchFinished` when its own watch over the host ended, before it ends its tasks, and SHALL wait a second at most for it. No look SHALL begin a watch after it. Its next start SHALL read there when the last run ended. A run that was killed writes no end.

#### Scenario: The end of the watch at a stop

- **WHEN** the unit test `a_stop_writes_the_end_of_flume_hosts_own_watch` has flume host stop seven seconds after a look, and one more look comes
- **THEN** the host's watch has ended at the time of the stop, that look writes none, the next run reads the same end, and that run's first look begins a watch of its own; where a caller's settle stands as the newest watch at the stop, the end is flume host's own too

#### Scenario: One event for one run

- **WHEN** the unit test `a_watch_that_its_process_ends_reads_back_ended` has one process look twice and end its watch in the middle of the second
- **THEN** the store of the host holds one `WatchStarted` and one `WatchFinished` of it, and a process that starts later reads both times

#### Scenario: A real flume host that is stopped

- **WHEN** the end-to-end test `a_stopped_flume_host_leaves_the_end_of_its_watch` stops the program `flume host` by a SIGTERM and starts it again, and then kills it and starts it again
- **THEN** the store of the host holds the end of the first run's watch, at a time within that stop, and no end of the killed run's

### Requirement: A caller's watch has no end in the store

`WatchStarted` SHALL name the process of a caller's watch, where its start is known as a time, and SHALL name none for flume host's own. flume SHALL write a `WatchFinished` for flume host's own watch alone. It SHALL keep when a caller's settle ended in flume host's memory. A caller's watch that stands as flume host stops gets no end: a watch of flume host's own begins and ends then in its place.

#### Scenario: The watch of a caller

- **WHEN** the unit test `a_callers_watch_names_its_process_and_has_no_end` has one process run a caller's settle to its end, look, and stop while one more settle of a caller's stands
- **THEN** each start of a caller's names the process, the look's names none, the end of the first settle writes nothing, and the stop writes a start and an end of flume host's own

### Requirement: A look is the net under the events

Each look after the first SHALL find from memory alone each place on which
something is pending that nothing announced, each whose time came a minute or
more ago with no ring, and each exit that a watch heard and told nobody of. It
SHALL say each in flume's log, as a fault of flume's own that names the place
and what was missed
(residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).

#### Scenario: An exit that nobody announced

- **WHEN** the unit test `the_net_says_an_exit_that_nobody_announced` has the watch on an agent hear its exit where nobody takes the ends, and three minutes pass
- **THEN** the clock settles the place, and flume's log holds one line that says a fault of flume's own, naming the place and the agent

#### Scenario: A ring that did not come

- **WHEN** the unit test `the_net_says_a_time_that_the_clock_did_not_ring_for` lets a place's time pass by a minute with no ring
- **THEN** the next look says so in flume's log, naming the place

### Requirement: An agent that ended before its watch was armed is no fault

Where a watch finds its agent ended as it is armed, a settle of the agent's own
place that armed it SHALL take that exit. Any other reader SHALL hand the end on
to the place's queue (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: An agent that ended while flume host was down

- **WHEN** the unit test `an_exit_found_as_its_watch_is_armed_is_no_fault` ends one agent while flume host is down and starts the host, and then has a place's own settle arm the watch on an agent that ended
- **THEN** the host's start hands the first end on once, the settle takes the second, and no look finds a fault

### Requirement: A sleep of the computer is no fault

A look SHALL count how late a ring is by the time that the computer was awake.
Where the computer slept five seconds or more since the last look, the look
SHALL say so in one line of flume's log, with how long it slept, and SHALL say
no fault of a time that came due meanwhile.

#### Scenario: A computer that slept

- **WHEN** the unit test `a_sleep_is_said_in_one_line_and_no_late_ring_is_a_fault` has a computer sleep an hour while two places wait for their time
- **THEN** the next look says one line of the sleep and no fault, both places' time is now, and a ring missed after it is a fault as before

### Requirement: flume host settles each place in its own task

flume host SHALL settle each place that an event names, and each place that
its clock rings for, in that place's own task, no more running at once than
`[host] max_settles` gives. It SHALL pass over a place that the clock rings
for while a settle of it runs. Its look SHALL take the host's own steps once
and write its end, waiting on no place's settle (places-are-independent,
workers-within-their-tools-limit).

#### Scenario: One place held at its merge queue

- **WHEN** one place's submit waits at the fake merge queue, another place's first stage delivered, and flume host looks once a minute after their last settles
- **THEN** the other place's next stage starts and the watch's end is written within its bound while the submit still waits; the same holds where the first place's confirm of its landing waits in place of its submit

#### Scenario: A place whose settle still runs

- **WHEN** a place's settle still waits at its submit when flume host settles again, and another place's last stage delivered meanwhile
- **THEN** the second settle passes the first place over and settles the other, and the first place is submitted once

#### Scenario: One settle at once

- **WHEN** `[host] max_settles` is 1, one place's settle waits at its submit, and flume host settles again with another place's first stage delivered
- **THEN** the other place's next stage starts only once the first place's settle ends

### Requirement: flume host settles no more places than it may open files for

As it starts, flume host SHALL raise its limit on open files as far as the
system lets it. Beyond two settles at once, it SHALL begin one more only where
the files it may still open are enough. A settle that finds no file free SHALL
give its turn back and be tried again after a wait, said once for all that wait
together.

#### Scenario: More places than files

- **WHEN** the unit test `a_start_opens_no_more_files_than_the_limit` wakes 100 places in a process that may open 64 files, each settle holding some of them, with settings that allow 100 settles at once
- **THEN** each place is settled once, and no settle finds no file free

#### Scenario: No file free

- **WHEN** the unit test `a_settle_that_finds_no_file_free_is_tried_again` has two settles end in words and one in a panic for want of a file
- **THEN** each place is settled once, and flume host's lines say the lack once

#### Scenario: A slow place where files are few

- **WHEN** the unit test `a_slow_place_holds_no_other_where_files_are_few` holds one place's submit while no file is free, and wakes five more places
- **THEN** the five are settled while the first still waits

### Requirement: A launch's readiness runs beside its place's task

Under flume host, the readiness of a launch that a settle or an ask of
its socket makes SHALL run beside the task of its place, the place
being made meanwhile, and its conclusion SHALL start the stage that
follows it, so the settle or the ask waits on none of that readiness
(a-readiness-runs-beside-its-places-task).

#### Scenario: A readiness that runs long

- **WHEN** flume host's cores launch a place whose fake readiness waits until it is let go
- **THEN** the launch answers while the readiness waits, the place being made; once the readiness ends, the place is live and its first stage begun

### Requirement: The resident follows the repositories its merge queue can move

The resident SHALL follow, on one subscription to the merge queue's
resident, the repository of each live place whose submission is in
flight, a refused one its caller waits on among them, and of each base
place, read from held state alone, and no other; it SHALL ask nothing
while it follows none, and SHALL hold the subscription again a minute
after it ended, looking over the host each minute meanwhile. It SHALL read what
to follow again as each place's settle ends (124, 203, 225; record 0082).

#### Scenario: A chore followed while in flight

- **WHEN** a chore works, is submitted and stays open, and then lands
- **THEN** no repository is followed while it works, its repository while its submission is open, and none once it landed and was tidied

#### Scenario: A refused chore followed while it waits

- **WHEN** a chore works, the fake merge queue refuses its submit, and its caller then drops it
- **THEN** no repository is followed while it works, its repository while it waits on its caller after the refusal, and none once it was dropped and tidied

#### Scenario: The newest set followed

- **WHEN** the resident's settles give one repository, then two, then none
- **THEN** its subscription follows each set in turn

#### Scenario: A submission that begins

- **WHEN** the unit test `a_places_settle_that_ends_moves_what_the_subscription_follows` ends a place's settle that began a submission in a second repository
- **THEN** the subscription follows both, with no settle of the host

#### Scenario: A subscription that ended

- **WHEN** the subscription ends a second after the resident starts
- **THEN** it is held again a minute later, and the minute's settle ran meanwhile

### Requirement: The resident hears sluice on sluice host's socket

The sluice profile's subscription SHALL connect to sluice host's socket,
say its hello, ask a subscription and add and remove each followed
repository's folder, starting no sluice command and no sluice host; a
document SHALL be a change of each branch whose records' version, revision
or gone moved since the folder's last, and of no other, told by each
followed repository of that folder as its places name it, and an error line or no
socket SHALL end it with words (record 0082).

#### Scenario: Followed, heard and ended

- **WHEN** a stand-in sluice host answers on a socket, sends a folder's first document, the same reading again, a document of a folder not followed, then a document whose branch's version moved, then the followed set changes, then it sends an error line
- **THEN** flume said its hello, asked the subscription and added the folder, heard a change only at the moved version, removed the old folder and added the new, and the subscription ended naming the error's words

#### Scenario: Nothing to follow, then no sluice host

- **WHEN** nothing is followed, then one repository is, and nothing answers on the socket
- **THEN** nothing is asked while nothing is followed, and the subscription ends naming the socket

#### Scenario: The socket is sluice's

- **WHEN** sluice's state folder is under a given `XDG_STATE_HOME` and `SLUICE_USER_SCRATCH` names the user's directory
- **THEN** the socket is `host-<key>.sock` there, the key the first 10 hex digits of the SHA-1 of the resolved state folder

### Requirement: flume host listens on its socket

`flume host` SHALL listen on `host-<key>.sock` in the user's own
directory, `flume-<uid>` in `/tmp` resolved or `$FLUME_USER_SCRATCH`,
the key the first 10 hex digits of the SHA-1 of flume's resolved state
folder, and SHALL answer a client's hello with its version, its
protocol, its process and when it started
(flume-host-serves-status-and-its-subscription-on-its-socket;
residents-speak-json-lines-over-a-unix-socket).

#### Scenario: The socket's name

- **WHEN** flume's state folder is under a given `XDG_STATE_HOME` and `FLUME_USER_SCRATCH` names the user's directory
- **THEN** the socket is `host-<key>.sock` there, the key the first 10 hex digits of the SHA-1 of the resolved state folder

### Requirement: flume host serves status and a subscription to it

After the hello, `flume host` SHALL answer `status` with one `document`
line, the answer of `flume --json status`, and close the connection. It
SHALL answer `subscribe` with a `document` at once and another at each
change of the answer, until the client closes the connection. Each ask
MAY name a place and ask each place's line. A line that flume host
cannot read SHALL get one `error` line, and the connection SHALL close
(flume-host-serves-status-and-its-subscription-on-its-socket).

#### Scenario: A status

- **WHEN** a client says its hello and asks `{"ask":"status","line":true}`
- **THEN** flume host answers its version, protocol and pid, then one `document` holding the answer, and closes the connection

#### Scenario: A subscription

- **WHEN** a client subscribes, the answer stays the same at one change, and then differs at five changes made together
- **THEN** the client gets the first document, nothing at the change with the same answer, and one document for the five changes

#### Scenario: Only an age grew

- **WHEN** the unit test `an_age_that_grew_sends_no_document` has a client subscribe, moves the host's clock by 30 seconds and names a place whose facts stay the same
- **THEN** the client gets no document, and a `status` asked then gives each age 30 seconds higher

#### Scenario: An ask it does not know

- **WHEN** a client asks `{"ask":"tidy"}`
- **THEN** flume host answers one `error` line naming the line, and closes the connection

### Requirement: flume host reads status again at each change

At each change, `flume host` SHALL read again the parts of its status that the change names and the host's own part, and no other place and no repository. Where the host's part shows that an agent of another place started or ended, that is a change of that place, and it SHALL be read too. The changes of two seconds SHALL make one read for a subscription (one-read-in-flight; flume-host-answers-status-from-the-status-it-keeps).

#### Scenario: Read again after a settle

- **WHEN** the resident settles a place while a client subscribes
- **THEN** that place is read again, and a document is sent where the answer changed

#### Scenario: One place of 200 changes

- **WHEN** the test `one_changed_place_of_200_is_the_one_place_read` has a client subscribe over 200 places in 30 repositories, naming the 30, and commits a change of one place
- **THEN** the client gets a document that holds the change, the facts of that one place are read once, the facts of the other 199 are not read, none of the 30 repositories is opened for its part, and the merge queue is asked about none of the other 29

#### Scenario: An exit in another place

- **WHEN** the unit test `an_exit_in_another_place_shows_in_the_same_document` changes place A after the agent of place B exited, which nothing told flume host of
- **THEN** the read after the change of place A finds the exit and reads place B too, and that same document holds the change of A and the exit of B

### Requirement: An ask of one place reads the others for their agents alone

For an ask of one place, `flume host` SHALL read each fact of that place, and of each other place that a change named only its held state and its agents, which the host's part shows. The rest of such a place SHALL be read with the next ask that shows it (`flume-host-answers-status-from-the-status-it-keeps`).

#### Scenario: One place asked for while others changed

- **WHEN** the unit test `a_status_of_one_place_reads_the_others_for_their_agents_alone` changes three places, one of whose agents exited, asks for the status of the first, and then for that of every place
- **THEN** the first ask reads the history of the first place once and no history or tree of the others, its host's part equals the one of the second ask, and the second ask reads the other two once and the first no more

### Requirement: A submit is counted with its answer

Before flume calls the merge queue to submit a place, it SHALL mark the
place as submitting and SHALL NOT count the submit. One write SHALL
count the submit, clear the mark and record the merge queue's answer:
the entry, the request or the refusal with its words, or, for a refusal
the base's records show is no outcome, the landing or open entry there.
No reader SHALL find a submit counted without its answer. Status SHALL
give `submitting` while the mark stands (48, 111, 124, core.14,
core.16).

#### Scenario: A reader between flume's writes

- **WHEN** a settle submits the place and the fake store reads it just before each write. The fake merge queue answers with a request, an entry or a refusal
- **THEN** a read finds the place submitting with no count. No read finds a submit counted with no request, entry or verdict. At the end, the place has one submit and no mark

#### Scenario: A refusal at submit

- **WHEN** the fake merge queue refuses the submit, and its records hold no landed or open entry of the place's branch
- **THEN** the write that counts the submit gives the refusal as its verdict and the place waits on its caller with the merge queue's words

### Requirement: flume host settles the place a hook asks for

After the hello, `flume host` SHALL answer `settle` with one `taken`
line and close the connection. The ask names a place by its location.
Then flume host SHALL settle that place itself. A settle that started
SHALL end before flume host ends, at its last step or where the stop
ends its wait on the merge queue (121, one-resident-per-tool,
nothing-detached, workers-end-with-their-owner,
a-session-in-a-herdr-pane-is-herdrs-child-and-flume-owns-its-place).

#### Scenario: A settle with no wait

- **WHEN** a client asks `{"ask":"settle","place":"/p"}`
- **THEN** flume host answers `taken`, closes the connection, and settles `/p` one time without a read of its agent

### Requirement: flume host reads the agent's quiet on its own clock

Where a `settle` ask says `on_quiet`, `flume host` SHALL first read the
place's agent until it is quiet, for up to 60 seconds by its own clock.
Then it SHALL settle the place as the quiet of its agent starts a
settle. A stop of flume host during that read SHALL end the read, and
flume host SHALL not settle the place (121, workers-end-with-their-owner).

#### Scenario: A settle asked once the agent is quiet

- **WHEN** a client asks `{"ask":"settle","place":"/p","on_quiet":true}`, and the agent is quiet at the third read
- **THEN** flume host answers `taken` and closes the connection, reads the agent three times one second apart, and then settles `/p` one time

#### Scenario: An agent that never goes quiet

- **WHEN** a client asks to settle `/p` on its quiet, and the agent is never quiet
- **THEN** flume host settles `/p` one time, 60 seconds after the ask by its own clock

#### Scenario: A stop during the read of the quiet

- **WHEN** a stop comes to flume host while it reads the agent of a place that a client asked to settle on its quiet
- **THEN** flume host ends with no settle of that place

### Requirement: A submit reads the base's records first

Before any submit of a place, its due one or a caller's retry naming
it, flume SHALL read the newest entry of the place's branch on its base,
the place's own as a settle reads it. Where that entry landed on the
base, the place's work SHALL be over, landed, and flume SHALL submit
nothing, across a restart of flume host too
(`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`;
99, 111, 113, 124).

#### Scenario: A retry after a restart reads the landing

- **WHEN** flume host keeps watch and a fix's submit opens a request in the fake merge queue, then the host restarts, an intake takes the request in, and the entry lands, its outcome delivered to the request alone, and then the caller retries naming the submission
- **THEN** the fake merge queue is given one submit, and the place's work is over, landed

### Requirement: A submit anew keeps the place's open entry

Where the merge queue refuses a submit, or answers it with the request
that the place's open entry was taken in from, flume SHALL read the
base's records as before the submit. A landing there SHALL end the work
in the write that counts the submit, and an open entry there SHALL stay
the place's submission, with no verdict
(`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: A submit anew while the entry is under test

- **WHEN** flume host keeps watch and a fix's submit opens a request in the fake merge queue, then the host restarts and an intake takes the request in, and while the entry is open the caller retries naming the submission, which the fake merge queue refuses with the forge's words for a branch that holds nothing left to merge, or answers with the same request
- **THEN** the fake merge queue is given two submits, the entry is the place's submission with no verdict and no wait, and once the entry lands the next settle ends the place's work, landed, with no submit more

### Requirement: A place refused at submit stays pending

A live place that waits on its caller after the merge queue refused its submission SHALL be pending, its submission in flight until the base's records decide it. A watch's settle SHALL read it, and SHALL ask its inbox nothing. Where the records hold neither a landed nor an open entry of its branch, the refusal SHALL stay its verdict (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`; 112, 225).

#### Scenario: A refusal the records hold nothing for

- **WHEN** flume host keeps watch, the fake merge queue refuses a fix's submit, its records hold no entry of the fix's branch, and the watch settles twice
- **THEN** each of the watch's settles reads the fix's branch from the fake merge queue and asks its inbox nothing, the fix waits on its caller with the merge queue's words, and the fake merge queue is given one submit

### Requirement: A landing read after a refusal ends the work

Where the base's records hold the branch of a place that waits on its caller after a refusal landed on its base, a settle SHALL make the place's work over, landed, and SHALL submit nothing (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`; 113).

#### Scenario: A landing after a lost answer

- **WHEN** flume host keeps watch, a fix's submit opens a request in the fake merge queue whose answer is lost, so flume reads the submit refused, and then an intake takes the request in and its entry lands
- **THEN** the watch's next settle ends the fix's work, landed, and the fake merge queue is given one submit

### Requirement: An open entry read after a refusal becomes the place's submission

Where the base's records hold an open entry of the branch of a place that waits on its caller after a refusal, waiting, under test or held, a settle SHALL make that entry the place's submission with no verdict, and the wait on the caller SHALL end. The settles after it SHALL read it as any open submission (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`; 124).

#### Scenario: An entry under test after a lost answer

- **WHEN** flume host keeps watch, a fix's submit opens a request in the fake merge queue whose answer is lost, so flume reads the submit refused, and then an intake takes the request in
- **THEN** the watch's next settle makes the entry the fix's submission with no verdict and no wait, once the entry lands the settle after it ends the fix's work, landed, and the fake merge queue is given one submit

#### Scenario: A held entry after a lost answer

- **WHEN** flume host keeps watch, a fix's submit opens a request in the fake merge queue whose answer is lost, so flume reads the submit refused, and then an intake takes the request in and the fake merge queue holds the entry's landing with the forge's words
- **THEN** the watch's settles make the entry the fix's submission, and the fix waits on its caller to retry code with the forge's words, takes no verdict and counts no send-back

### Requirement: flume host's answer to a hello names its version, revision and build

flume host's answer to a client's hello SHALL give `version`, the
version of its package or empty where it has none, and `revision` and
`build`, as `flume --version` names them, beside `protocol`, `pid` and
`since` (residents-speak-json-lines-over-a-unix-socket;
`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: The answer to a hello

- **WHEN** a client says its hello to flume host's socket, served in the kit
- **THEN** flume host answers one line holding `version`, the version of its package or empty where it has none, `revision`, `build`, `protocol`, `pid` and `since` (`flume_hosts_answer_names_its_version_revision_and_build` in `crates/flume/src/served.rs`)

### Requirement: flume host observes every live start before it watches for anything else

When flume host starts, after a reboot too, it SHALL open its stores and bind its socket, then observe every live start of every place: a start whose agent exited SHALL close as it stood by its stage's own step, freeing its room; one observed unknown SHALL hold its room, said once; a living one SHALL have its watch armed. The stages waiting for room SHALL start next, and only then its claims, subscription, keepers and settles (`every-step-of-a-start-reads-whether-its-agent-lives-first`).

#### Scenario: A restart after a reboot

- **WHEN** the unit test `flume_host_observes_every_live_start_before_it_watches` starts the resident over a core holding two begun starts, one whose fake terminal agent ended while flume host was down and one that still runs, and a fake merge queue whose subscription logs its hold
- **THEN** the core's log holds the host start's observation of both starts before the subscription's hold and before the first settle, the host start closes the first start lost and leaves the second begun, and flume host says once how many live starts it observed and closed

#### Scenario: The host start frees room for what waits

- **WHEN** the unit test `the_host_start_closes_each_exited_start_and_starts_what_waits` builds a core over a host of two agents holding a fix whose code start was starting when the host stopped, its fake terminal agent gone, a fix whose watch's sender is out of reach, and a third fix waiting for room behind them, and runs the host start alone, with no settle
- **THEN** the first fix's code reads never begun with its room free, the waiting fix's code has started, the second fix's start is written unknown with one record in its place's trace, and nothing was stopped

### Requirement: An agent's end settles its place alone

Each end that a watch hears of an agent, and each loss of a watch's sender, SHALL name the start whose agent it is and that start's place. flume host SHALL take it to the queue of that place at once, whatever else it waits for, and SHALL settle that place and no other for it (`an-agent-lives-until-its-machine-sends-its-exit`, `flume-host-decides-each-places-events-in-turn`).

#### Scenario: Each end goes to its own place

- **WHEN** the unit test `each_end_heard_goes_to_its_own_place_at_once` runs the resident over a paused clock, and the ends of two places' agents come, some of them while a change of the merge queue gathers
- **THEN** each end is taken to its own place at once, in the order heard, and none settles the host

### Requirement: Ends of one place are served by one settle

Ends of one place that come before its settle runs SHALL be that settle's, and those that come while it runs SHALL make one settle after it. The place's settle each minute SHALL read what each watch heard, and SHALL ask no agent and no process whether it lives (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: One end settles one place

- **WHEN** the unit test `one_agents_end_settles_one_place` has three places at work and the agent of one ends, and two more ends of a place come while that place's settle waits at its submit
- **THEN** the first end settles its place once and neither of the others, and the two that came during a settle settle their place once more after it

### Requirement: flume host's start waits on no merge queue

flume host's start SHALL read each start's agent from its terminal and the host's own records alone, and SHALL take no step of a place that reads the merge queue: no submission's outcome, take, forecast, conflict's entries or tidy. The merge queue's part of each place SHALL wait for the place's own settle once the watch runs, so a merge queue that does not answer holds no place at the host's start (`every-step-of-a-start-reads-whether-its-agent-lives-first`, `places-are-independent`).

#### Scenario: The host start waits on no merge queue

- **WHEN** the unit test `the_host_start_waits_on_no_merge_queue` builds a core over a fix whose code start was begun when the host stopped, its deliverable committed and its fake terminal agent gone, runs the host start alone, and then settles the place
- **THEN** the host start reads code delivered with its room free and asks the fake merge queue nothing, and the settle after it submits the fix

### Requirement: A stop of flume host ends each wait on the merge queue

At a stop, flume host SHALL end each wait on an answer of the merge queue's resident: each settle's, status read's, claim's, submitter's act's and fetcher's, and its subscription's. The call that waited SHALL end there, recording no refusal, and no call SHALL ask the merge queue after. flume host SHALL then write why it ends (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`, `a-resident-writes-why-it-ends`).

#### Scenario: A submit waiting at a stop

- **WHEN** the unit test `a_stop_ends_a_settle_that_waits_on_its_merge_queue` has a watch's settle submit a fix whose submit waits at the fake merge queue, and stops the resident's tasks
- **THEN** the tasks end within 2 seconds, and the fix's held state reads submitting, with no submit counted, no verdict and no end to its recipients

#### Scenario: flume host stopped while sluice host is silent

- **WHEN** the end-to-end test `flume_host_stops_while_its_merge_queue_is_silent` serves flume host beside a stand-in sluice host that answers each hello and no ask, asks the status of a repository that binds sluice, and sends flume host a SIGTERM while the stand-in holds the ask
- **THEN** flume host exits within 10 seconds, under launchd's 20, and its log's last line ends with `flume host: ends: signal SIGTERM`

### Requirement: A stop of flume host waits for no idle client

At a stop, flume host SHALL end each connection that waits for its client's hello or ask, and SHALL give a client 2 seconds at most to take the line that flume host is writing to it (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A client that says nothing

- **WHEN** the unit test `a_stop_waits_for_no_idle_client` has one client connect and say nothing, a second say its hello and ask nothing, and a third read none of a status larger than the socket's buffers, and stops the server
- **THEN** the server ends within 3 seconds

### Requirement: flume host marks at its start what its last run left unanswered

When flume host starts, before it answers its socket, it SHALL mark each submit and each take that a place's held state says is being asked as cut off, since flume host alone asks them and its last run ended before their answer. It SHALL ask the merge queue nothing to do so. A place whose submit is marked cut off SHALL be pending, whatever holds its submission (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`, `a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: A submit left at a stop

- **WHEN** the unit test `the_start_marks_each_ask_its_last_run_left` holds a fix marked submitting, a base place marked asking a take and a fix with neither, and runs the mark
- **THEN** the first two are marked cut off and pending, the third is unchanged, and the fake merge queue was asked nothing

### Requirement: A submit cut off goes on from the merge queue's records

The next settle of a place whose submit was cut off SHALL read the merge queue's records of its branch first. An entry there that was not there before that submit SHALL become the place's submission, counted once, with no submit more. Where there is none, flume SHALL submit the place again. Where the records cannot be read, it SHALL do neither, and the settle after SHALL read them again (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: The merge queue made the entry

- **WHEN** the engine scenario `submit: a submit a stop cut off is taken from the merge queue's records, or asked again where they hold none` stops a fix's submit at the fake merge queue, which makes its entry all the same, starts the host again, and settles twice while the records cannot be read and once they can
- **THEN** the first of those settles changes nothing, the next makes the entry the fix's submission, counted once, the fake merge queue was given one submit, and the entry's landing ends the fix's work

#### Scenario: The merge queue never got it

- **WHEN** the same scenario stops the submit of another fix before the fake merge queue makes anything of it, starts the host again and settles
- **THEN** the fix is submitted, counted once, with no verdict and no wait on its caller

### Requirement: A submit with no answer is asked again after a while

Where a submit got no answer and the merge queue's records hold nothing of it, flume SHALL record its end with the words that were said, uncounted. It SHALL ask again by itself at the first settle after a wait: 1 minute after the first, then 5, 15 and 30 minutes. It SHALL ask under the same number, so the merge queue makes no second submission (`every-act-of-flume-is-safe-to-repeat`). A caller's retry in a wait SHALL submit at once.

#### Scenario: No answer once

- **WHEN** the engine scenario `submit: a submit that got no answer is asked again by itself after a while, as the same submission, and lands once` has the fake merge queue give no answer to a fix's submit and make nothing of it, starts the host again, and settles 59 and 60 seconds on
- **THEN** the first of those settles submits nothing, the second submits under the number 1 again, counted once, and the one entry's landing ends the fix's work

### Requirement: The records are read before a submit is asked again

Once a submit got no answer, and before each time flume asks again, it SHALL read the merge queue's records of the place's branch. A landing there SHALL end the place's work, landed, and an open entry there SHALL become the place's submission, with no submit more (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated`).

#### Scenario: No answer, and the work is there

- **WHEN** the engine scenario `submit: a submit that got no answer is not asked again where the merge queue's records or the base hold its work` has the fake merge queue make the entry of a fix's submit and give no answer, and gives no answer to another fix's submit, whose branch a hand then lands
- **THEN** the entry becomes the first fix's submission, the second fix's work ends, landed, and each was submitted once

### Requirement: A place whose submits get no answer waits on its caller after five

Once 5 submits in a row got no answer, the place SHALL wait on its caller with the last words, as after a refusal. Until then, status SHALL give how many got no answer, the last words and when flume asks again.

#### Scenario: No answer to the end of the tries

- **WHEN** the engine scenario `submit: a submit that gets no answer in five tries leaves the place waiting on its caller with the last words` has the fake merge queue give no answer to 5 submits of a fix, and settles one second before the end of each wait and at its end
- **THEN** each wait's end submits once and nothing before it does, the fix then waits on its caller with the fifth submit's words, and a day later nothing more was submitted

### Requirement: A refused submit is never asked again by flume itself

flume SHALL never ask again by itself for a submit that the merge queue refused. What tells a refusal from no answer SHALL be the merge queue's answer, never its words.

#### Scenario: A refusal is asked once

- **WHEN** the engine scenario `submit: a submit the merge queue refuses is never asked again by itself` has the fake merge queue refuse a fix's submit, and settles hourly three times
- **THEN** the fake merge queue was given one submit, and the fix waits on its caller with its words

### Requirement: An entry the merge queue gives back stays the place's own

Where the merge queue answers a submit with the entry that was the branch's newest before it, as it does for a submit asked again at the same head, that entry SHALL be the place's submission, and flume SHALL never hold it as an earlier submission of the branch, which the place does not read as its own (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: A submit asked again at one head

- **WHEN** the engine scenario `submit: an entry the merge queue gives back stays the place's submission` retries the submission of a fix whose entry waits, the fake merge queue giving the same entry back, and the entry then lands with no outcome in the fix's inbox
- **THEN** status gives that entry as the fix's submission after the retry, and the next settle ends the fix's work, landed

### Requirement: A script that merged its base and left no change ends its place

Where a command took in the base's revision that its place conflicted with, and the files at the head are then that revision's own, the place SHALL end as one with no change, though its branch holds commits its base lacks. Where a change is still in the files, the place SHALL be submitted. The branch SHALL go with the place (`a-branch-goes-only-when-its-base-holds-each-change-of-it`).

#### Scenario: Two quick versions of one tool

- **WHEN** two places of update@1 each commit a version of one pin, the newer lands first, the older conflicts and its move runs again; the move merges the revision that the conflict was tested against, takes that revision's side, commits the merge and exits 4, which the kind reads to `passed`, while the copy's `origin/<base>` still lags behind that revision
- **THEN** the older place's work is over as `done`, the merge queue got one submission of it and no second, no agent opened, its branch is removed, and the settle names no branch kept

#### Scenario: An agent's repair is still in the files

- **WHEN** the older place's branch also holds an agent's repair of another file, and its move merges, takes the revision's side of the pin, commits and exits 4
- **THEN** the files differ from the revision's, and the place is submitted again at its head

### Requirement: An earlier submission's end is told before the next submit sets it aside

Where the read before a submit finds the place's undecided submission failed, in conflict or withdrawn, flume SHALL record that end, by that submission's number, in the write that claims the new submit. The end SHALL start, launch and count nothing (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A withdrawal no settle read

- **WHEN** the engine scenario "submit: a withdrawal no settle read is told before the next submit" withdraws a fix's submission 1, and its caller retries the submission before any settle
- **THEN** the fix's recipient is delivered submission 1 withdrawn once, submission 2 is made and open, and no later settle tells it again

#### Scenario: A failure or a conflict no settle read

- **WHEN** the engine scenario "submit: a failure or a conflict no settle read is told before the next submit and moves the place no more" fails a bolt's submission 2, or puts it in conflict, and its caller retries the submission before any settle
- **THEN** the recipient is delivered submission 2 failed once with its key `submission/2/failed`, or `submission/2/conflict`, submission 3 is open with no verdict, and no fix is launched and no going-back counted for submission 2

### Requirement: An earlier submission left undecided is read by its id until its end is known

Where a submit replaces an undecided submission, flume SHALL keep that submission's number and id and read its entry by its id at each settle until it is decided or gone, or the place's work is over. A landing, a failure or a conflict SHALL be told once. A withdrawal SHALL be told unless flume's own submit made it (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: flume's own submit withdraws the open entry

- **WHEN** the engine scenario "submit: the withdrawal that flume's own submit makes is told to nobody" retries a fix's submission at a new head while submission 1 is open
- **THEN** the fake merge queue withdraws entry 1, no recipient is delivered it, and the fix keeps no earlier submission after the next settle

#### Scenario: The earlier one is decided as the next is made

- **WHEN** the engine scenario "submit: an earlier submission decided as the next is made is told once" has the fake merge queue fail submission 1, and in another run land it, after the read before submission 2 and before its answer
- **THEN** a later settle tells submission 1's end once, and submission 2 stays the place's own, open

#### Scenario: A refused submit withdrew nothing

- **WHEN** the engine scenario "submit: a withdrawal beside a refused submit is told" has the fake merge queue refuse submission 2 while a hand withdraws submission 1
- **THEN** the recipient is delivered submission 1 withdrawn once

#### Scenario: An earlier entry that cannot be read

- **WHEN** the engine scenario "submit: an earlier submission that cannot be read is kept" makes the read by its id fail for two settles, then answer with a failure
- **THEN** the first two settles tell nothing and keep it, and the third tells the failure once

### Requirement: flume submits nothing while it cannot read what became of the last submission

Where a place has a submission with no verdict, and the merge queue's records cannot be read before a submit, flume SHALL submit nothing. A due submit SHALL wait for the next settle, and a caller's retry SHALL be refused, saying so (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: The records cannot be read

- **WHEN** the engine scenario "submit: nothing is submitted while the last submission's end cannot be read" makes the fake merge queue unreadable, and the caller retries the submission of a fix whose submission 1 is undecided
- **THEN** the retry is refused naming the read and its words, the fake merge queue logs no second submit, and the fix keeps submission 1 as it was

### Requirement: An inbox's outcome of an earlier submission is told, then confirmed

Where an inbox gives an outcome of an earlier submission whose end flume has not told, the settle SHALL record that end and then confirm it. Where the write is refused, it SHALL confirm nothing (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: The inbox finds it first

- **WHEN** the engine scenario "submit: an inbox's outcome of an earlier submission is told and then confirmed" has the fake inbox give submission 1's failure while submission 2 is open, the first time while every write of the place is refused
- **THEN** the first settle confirms nothing, the second records submission 1 failed and then confirms it, and submission 2 stays open with no verdict

### Requirement: A decided record is acted on where the inbox gave nothing of it

Where the records hold the place's own submission failed or in conflict, and that settle's inbox was read and gave no outcome of it, the settle SHALL act on the record as on the inbox's outcome. The same outcome, given by a later inbox, SHALL only be confirmed (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: An outcome no inbox gives

- **WHEN** the engine scenario "submit: a decided record is acted on where the inbox gives nothing of it" fails a change's submission in the fake merge queue's record alone, then has a later inbox give the same failure
- **THEN** the settle sends the change back to code once with the record's words, its recipient is delivered the failure once, and the later inbox's outcome is confirmed with no act

### Requirement: An entry decided after a lost answer is the place's submission

Where a place waits on its caller after a refusal, and the records hold a decided entry of its branch newer than the newest one before the submit, a settle SHALL make that entry the place's submission and act on its end (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: The submit's entry failed before flume read it

- **WHEN** the engine scenario "submit: an entry decided after a lost answer is acted on" loses the answer of a fix's submit, whose entry the fake merge queue makes and then fails, and in another run withdraws, before the next settle
- **THEN** that settle acts on the failure as the submission's, or leaves the fix waiting with the withdrawal, its recipient is delivered it once, and the fake merge queue is given one submit

### Requirement: A live entry read during that wait becomes the place's submission

Where a place waits because the merge queue held nothing of it, and a settle reads a live entry of its branch on its base, whoever sent it, that entry SHALL become the place's submission and the wait SHALL end (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: A hand sends the branch

- **WHEN** the engine scenario "submit: a hand's entry ends the wait and is followed to its landing" submits a waiting fix's branch by hand, settles, lands it and settles
- **THEN** the first settle ends the wait and the line says `submitted`, the second ends the fix's work, landed, and flume made no submit more

### Requirement: A submission withdrawn for a newer entry of its branch is told, and the newer one followed

Where the place's undecided submission is read decided, other than landed, while a newer live entry stands for its branch on its base, a settle SHALL tell the end as an earlier submission's and make the live entry the place's submission. It SHALL count that entry as one submission more, so that each end keeps its own number (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A hand's submit withdraws flume's

- **WHEN** the engine scenario "submit: a submission a hand's replaced is told withdrawn, and the hand's followed" submits a fix's branch by hand while submission 1 is open, then withdraws the hand's entry
- **THEN** the recipient is delivered submission 1 withdrawn and, after the hand's entry is withdrawn, submission 2 withdrawn, each once

### Requirement: A request the merge queue has not taken in is read at most once in five minutes

While the place's submission is a request with no entry, a settle SHALL read the request once five minutes have passed since its submit or its last read. One that is closed, gone or a draft SHALL have the place wait on its caller, its words saying which. An open one SHALL end such a wait. Status SHALL make no such read (`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The request is closed, gone or a draft

- **WHEN** the engine scenario "submit: a request closed, gone or a draft has its place wait on its caller" closes a fix's request, then takes it away, then gives it as a draft, settling at one, five, ten and fifteen minutes of the fake clock
- **THEN** the fake merge queue logs no read of the request at one minute and one at each of the others, and from the first read on the fix waits on its caller with words naming the request and its state

#### Scenario: The request is open again

- **WHEN** the same scenario then opens the request again and settles at twenty minutes
- **THEN** the wait ends and the line says `submitted`

### Requirement: A submit and a take carry the place's priority

Each submit and each take SHALL give the merge queue the priority the place has as it is made, zero and negative numbers too, and flume SHALL choose none. A submit at the own head of the place's live entry SHALL give that entry's priority instead, so that the entry stays (`a-submission-carries-its-places-priority`).

#### Scenario: A change of priority goes with the next submission

- **WHEN** the engine scenario "submit: each submission carries its place's priority" submits a fix of priority 5, whose caller then sets -2, and the fix delivers a new head and is submitted again, and a base place of priority 3 is submitted by name and asked a take
- **THEN** the fake merge queue logs the submits at 5, -2 and 3 and the take at 3

#### Scenario: The entry given back keeps its priority

- **WHEN** the engine scenario "submit: a submit at a live entry's head names that entry's priority" changes a fix's priority from 5 to 9 while its entry is open, and its caller retries the submission at the same head
- **THEN** the fake merge queue logs the second submit at 5 and gives the entry back, which stays the fix's submission

### Requirement: Work that waits on a held branch is told of once for each hold

Where the merge queue says that a hold on the base keeps a live place's submission waiting, the settle that reads it SHALL record one end of the place naming the branch, the check and the file. It SHALL record one for each hold, however many settles, notices or submissions read it (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: Told once

- **WHEN** the engine scenario "branch held: whoever launched the work is told once, and the work goes on waiting" holds `main` on `root:format` and `src/lib.rs` with a fix's submission open, and settles the fix three times
- **THEN** each of the fix's recipients is delivered one end naming `main`, `root:format` and `src/lib.rs`, and the later settles record nothing

#### Scenario: A second hold

- **WHEN** the engine scenario "branch held: a second hold of the branch is told again" ends the first hold and holds `main` again later on the same check and file
- **THEN** the recipient is delivered a second end, under another key

#### Scenario: Submitted again during the hold

- **WHEN** the engine scenario "branch held: a submit made during the hold is told nothing more" retries the fix's submission at a new head while the hold stands, and the merge queue gives a notice for the new entry
- **THEN** the recipient is delivered nothing more, and the new entry's notice is confirmed

#### Scenario: A hold that ended unread

- **WHEN** the engine scenario "branch held: a hold that ended before a settle read it is told to nobody" holds `main` and ends the hold before any settle
- **THEN** no recipient is delivered anything of the hold

### Requirement: A hold on the branch moves nothing of the place

A hold on the base SHALL leave the place's submission open and undecided. It SHALL start no stage, launch no fix, count no going-back, write no wait on the caller and submit nothing (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: Held, then landed

- **WHEN** the engine scenario "branch held: whoever launched the work is told once, and the work goes on waiting" ends the hold after three settles and the entry lands
- **THEN** while the hold stands the place reads `submitted` with one submit, no verdict and no wait, and after it the work is over as landed and the landing is delivered as an end of its own

### Requirement: A hold's notice is confirmed only once the recipients are told

flume SHALL confirm the merge queue's notice of a hold only once the write that records the hold's end for the place was made, now or before. Where that write is refused, or the merge queue cannot take the confirm, the notice SHALL stay owed, and a later settle SHALL confirm it and tell nobody twice (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A write refused, then a confirm refused

- **WHEN** the engine scenario "branch held: the merge queue's notice is confirmed only once the recipients are told" settles a held fix while every write of the place is refused, then with writes taken and confirms refused, then with both taken
- **THEN** the first settle tells nobody and confirms nothing, the second delivers the end once and leaves the notice owed, and the third confirms it and delivers nothing

### Requirement: A hold's notice is not confirmed past what flume left unread

Where the inbox that gives a hold's notice passed over a branch, or gave before it an outcome that flume did not act on, flume SHALL tell of the hold and SHALL leave its notice unconfirmed, since a merge queue may read a confirmation as covering all that it gave before (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A branch passed over beside the notice

- **WHEN** the engine scenario "branch held: a notice is not confirmed past what the inbox passed over" has the inbox pass a branch over beside a hold's notice, then give the notice alone
- **THEN** the first settle delivers the end and confirms nothing, and the second confirms the notice and delivers nothing

#### Scenario: An outcome not acted on before the notice

- **WHEN** the same scenario has the inbox give an earlier submission's failure and then the hold's notice, and refuses the write of the failure alone, then settles again with writes taken
- **THEN** the first settle delivers the hold's end and confirms neither, and the second delivers the failure, confirms both and tells the hold to nobody again

### Requirement: A hold that no inbox gives is read from the record

Where no inbox gives the hold, as for an entry taken in from a request, the settle SHALL read it from the merge queue's record of the place's own submission, by the read that it makes at each settle, and SHALL ask the merge queue nothing more for it (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: A request's entry

- **WHEN** the engine scenario "branch held: a request's entry is told of from the record" holds the base of a place whose entry an intake took in from its request
- **THEN** the recipient is delivered the end once, nothing is confirmed, and the fake merge queue logs the same calls as for a settle with no hold

### Requirement: A submission that the merge queue does not hold leaves its place waiting on its caller

Where a settle's reads are answered and give no live entry of the place, no open request of it and no outcome to act on, and the place waits on its submission alone, it SHALL wait on its caller, its words naming what the records hold. A read with no answer SHALL change nothing (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: Nothing in the merge queue

- **WHEN** the engine scenario "submit: a place the merge queue holds nothing of waits on its caller and stalls" removes a submitted fix's entry from the fake merge queue, settles, and settles again after five minutes
- **THEN** the first settle gives the fix waiting on a retry of the submission, its words saying that the merge queue holds nothing of it, and the second delivers the stall once

#### Scenario: A read with no answer

- **WHEN** the engine scenario "submit: a merge queue that does not answer changes no submitted place" makes the fake merge queue unreadable for an hour of the fake clock
- **THEN** the fix's line says `submitted` as before, and no stall is delivered

### Requirement: A landing that was set aside ends the work where it landed the place's head

Where flume has submitted a place, and the newest entry of its branch is one flume set aside, landed on its base at the place's own head, a settle SHALL make the place's work over, landed with that entry's commit. A set-aside landing of another head SHALL not (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A landing at the place's head, and one at an older head

- **WHEN** the engine scenario "submit: a landing set aside at the place's head ends its work" has a fix's submit give no entry of its own, the entry before it landed at the fix's head, and in another run at an older head
- **THEN** in the first the next settle ends the fix's work, landed with the entry's commit, and in the second the fix waits on its caller

### Requirement: A place that landed leaves no submission open in the log

The write that makes a place's work over as landed SHALL give the place's open submission its outcome, landed, whichever read of the merge queue gave the landing. `SubmissionEnded` SHALL stand before `PlaceEnded`, and the recipients SHALL get one end. A submission whose entry a later one names SHALL have the end of that later one.

#### Scenario: The merge queue lands between two reads

- **WHEN** a fix's submission lands after a settle read an inbox with no outcome, and that settle reads the merge queue's record
- **THEN** the log holds `SubmissionEnded` landed and then `PlaceEnded` landed, and the caller gets one end

#### Scenario: A landing while a submit is asked

- **WHEN** a fix's branch lands by a hand while a retry waits on the merge queue's answer to its submit
- **THEN** the write that takes the answer also holds that submission's `SubmissionEnded` landed, and the place is tidied after it

### Requirement: A drop takes the place's work out of the merge queue

Before a drop writes the place's end, flume SHALL ask the merge queue to withdraw each entry it holds of the place: its submission, waiting, under test or its landing held, each earlier one with no end, and a base place's own take. The withdrawal SHALL begin by its event, `ExternalCallStarted` of the kind `withdraw`, and a store that refuses it SHALL refuse the drop. Where the submission landed first, the place SHALL be over as landed, and the drop's answer SHALL say so.

#### Scenario: A drop while the submission is queued

- **WHEN** a caller drops a fix whose submission the merge queue holds, and in another run one whose landing the forge refused
- **THEN** the withdrawal's `ExternalCallStarted` stands before `PlaceEnded` dropped, the entry reads withdrawn, the log holds `SubmissionEnded` withdrawn, and the place is removed

#### Scenario: A landing in the moment of the drop

- **WHEN** a fix's submission lands with no settle after it, and its caller then drops the fix
- **THEN** the answer says that it landed, and the log holds `SubmissionEnded` landed and then `PlaceEnded` landed

#### Scenario: A store that refuses the withdrawal's event

- **WHEN** the store refuses the event that begins the withdrawal
- **THEN** the drop is refused with the store's words, the merge queue holds the entry, and the place stays live

### Requirement: A withdrawal that a drop could not finish is owed

What the merge queue did not take out SHALL not refuse the drop. The place SHALL be kept, status saying that the withdrawal is still owed and why, and each settle SHALL ask it again, after a restart too, until the merge queue holds nothing of the place. A request that no intake took in SHALL be owed until the merge queue takes it in or holds it no more.

#### Scenario: A drop while the merge queue cannot be reached

- **WHEN** a caller drops a submitted fix while the merge queue answers nothing, a settle runs, flume starts again, and the merge queue answers at the next settle
- **THEN** the drop is taken, status says that the withdrawal is still owed with the merge queue's words, and the last settle withdraws the entry and removes the place

### Requirement: A drop during a submit or a take records no removal before its end

While flume's own submit or take of a dropped place still runs, the drop's answer SHALL say that the withdrawal is still owed. No removal of the place SHALL begin or be recorded before that act's end (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A drop while a take is being asked

- **WHEN** a caller drops a base place while the merge queue has not answered its take, and the merge queue then answers
- **THEN** the log holds `PlaceEnded` dropped, then the take's `ExternalCallFinished` done, then one removal, which ends done

### Requirement: A dropped place's submission is given its end

The end of a submission that left the queue after the drop SHALL be recorded as `SubmissionEnded` after `PlaceEnded`. A withdrawal by a drop SHALL be told to the recipients by the drop's end alone, and any other end as a submission's (`a-drop-or-a-done-makes-the-work-over`).

#### Scenario: A withdrawal that the merge queue takes up later

- **WHEN** the merge queue answers a drop's withdrawal as asked, and the entry is then withdrawn, and in another run lands
- **THEN** the place is kept until then, and the log holds `PlaceEnded` dropped and then the entry's end

### Requirement: A landing's outcome is confirmed before the place is tidied

While the worktree of a place that landed stands, Flume SHALL read the merge queue's inbox for it once more, and SHALL confirm each outcome that the inbox gives. Such an outcome SHALL change nothing of the place, whose log holds its end. Where the inbox is not read or a confirmation is not taken, Flume SHALL keep the place, and the next settle SHALL try again, after a restart too (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A landing seen before the inbox gives it

- **WHEN** a settle reads an inbox with no outcome and then the landing in the merge queue's record, and in another run the merge queue takes no confirmation until Flume started again
- **THEN** the merge queue holds no outcome of the place unconfirmed, the log holds one `SubmissionEnded` landed before `PlaceEnded`, the caller gets one end, and the place is tidied

### Requirement: A tidied place leaves no run open in the log

Flume SHALL end each run of a place whose work is over, one that hibernates among them, before it tidies the place, by `StageStopped` where the run gave no end of its own. While the merge queue still holds a take or an earlier submission of a place that landed, Flume SHALL keep the place, and SHALL write the merge queue's end of each before it tidies the place. Such an end SHALL launch no fix.

#### Scenario: A landing while an agent runs

- **WHEN** a fix's branch lands by a hand while its code agent runs, and two settles run
- **THEN** the log holds one end of that run, and the place is tidied

#### Scenario: A base place that lands while a take is queued

- **WHEN** a base place's branch lands by a hand while the merge queue holds its take, and the take then fails
- **THEN** the base place is kept until the take failed, the log holds `BaseMergeEnded` failed, nothing is launched, and the place is tidied

#### Scenario: A base place that lands after a take was cut off

- **WHEN** a stop of Flume cuts off a base place's second take before the merge queue gets it, and the branch lands by a hand
- **THEN** the log holds that take's `BaseMergeEnded` with no record, and the place is tidied

#### Scenario: A base place that lands while its take is a request

- **WHEN** a base place's branch lands by a hand while the merge queue has not taken in the request of its take
- **THEN** the base place is kept, and its words name the request

### Requirement: A status ask takes in each message that stands

At a status ask, `flume host` SHALL list the messages that stand in the folders of the places that the ask reads, SHALL wait until each is committed or refused, and SHALL answer from a read that began after that. It SHALL wait for no act, no settle and no message written after the ask. A message that does not read SHALL hold back no answer (`flume-host-answers-status-from-the-status-it-keeps`, `a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`).

#### Scenario: A message and an ask
- **WHEN** the test `a_status_ask_takes_in_each_message_that_stands` leaves a message in a place's folder that no file event told of, and asks status while a settle is held
- **THEN** the answer holds what the message says, and comes while the settle is still held

#### Scenario: Asks at one time
- **WHEN** the unit test `a_status_ask_takes_in_each_message_that_stands_for_asks_at_once` makes three asks of one status after one message
- **THEN** the three answers hold the message, and status was read once

### Requirement: A settle of the pending places moves each place as soon as a full one would

A settle of the pending places SHALL move every place no later than a settle of every place would: a place SHALL be pending once a time it waits on has come, a stall's bound among them, while an end of it or a wake for it waits to be handed on, and while it is tidied and may go; and the settle SHALL start the stages waiting for room the host now has, whether or not a place is pending (43, 62, 70, 130, 132, 146, 225).

#### Scenario: A stall's time comes

- **WHEN** a fix waits on an answer whose agent has ended, and a caller settles with a bound of one minute four minutes after the fix began to wait and again six minutes after
- **THEN** the first settle reads nothing of the fix, and the second records its stall and delivers it to the fix's recipients (130, 225)

#### Scenario: An end handed on once its recipient waits

- **WHEN** a fix's code stage stops short needing an answer while its recipient's pane asks a question, so no notice is sent, and the recipient's pane then waits
- **THEN** the watch's next settle hands the end to the recipient by notice, and the settle after it reads nothing of the fix (43, 225)

#### Scenario: Room the host now has

- **WHEN** a fix's code stage waits for room since its pool's one account is spent until a time, no place on the host being pending, and a caller settles with a bound once that time has passed
- **THEN** that settle starts the code stage on that account (70, 146, 225)

#### Scenario: A tidied place let go

- **WHEN** a fix landed and was tidied, kept on the host for its recipient's pending end, and the recipient then confirms that end
- **THEN** the watch's next settle lets go of the place (62, 225)

#### Scenario: A base place at each watch

- **WHEN** a base place whose kind names a fix waits on its caller with no place on its branch, and a caller keeping watch settles twice
- **THEN** each settle forecasts the base place's branch against its base through the fake merge queue (203, 225)

### Requirement: A settle that names no place reads every place

`flume settle` naming no place and stating no bound SHALL settle every place on the host, a place with nothing pending among them, at a caller's or a person's asking; a move a hand makes outside flume of a place that waits only on its caller SHALL be read at such a settle or at its caller's next act on the place, and never by a watch (63, 225; S30).

#### Scenario: A waiting place landed by a hand

- **WHEN** a chore that stopped short waits on its caller, a hand lands the chore's branch through the fake merge queue, and a caller keeps watch
- **THEN** the watch's settles read nothing of the chore, and a settle naming no place and stating no bound reads its work over and tidies it, submitting nothing (S30, 63, 225)

### Requirement: A landing place with no change ends and submits nothing

Where a landing place would be submitted, due or by a retry, and the files at its head are those of the base's revision that it last took in, flume SHALL make its work over as `done` and submit nothing. A change SHALL be read by content, never by commits. A base place, a place whose own entry is open in the queue, and one whose files cannot be compared SHALL be submitted as before (`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: A script with nothing to do

- **WHEN** update@1 reads its move's exit 4 to `passed`, and the move exits 4 with nothing committed
- **THEN** the place's work is over as `done`, no agent opens, the merge queue is asked for no submission, the store holds `PlaceEnded` `done`, and the worktree and the branch are removed

#### Scenario: Commits that add up to nothing

- **WHEN** a fix's agent commits a change and then a commit that takes it back, and its stage delivers
- **THEN** the place's work is over as `done` with nothing submitted, its worktree and its branch are removed, and the settle names no branch kept

#### Scenario: The base moved on

- **WHEN** a place changed nothing, and its base gained a commit that the place never took in
- **THEN** the place's work is over as `done` with nothing submitted

#### Scenario: The base's own change taken in

- **WHEN** a place holds a change of one file, and merged a newer revision of its base that changed another
- **THEN** the place is submitted

#### Scenario: Files that cannot be compared

- **WHEN** git's history cannot give the files at the place's head
- **THEN** the place is submitted

#### Scenario: A store that refuses the end

- **WHEN** the fake drive store refuses the end of a place that changed nothing, and then takes events again
- **THEN** the place stays live with nothing submitted, and the next settle makes its work over as `done`, once

### Requirement: A subscription stays open however long nothing changes

`flume host` SHALL put no bound on how long a subscription waits for a change or for its client to close the connection. The bound on a client's hello and on its ask SHALL end with the ask (flume-host-serves-status-and-its-subscription-on-its-socket).

#### Scenario: A subscription with no change for minutes

- **WHEN** the unit test `a_quiet_subscription_stays_until_its_client_closes_it` has a client subscribe, the answer stays the same for three minutes on a paused clock, and then differs
- **THEN** the connection stays open, the client gets the new document on it, and flume host ends it once the client closes it

### Requirement: A read of the held state is no change

An event that only says that a file of flume's state folder was opened, read, or closed after a read SHALL count as no change. An event of flume's log, of a lock or of a file of flume's stores SHALL count as none either (`flume-host-answers-status-from-the-status-it-keeps`).

#### Scenario: A read and a write of one file

- **WHEN** the unit test `a_read_of_the_held_state_changes_nothing` gives the watch each event of an open and a read of a place's file, each event that makes, writes, renames or removes it, and a write of flume's log, of a lock and of a store's file
- **THEN** only the events that make, write, rename or remove the place's file count as a change

### Requirement: Each change names the parts of the status that it changed

A settle, a commit, a message and a file event in a place's folder SHALL name their place. A change of no place SHALL name the host's part, and one that does not say what it changed SHALL name every part (flume-host-answers-status-from-the-status-it-keeps).

#### Scenario: A change that names nothing

- **WHEN** the unit test `a_change_names_its_parts` is given a commit of a place, a commit of no place, a file event in a place's folder, one outside every place's folder, the open of a store, and a change that does not say what it changed
- **THEN** the first and the third name their place, the second and the fourth name the host's part, and the last two name every part

### Requirement: flume host keeps its status in parts

`flume host` SHALL keep the status that it read in parts: one for each place, one for each repository that a subscription or an ask names, and one for the host. It SHALL put the document of each ask together from them. A fact of a place that comes from other places or from the deliveries of a store SHALL be worked out as the document is put together (flume-host-answers-status-from-the-status-it-keeps).

#### Scenario: A document put together

- **WHEN** the test `the_document_from_the_parts_is_the_whole_reads` changes places, launches one, tidies one and confirms an end, and asks status after each: of every place, of one place, of each line, and with repositories named
- **THEN** each document equals the answer of one whole read of the core's at the same moment

#### Scenario: A place launched on a base place's branch

- **WHEN** the unit test `a_base_place_gives_a_new_place_without_being_read` launches a fix on the branch of a base place whose part is kept
- **THEN** the base place's status gives the fix on its branch, and the facts of the base place are not read again

### Requirement: A repository is read again only where its default branch moved

Where a change is heard in a repository that a part is kept of, `flume host` SHALL read the commit at which its default branch stands, as the host's copy holds it. It SHALL read the repository's binding and kinds again only where that is another commit than the one they were read at, or where they could not be read. No other change SHALL have them read again before the next round (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing).

#### Scenario: The default branch stands and then moves

- **WHEN** the unit test `a_repository_is_read_again_only_at_another_commit` hears a change in a repository whose default branch stands, then one after it moved, then one in another repository
- **THEN** its binding and kinds are read again after the second change alone, and the status gives the new revision

### Requirement: The merge queue is asked again only about the repository that changed

Between two rounds, `flume host` SHALL ask the merge queue about the repository of a place that a change names or whose agent started or ended, about one that a change was heard in, and about one that a client names with no part kept, and about no other. Of every other it SHALL give the answer as last read, each copy with its age. The places and the part of one repository SHALL share one ask (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription, one-read-in-flight).

#### Scenario: A change heard in one of 30 repositories

- **WHEN** the unit test `a_heard_change_asks_the_merge_queue_about_its_repository_alone` hears a change in one of 30 repositories that a subscription names, while its default branch stands
- **THEN** the merge queue is asked about that repository alone, the document gives its new copies, and its binding and kinds are not read again

### Requirement: flume host reads every part at its start and once a minute

`flume host` SHALL read every part of its status once at its start, and again with the first round of its settles that begins a minute or more after the last such read began, the span its `--every` gives in place of the minute. A place, a repository or an end that no change named SHALL show by then, but not what git holds of a finished place (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).

#### Scenario: A word that was missed

- **WHEN** the unit test `a_missed_word_mends_within_the_minute` changes a place's facts and a repository's default branch with no word of either, on a paused clock
- **THEN** a subscriber gets no document before the minute's round, and gets one that holds both after it

#### Scenario: Rounds closer than a minute

- **WHEN** the unit test `every_part_is_read_once_a_minute_whatever_the_rounds` has the resident hear ten changes within one minute
- **THEN** every part is read once in that minute

### Requirement: A round opens no finished place

A place is finished once its work is over, with no live agent, open question or open submission. The start of `flume host` and each round SHALL read what flume holds of it and its agents, and SHALL open neither its worktree nor its branch. A place that is delivered and has not landed, that ended short or that hibernates is not finished, and each round SHALL read it whole (`flume-host-answers-status-from-the-status-it-keeps`).

#### Scenario: 200 finished places and nobody asks

- **WHEN** the unit test `a_place_whose_work_is_over_is_read_again_only_by_its_name` has the start and two rounds read 200 landed places that are kept
- **THEN** git's history and the place seam are asked nothing about them

#### Scenario: A commit by hand in a delivered place

- **WHEN** the unit test `a_commit_by_hand_in_a_delivered_place_shows_within_the_minute` commits in a delivered place with no word of it, and a round runs
- **THEN** the status of every place gives the new head

### Requirement: The first ask that shows a finished place reads its git

The first ask that shows a finished place SHALL read its git, and what it read SHALL be kept. No later ask for every place SHALL read it again while no change names the place (`flume-host-answers-status-from-the-status-it-keeps`).

#### Scenario: The first ask of every place

- **WHEN** the same test then asks the status of one landed place by its name, asks that of every place, runs two rounds, and asks that of every place twice more
- **THEN** the first ask reads the head of that place alone, the second that of each other once, and the rounds and the last asks read nothing

### Requirement: What names a finished place has its git read again

An ask of a client that names a finished place SHALL read its git anew. A change that names the place SHALL have the next ask that shows it read it too: a message, a commit of flume's store, a retry. A settle that committed nothing names it not. A subscription that looks again reads it only after such a change. What a hand moves in it SHALL show once something names the place (`flume-host-answers-status-from-the-status-it-keeps`).

#### Scenario: A commit by hand in a landed place

- **WHEN** the unit test `a_place_whose_work_is_over_is_read_again_only_by_its_name` commits in a landed place by hand, asks the status of every place after a round, asks that of the place by its name, and asks that of every place again
- **THEN** the first gives the old head, the second reads the new one, and the third gives the new one with no read

#### Scenario: What names a landed place

- **WHEN** the same test has a settle of a landed place end, and then has a change name one before an ask and another before a round
- **THEN** nothing is read after the settle, each change has the head of its own place read once by the next ask, and the round reads nothing

### Requirement: An answer holds each change before its ask and waits for no round

Each answer SHALL hold every change that `flume host` made or was told of before its ask. The ask SHALL wait only for the read of the parts that such a change named, and asks at one time SHALL share that read. It SHALL NOT wait for the minute's round to end, and what the round read SHALL never replace what a later read gave (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).

#### Scenario: An ask while the round runs

- **WHEN** the unit test `an_ask_after_a_change_waits_for_no_round` holds the round's read, commits a change of one place, asks status, and then lets the round end
- **THEN** the answer holds the change and comes while the round is held, and the status still holds the change once the round ended

#### Scenario: Asks after two changes

- **WHEN** the unit test `asks_at_once_share_one_read_and_a_change_reads_it_again` makes three asks at once after changes of two places, and a fourth after no change
- **THEN** the two places are read once each for the three asks, and nothing is read for the fourth

### Requirement: No read of the status stands on one place

A read of the status that waits for another tool about one place for 5 seconds SHALL be given up and made again without that place, and without each other whose claims it would ask for. Such a place SHALL be given as read last until the read given up ends. What that read gave SHALL then be taken where no change named the place since, and the place read again otherwise (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: Ten statuses over a silent claim store

- **WHEN** the unit test `a_status_answers_while_the_claim_store_stays_silent` changes the priority of a place that delivers claims and of a fix, has the fake claim store hold every ask, and asks status ten times, with the keeper's bounds a fraction of a second
- **THEN** each answer comes in time with both priorities, the place that delivers claims says that a tool has not answered and the fix does not, one read alone waits for the store, a later change of the fix shows, and once the store answers the first place is given as read anew

### Requirement: An ask's read of the status ends within 20 seconds

An ask SHALL wait for one read of the status 20 seconds at most, whatever holds it. It SHALL then be answered from the parts as they stand, each place saying since when, or be refused where none was read yet. While that read runs on, no ask SHALL begin another (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A silent merge queue holds the whole read

- **WHEN** the unit test `a_status_answers_while_the_merge_queue_stays_silent` has the fake merge queue hold each read of a repository before anything was read, asks status, lets it answer, changes a place, holds it again and asks ten times
- **THEN** the first ask is refused in time, each of the ten gives the place as read last, one read alone waits, and once the merge queue answers the status holds the change

### Requirement: No wait on another tool about one place holds another place

`flume host` SHALL ask the claim store for what a start is given before it takes the lock of the host's room. A stage that waits for room SHALL keep its turn for 2 seconds of that ask, or of its context's, and the others SHALL start meanwhile where it takes longer. `flume host` SHALL ask the merge queue again for the worktrees that it refused beside its looks, one such run at a time (`a-call-that-can-wait-never-holds-a-queue`).

#### Scenario: A silent claim store holds no other place

- **WHEN** the unit test `a_silent_claim_store_holds_no_message_and_no_other_place` holds the settle of a place that delivers claims at the fake claim store, and settles a place of a repository that binds none, whose stage delivered
- **THEN** the other place's next stage begins while the first settle is held

#### Scenario: A silent claim store holds no other start

- **WHEN** the unit test `a_silent_claim_store_holds_no_message_to_a_talk_and_no_other_start` holds the resume of a talk at the fake claim store, and launches a place of a repository that binds none
- **THEN** that place's first stage begins while the resume is held

### Requirement: One settle of one place costs the same whatever other places there are

One settle of one place SHALL read from flume's stores only the events that it did not read before. It SHALL ask the terminal once, about its own place's agent, and the merge queue for its records at most once, where nothing changed that it must act on. While its place's submission is open, it SHALL ask the inbox once, for that place alone. The count of other places SHALL change none of this (`a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: One among 20 and one among 200

- **WHEN** the test `one_settle_costs_the_same_among_20_places_and_200` holds, over real stores and the fakes, a repository of 700 branches with 20 live places on one base and then with 200, settles each once, commits one event of one place whose agent works, and settles that place
- **THEN** that settle reads the new rows alone, the fake terminal logs one ask, of that place's agent, and the fake merge queue at most one, and each count and each log of calls is the same with 200 places as with 20

#### Scenario: A submitted place

- **WHEN** the same test settles a place whose submission is open, once after its base's records moved and once with nothing changed
- **THEN** the fake merge queue logs one read of the records at the first settle and none at the second, and at each one ask of the inbox, for the settled place alone

#### Scenario: A base place

- **WHEN** the same test settles a base place with 20 places on its branch and then with 200, each time after one new event of the base place
- **THEN** each settle reads the new rows alone, and the store gives out the events of no place that did not move

### Requirement: What other places do adds no event to a place

What other places do SHALL add no event to a place, and each read that a settle makes of a place SHALL give the events of that place alone (`a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: One among 3 and one among 30

- **WHEN** the test `a_place_is_given_as_much_among_3_places_as_among_30` holds, over real stores and the fakes, 3 live places on one base and then 30, settled at each launch, and reads one place's events, facts, records and path, and settles it after one new event of it
- **THEN** each event and each record given is of that place, and each read and the settle are given as many with 30 places as with 3

### Requirement: A restart reads no old event again

A restart of a stage SHALL read from flume's stores only the events that flume host did not read before, however often the stage started. The count of its earlier runs SHALL change none of this.

#### Scenario: Nine restarts of one stage

- **WHEN** the test `the_ninth_restart_reads_no_more_old_rows_than_the_first` ends one stage's agent over real stores and the fakes and retries the stage, nine times, and counts the rows that each restart and the settle after it read
- **THEN** each of the nine, the ninth as the first, reads no row that was read before

### Requirement: A settle reads its place's agent from the terminal once

One settle SHALL ask the terminal for the state of its place's agent once, and use that answer at each step. After an act on that agent it SHALL ask again before it uses the state. Before it ends an agent it SHALL read the agent's state anew (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: An agent that begins to work before its close

- **WHEN** the engine scenario "settle: a settle asks the terminal once of its place's agent, and anew before it ends it" settles a fix whose agent works, then one whose agent delivered and is quiet, then one whose agent reads working again just before its close
- **THEN** the first settle logs one ask of the terminal, the second asks anew before the close, and the third closes nothing

### Requirement: A pass reads a place's history once

One settle of a place, and one read of status, SHALL ask git for the head of each place's branch once, and each question at that head once, the change at it among them. Each step of the pass SHALL take its answer from that reading, and no pass SHALL take what another read (`a-deliverable-counts-only-when-made-since-its-stages-last-ask`).

#### Scenario: One place, many places and a commit between two settles

- **WHEN** the engine scenario "settle: a settle reads its place's history once, over one place and over many, and the next settle reads a commit made since" settles a place whose agent works on a change, settles it again on the same engine after one more commit, and settles three fixes naming no place
- **THEN** each settle asks for the head of each place's branch once and asks no question twice, and the second settle reads the change at the new commit alone

### Requirement: A pass reads the history anew after an act or an exit

After an act of flume's on the place's agent or its branch, after a wait, and once an agent's exit is first heard, a pass SHALL read the place's history anew before it uses it, so that an agent's last commit counts (`a-place-moves-on-as-soon-as-a-settle-reads-that-it-may`).

#### Scenario: An exit heard within a pass

- **WHEN** the unit test `a_pass_reads_anew_after_an_act_and_after_the_first_word_of_an_exit` reads a head, commits, has an exit heard, and reads the head again
- **THEN** the second read gives the commit

### Requirement: A place with nothing submitted asks the merge queue nothing

A settle of a place that has nothing submitted SHALL ask the merge queue nothing, and SHALL read what flume host heard of its branch. A landing or an entry that a hand made SHALL be acted on where it was heard, else at the place's submit, which reads the records first. A settle that names no place SHALL read each repository once for all such places that nothing was heard of.

#### Scenario: Nothing heard

- **WHEN** the engine scenario "submit: a place with nothing submitted asks the merge queue nothing" has the fake merge queue hear nothing, settles a fix at work, has a hand land its branch, settles the fix again, and then has its stage deliver
- **THEN** the two settles log no ask of the merge queue, and the settle that would submit reads the landing, submits nothing and tidies the fix

#### Scenario: A settle that names no place

- **WHEN** the same scenario holds three such fixes of one repository, one landed by a hand, and settles naming no place
- **THEN** the fake merge queue is read once, and the landed fix is over and tidied, the claim of its worktree released (`a-worktree-names-its-one-submitter`)

### Requirement: A submitted place's state comes from what was heard

A settle of a place that has something submitted SHALL read its entry from what flume host heard by its subscription, and SHALL ask the merge queue for its records only where nothing is heard (`flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: Heard, then not heard

- **WHEN** the engine scenario "submit: a submitted place reads what was heard, and asks where nothing is" settles a fix whose submission is open while the fake merge queue hears, then while it hears nothing, and lands the entry in each of two runs
- **THEN** the settles that hear log no read of the records, those that do not log one each, and both runs end the fix as landed once
