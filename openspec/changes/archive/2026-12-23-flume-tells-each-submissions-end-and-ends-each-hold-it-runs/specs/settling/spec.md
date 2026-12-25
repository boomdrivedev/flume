# Spec Delta

## ADDED Requirements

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

### Requirement: A place whose submission the merge queue does not hold waits on its caller

Where a settle's reads are answered and give no live entry of the place, no open request of it and no outcome to act on, and the place waits on its submission alone, it SHALL wait on its caller, its words naming what the records hold. A read with no answer SHALL change nothing (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: Nothing in the merge queue

- **WHEN** the engine scenario "submit: a place the merge queue holds nothing of waits on its caller and stalls" removes a submitted fix's entry from the fake merge queue, settles, and settles again after five minutes
- **THEN** the first settle gives the fix waiting on a retry of the submission, its words saying that the merge queue holds nothing of it, and the second delivers the stall once

#### Scenario: A place an older flume left so

- **WHEN** the engine scenario "submit: a place an older flume left submitted waits on its caller" reads a bolt's document with three submits, no entry, no request and no verdict, whose set-aside entry the records hold failed
- **THEN** the next settle has the bolt wait on its caller, its words naming that entry and its failure

#### Scenario: A read with no answer

- **WHEN** the engine scenario "submit: a merge queue that does not answer changes no submitted place" makes the fake merge queue unreadable for an hour of the fake clock
- **THEN** the fix's line says `submitted` as before, and no stall is delivered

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

### Requirement: A landing set aside ends the work where it landed the place's head

Where flume has submitted a place, and the newest entry of its branch is one flume set aside, landed on its base at the place's own head, a settle SHALL make the place's work over, landed with that entry's commit. A set-aside landing of another head SHALL not (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A landing an older flume lost

- **WHEN** the engine scenario "submit: a landing set aside at the place's head ends its work" reads a fix's document with one submit and no entry, whose set-aside entry the records hold landed at the fix's head, and in another run at an older head
- **THEN** in the first the next settle ends the fix's work, landed with the entry's commit, and in the second the fix waits on its caller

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

## MODIFIED Requirements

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
