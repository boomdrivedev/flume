# Spec Delta

## ADDED Requirements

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

The write that makes a place's work over as landed SHALL give the place's open submission its outcome, landed, whichever read of the merge queue gave the landing. `SubmissionEnded` SHALL stand before `PlaceEnded`, and the recipients SHALL get one end. A submission whose entry a later one names SHALL have the end of that later one. A drop SHALL give an open submission no outcome, since the merge queue holds it still.

#### Scenario: The merge queue lands between two reads

- **WHEN** a fix's submission lands after a settle read an inbox with no outcome, and that settle reads the merge queue's record
- **THEN** the log holds `SubmissionEnded` landed and then `PlaceEnded` landed, and the caller gets one end

#### Scenario: A landing while a submit is asked

- **WHEN** a fix's branch lands by a hand while a retry waits on the merge queue's answer to its submit
- **THEN** the write that takes the answer also holds that submission's `SubmissionEnded` landed, and the place is tidied after it

#### Scenario: A drop while the submission is queued

- **WHEN** a caller drops a fix whose submission the merge queue holds
- **THEN** the log holds `PlaceEnded` dropped and no `SubmissionEnded`, and the merge queue holds the entry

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
- **THEN** the base place is kept until the take failed, the log holds `TakeEnded` failed, nothing is launched, and the place is tidied

#### Scenario: A base place that lands after a take was cut off

- **WHEN** a stop of Flume cuts off a base place's second take before the merge queue gets it, and the branch lands by a hand
- **THEN** the log holds that take's `TakeEnded` with no record, and the place is tidied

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

## MODIFIED Requirements

### Requirement: A landing kind's place is submitted at its head

Once a landing kind's last stage has delivered and its agent has ended, a settle SHALL submit the place's own branch at its head to its base through the merge queue seam, holding no wait on the verdict, unless the place holds no change against its base or the place's work is over. A landed place SHALL be tidied by flume, the merge queue removing nothing of it. A kind that does not land SHALL never reach the merge queue (66, 111, 113).

#### Scenario: A fix lands and the merge queue removes it

- **WHEN** a fix's code stage delivers, its agent goes quiet, the place is submitted, and the fake merge queue lands it
- **THEN** the merge queue removes nothing; the next settle collects the landing, and flume removes the place through the place seam and its branch when it holds nothing its base lacks, and keeps no held state of it (S1, 66, 67, 113)

#### Scenario: A landing before flume submits

- **WHEN** a hand submits and lands a place's own branch before its last stage has ended
- **THEN** the core reads the work over, submits nothing, and tidies the place (S30, 63)

#### Scenario: Another place's landing

- **WHEN** a place's work reaches its base inside another place's landing
- **THEN** the place stays and its next stage waits on its caller (S8, 63)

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

### Requirement: No inbox for a place with no submission open

A settle of a place that Flume has not submitted, or whose submission's outcome it holds, SHALL ask the merge queue's inbox nothing, but at two times: once as it submits the place anew after an outcome, when nothing pending is the new submission's outcome, and once before it tidies a place that landed.

#### Scenario: The inbox is asked only while the submission is open

- **WHEN** a fix is settled before its submission, while its submission is open, while its fix round runs after the fake merge queue failed it with an outcome left pending for the place, and as its next delivery submits it anew
- **THEN** no inbox is asked before the submission or while the fix round runs, one is asked at each settle while it is open, the inbox is collected as it is submitted anew, the outcome left pending sends the place back no more, and the new submission lands (111, 133, 99, 101)

#### Scenario: A decided submission asks no inbox

- **WHEN** the fake merge queue withdraws a place's submission, or refuses it, and the place is settled again
- **THEN** the place waits for its caller and that settle asks the inbox nothing (112, 133)

## REMOVED Requirements

### Requirement: A place whose submission the merge queue does not hold waits on its caller

**Reason**: No submission stands with no entry, no request and no verdict.

**Migration**: The requirement "A submission that the merge queue does not hold leaves its place waiting on its caller".

### Requirement: A landing set aside ends the work where it landed the place's head

**Reason**: No landing stands that an earlier flume lost.

**Migration**: The requirement "A landing that was set aside ends the work where it landed the place's head".

### Requirement: A settle of the pending places moves each place in time

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "A settle of the pending places moves each place as soon as a full one would".

### Requirement: A full settle reads every place

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "A settle that names no place reads every place".

### Requirement: A landing place with no change ends in place of its submission

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "A landing place with no change ends and submits nothing".
