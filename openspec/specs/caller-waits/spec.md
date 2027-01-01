# caller-waits Specification

## Purpose
What a place waits on its caller for, recorded in flume and never in a
caller's memory: the move a waiting place waits on and since when, and a
stalled place said once to each recipient (8, 47, 56, 130; record 0008; core.24).

## Requirements

### Requirement: A waiting place says which move and since when

For a place whose next move is its caller's, a base place's submission, a stage that its kind has wait for its caller, a stage ended short needing an answer, a stage whose context could not be read, a stage lost, a prompt never begun, a readiness that failed, a non-landing kind's last stage delivered, or a place past its kind's bound of goings-back, flume SHALL record the move and when it first read the place so, and status SHALL give both (38, 45, 56, 112, 130, 131).

#### Scenario: A lost stage waits on its caller

- **WHEN** a code stage is read lost
- **THEN** status gives the place waiting on a retry of code since that reading, and five minutes on it is stalled

#### Scenario: Ended short needing an answer

- **WHEN** a construct stops short needing an answer at a fake clock's 10:00
- **THEN** status gives the place waiting on a retry of construct since 10:00, with the agent's words

#### Scenario: A stage that its kind has wait

- **WHEN** the unit test `a_stage_that_its_kind_has_wait_is_a_question_to_the_caller` delivers the stage before one that its kind has wait
- **THEN** the later stage starts nothing, status gives the place waiting on a retry of it for `kind_waits` since that delivery, the place stalls after five minutes, and the retry starts the stage

### Requirement: A statechart's manual stage with another after it waits on a finish

Where a statechart's manual stage with another after it delivered, flume SHALL record that the place waits on its caller's finish of that session since that delivery, and status SHALL give it with the command (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A manual stage before another

- **WHEN** a statechart's manual stage with another after it delivers
- **THEN** status gives the place waiting on a finish of that session for `delivered`, with `flume finish <place>` in its words, its line says `waiting on finish`, and its question takes `drop` alone

### Requirement: A manual last stage of a kind that lands waits on a finish

Where the manual last stage of a kind that lands delivered, flume SHALL record that the place waits on its caller's finish of that stage since that delivery, and status SHALL give it with the command (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A manual last stage of a kind that lands

- **WHEN** the manual last stage of a kind that lands delivers, in either format
- **THEN** status gives the place waiting on a finish of that stage for `delivered`, with `flume finish <place>` in its words, its line says `waiting on finish`, its question takes `drop` alone, five minutes on it is stalled, and after the finish it waits on nobody

### Requirement: A wait for another finish names both commits

Where a commit came after the finish of a manual stage, status, the place's question and the refusal of a retry of its submission SHALL say that a commit came after that word, with the commit it was given at, the branch's head, and `flume finish <place>` (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: Both commits

- **WHEN** the engine scenario `a_commit_after_the_finish_waits_for_another` commits after the finish of the manual last stage of a kind that lands, in either format
- **THEN** status gives the place waiting on a finish of that stage for `delivered`, whose words and the refused retry's name both commits and the command

### Requirement: A wait for another finish says what became of the later commit's entry

Where the merge queue made an entry of a commit that came after the finish, the words of the wait for another finish, and the notice of that entry's end, SHALL name the entry, its commit and what became of it: that it can land until it is withdrawn, that flume took it out of the merge queue, that it failed, or that it landed, as which commit, and that this ended nothing (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: It landed

- **WHEN** the engine scenario `a_commit_that_lands_before_it_is_withdrawn` lands such an entry
- **THEN** status gives the place waiting on a finish, its words naming the commit of the finish, the later one, and the landing

### Requirement: The notice of an entry that flume withdrew says that flume did

Where flume had an entry withdrawn since a commit came after the finish, the notice of its end SHALL say, in this order, that flume took it out of the merge queue, the entry's commit and the one of the finish, that a commit came after that word, and `flume finish <place>`, the one command that submits it (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: The notice

- **WHEN** the engine scenario `the_notice_says_that_flume_took_it_out` has an entry of a later commit withdrawn
- **THEN** its notice says each of these, in that order, and is sent once

### Requirement: A wait says that a file alone keeps a landed place

Where a landing holds the whole branch of a place whose stage waits on its caller, and only files that no commit holds keep the place, the words of what it waits on SHALL name the landing and those files, and say that the place ends by itself as landed once they are gone from the worktree (`a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done`).

#### Scenario: A file left over

- **WHEN** the engine scenario `a_place_kept_by_a_file_says_so` lands a place whose stage was stopped with a file that it had not committed
- **THEN** status names the landing, the file and the end, and the place ends as landed once the file is gone

### Requirement: A wait says what cut its agent off

Where a stage was lost, or never began, because the computer stopped or its user signed out, status SHALL give what the place waits on `cut_off_by`, `computer_stopped` or `user_signed_out`, and its question SHALL say so in words. Both SHALL stay so, whatever stops later. For every other reason, a restart of flume host alone among them, and for any other move, flume SHALL say nothing of it, and flume SHALL start no agent (`a-lost-stage-waits-for-its-caller`).

#### Scenario: A restart in the middle of an agent's work

- **WHEN** the engine scenario `cut off: a restart of the computer in the middle of an agent's work is said in status and in the question, and flume starts nothing` reboots the fake host while code's agent works, no agent living after it
- **THEN** status gives the place waiting on a retry of code, cut off by `computer_stopped`, its question says "The computer restarted while the agent was at work.", and no agent is opened

#### Scenario: A restart before the agent began

- **WHEN** the engine scenario `cut off: a restart of the computer before an agent began is said of its never-begun stage` reboots the fake host while code's start is starting
- **THEN** the place waits on a retry of code, never begun, cut off by `computer_stopped`

#### Scenario: A restart after the deliverable, or between two stages

- **WHEN** the engine scenarios `cut off: a stage whose agent had made its deliverable before the computer's restart closes delivered, and nothing is said of the restart` and `cut off: a restart of the computer between two stages starts the next one, and asks nothing` reboot the fake host once a stage's deliverable exists
- **THEN** the stage closes delivered, a next stage starts by itself, and the store holds no question of a wait

#### Scenario: A restart while a stage asks a person

- **WHEN** the engine scenario `cut off: a stage that asks a person keeps its question over a restart of the computer, which it says nothing of` reboots the fake host while the place waits on an answer
- **THEN** the place waits on the same answer since the same time in the same words, with no `cut_off_by`

#### Scenario: A caller's stop that had not ended the agent

- **WHEN** the engine scenario `cut off: an agent whose caller's stop had not ended it as the computer stopped is lost for no reason that flume says` has the terminal refuse the close of a caller's stop, and then reboots the fake host or signs its user out
- **THEN** the place waits on a retry of code with no `cut_off_by`

#### Scenario: A restart of flume host alone

- **WHEN** the engine scenario `cut off: a restart of flume host alone cuts nothing off` starts flume host again while code's agent lives, and later finds the agent gone with no stop of the computer since its start
- **THEN** the place waits on nobody while the agent lives, and then on a retry with no `cut_off_by`

#### Scenario: An agent that died before the stop

- **WHEN** the engine scenario `cut off: an agent that died an hour before the computer's restart was not cut off by it` reboots the fake host an hour after code was lost
- **THEN** the place keeps its question, which says only that code was lost

### Requirement: An end just before a stop is judged once more

A stop asks every process to end at about one time, so an agent can end before flume host. At its first start after the computer started, or its user signed in, flume host SHALL judge once more each stage that its last run recorded lost or never begun at most 90 seconds before that run's end. Where nothing else explains it, the stop cut the agent off, and the question SHALL say so by `QuestionWordsChanged` (`each-wait-of-a-place-on-its-caller-is-one-question`).

#### Scenario: An agent that ended two seconds before flume host

- **WHEN** the engine scenario `cut off: an agent that ended two seconds before flume host, at the computer's stop, is said to be cut off once the computer started again, by its question's new words` ends code's agent, stops flume host two seconds later, and reboots the fake host
- **THEN** the place's one question, "lost" until then, says "The computer restarted while the agent was at work.", status gives `computer_stopped`, the store holds one `QuestionWordsChanged`, and it all stays so after another restart

#### Scenario: No restart of the computer after it

- **WHEN** the engine scenario `cut off: an agent that ended two seconds before flume host, with no restart of the computer after it, is lost for no reason that flume says, a later restart's among them` starts flume host alone again, and reboots the fake host an hour later
- **THEN** the question says only that code was lost, and the store holds no `QuestionWordsChanged`

#### Scenario: A retry given in between

- **WHEN** the engine scenario `cut off: a retry given between an agent's end and the computer's stop is not repeated, and the new agent's question alone says the stop` retries code before flume host stops and the fake host reboots
- **THEN** the first question keeps its words and takes no second retry, and the second agent's own question says the stop

#### Scenario: A sign-out, or an agent that had not begun

- **WHEN** the engine scenario `cut off: an agent that ended in the last moments before a sign-out is said to be cut off by it, and one never begun by the computer's stop` ends each two seconds before flume host
- **THEN** the first question says "You signed out while the agent was at work.", and the second "The computer restarted before the agent began."

### Requirement: Only a stop that the system recorded explains an earlier end

flume host SHALL judge its last run's last moments only where the system recorded a shutdown, or a sign-out of its user, within 90 seconds of that run's end. So a flume host that somebody ended by hand explains nothing, however soon after it an agent ended and whatever stops later. How long the computer then stood off SHALL change nothing. A system that keeps no such record explains nothing.

#### Scenario: flume host ended by hand

- **WHEN** the engine scenario `cut off: an agent that ended just before somebody ended flume host by hand was not cut off by the stop that came hours later, nor by one that the system recorded none of, and one is that ended as the computer stopped for a quarter of an hour` ends code's agent 30 seconds before flume host, and starts flume host after each
- **THEN** only the last question says "The computer restarted while the agent was at work."

### Requirement: A stop explains only an exit that it can have made

A stop ends a program by a signal. Of the exits that its last run recorded with a code, flume host SHALL judge only those of SIGHUP, SIGKILL and SIGTERM, 129, 137 and 143. A program that exited with any other code ended by itself. An exit whose code nothing gives SHALL be judged as one that a stop can have made.

#### Scenario: Codes just before a stop

- **WHEN** the engine scenario `cut off: an agent whose program exited by itself just before the computer's stop, with 0 or a code of its own, was not cut off by it, and one that a stop's signal ended, or whose code nothing gives, was` ends code's agent with each code 30 seconds before flume host
- **THEN** 0, 1, 130 and 139 leave the question "lost", and 129, 137, 143 and an exit with no code have it say the restart

### Requirement: A stop is kept for the whole run after it

flume host SHALL keep in memory the stop that its start found, and SHALL judge by it at each look and at the end of each settle of a place, so its own new watch changes nothing of it. Each time it SHALL judge only the stage that the place waits on, since a place waits on one move at a time.

#### Scenario: Two sessions cut off

- **WHEN** the engine scenario `cut off: of two sessions that ended just before the computer's stop, the one that the place waits on is said to be cut off, and the other once the first was retried` reboots the fake host and then retries the first session
- **THEN** the first session's question says the restart, and then the second's own, of another id

#### Scenario: A place that reads late

- **WHEN** the engine scenario `cut off: a place that did not read as flume host started is judged at the look that reads it, by the stop before that start` has the place's store refuse its reads until ten minutes after flume host's start
- **THEN** the look that reads it has its question say the restart

### Requirement: A command that a stop cut off says so

Where the computer's stop, or its user's sign-out, ended a command stage's run, or came before it began, its failure's words, its question and `cut_off_by` SHALL say so as an agent's do, and flume SHALL run nothing by itself. A run judged in the last run's last moments SHALL be judged once more where it told no exit, or a signal's that a stop sends. One that flume never ran, or that told another exit, SHALL keep its words.

#### Scenario: Commands cut off, and others

- **WHEN** the engine scenario `cut off: a command that the computer's stop or a sign-out cut off, in the middle of its run, before it began or just before flume host ended, says so in status and in the question, and one that failed by itself does not` stops the fake host at each point of a run
- **THEN** each run that the stop ended says "The computer restarted while the command ran.", its twin of a sign-out or "The computer restarted before the command began.", one that exited 2 or began otherwise says that, and a retry that names the question runs the command once

### Requirement: A stop explains a terminal that fails a start

A stop ends the terminals too. A start that never began in the last run's last moments SHALL be judged once more where its terminal refused the open or the prompt, gave no answer, or never brought the agent up, and the stop's words SHALL take the place of the terminal's in its question. One that flume failed itself, its files not written, SHALL stay as it is.

#### Scenario: A terminal that ends

- **WHEN** the engine scenario `cut off: a start that the ending terminal refused, did not answer, never brought up or gave no prompt in the last moments is said to be cut off by the stop, and one whose files were not written, or an hour before, is not` fails a start in each way before flume host ends and the fake host reboots
- **THEN** each of the first four questions says "The computer restarted before the agent began." under its id, the last two keep their words, and nothing is opened

### Requirement: flume host opens nothing once it was asked to end

Once flume host was asked to end, it SHALL open no agent and no command's run, since a stop of the computer ends the terminals beside it. A stage due then SHALL stay as it stood, not reached or waiting for room, with no failure and no question, and SHALL start by itself at the next run. A retry asked then SHALL be refused before its question is answered (`a-lost-stage-waits-for-its-caller`).

#### Scenario: Room freed as flume host ends

- **WHEN** the engine scenario `cut off: once flume host was asked to end, room that an agent's end frees starts no stage that waits for it, a delivered stage's next one starts nothing, and both start by themselves at the next run` ends an agent, and then delivers a stage, once flume host was asked to end
- **THEN** the terminal is asked to open nothing, the first place's next stage still waits for room and the second's is not reached, a retry is refused, and both stages start by themselves after the reboot

#### Scenario: A stop whose core cannot be built

- **WHEN** the unit test `a_stop_starts_nothing_also_where_no_core_is_built` stops flume host while no core can be built to write the end of its watch, and a caller then retries a lost stage
- **THEN** the retry is refused, and the terminal opens nothing

### Requirement: A stop explains only the ends of its last moments

The 90 seconds are the longest that a stop gives a process: systemd's default for the system and for a user, where macOS gives an app 45 and a service 20. An exit recorded earlier SHALL stay as it is, and so SHALL each that follows a run of flume host that wrote no end. A stage that ended short in its agent's words, whose agent somebody stopped or flume closed, or that began without its settings SHALL never be judged once more.

#### Scenario: The time that a stop takes

- **WHEN** the engine scenario `cut off: an end is judged once more only within 90 seconds of the end of flume host's run, and only where that run wrote its end` ends code's agent 90 seconds, 91 seconds and an hour before flume host, and once has flume host write no end
- **THEN** only the first is said to be cut off

#### Scenario: An end that is explained

- **WHEN** the engine scenario `cut off: an agent that asked in words of its own, or was stopped by its caller, just before the computer's stop is never judged anew` reboots the fake host after each
- **THEN** the first place waits on the same answer in the same words, the second on a retry of what its caller stopped, and neither has a `cut_off_by`

### Requirement: A sign-out cuts off only what it is seen to end

Beside an end just before the stop, flume SHALL say that a sign-out cut a start off only where the host gives when its user signed in, the start began before that time, its agent does not live, its exit was not recorded before that time, and this process never heard the agent live. A stop of the computer that also fits SHALL be said in its place.

#### Scenario: A sign-out

- **WHEN** the engine scenario `cut off: a sign-out is said as one, and still is after the computer's next restart` signs the fake host's user out and in while code's agent works, and later reboots it
- **THEN** the place waits on a retry of code, cut off by `user_signed_out`, its question says "You signed out while the agent was at work.", and it is the same question after the reboot

#### Scenario: An agent that outlived the sign-out

- **WHEN** the engine scenario `cut off: an agent that outlived its user's sign-out and died later is lost for no reason that flume says` kills code's agent ten minutes after flume heard it live past the sign-in
- **THEN** the place waits on a retry of code with no `cut_off_by`

### Requirement: A place whose answer is being taken waits on no caller

While a take on the answer to the stop-short a place waits on holds,
the place SHALL wait on no move of its caller's and SHALL never be
stalled: status SHALL give the take, who gives the answer, since when,
the command and host that took it and when it lapses, in place of the
move, and name it on a stall of that stop-short; the inbox SHALL give
the place to no one as waiting. The wait SHALL keep its since, so a
take let go leaves the place stalled at once past its bound (42, 56,
75, 130).

#### Scenario: A take past the stall's bound

- **WHEN** construct ended short needing an answer, and a take of `east/ops`'s whose command lives holds for six minutes of the fake clock
- **THEN** the settle records no stall, status gives the take with no wait on the caller and not stalled, and the line reads `answer being taken`

#### Scenario: A take on another host lapses

- **WHEN** a take on another host holds past the stall's bound, then lapses
- **THEN** no stall is recorded while it holds, and the settle that lets it go reads the place stalled at once

### Requirement: A place waiting for room is never stalled

A stage waiting for room SHALL wait on the host and not on its caller:
status SHALL give it with its priority and its place in the queue, and
such a place SHALL never be stalled (70, 130).

#### Scenario: A long queue

- **WHEN** a place's next stage waits for room for an hour
- **THEN** status gives it waiting for room, never waiting on its caller, and no stall is delivered

### Requirement: A place the merge queue holds nothing of is stalled as any that waits

The wait of a place whose submission the merge queue does not hold SHALL name the retry of the submission as the move and when flume first read it so. It SHALL be stalled after five minutes, or the launch's bound (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: The move in status and in the stall

- **WHEN** the unit test `a_submission_the_merge_queue_does_not_hold_is_the_callers_move` reads the wait of such a place written at a fake clock's 10:00, at 10:04 and at 10:05
- **THEN** each gives a retry of the submission since 10:00 with the words of what the records hold, and only the last is stalled

### Requirement: A place waiting on its caller is stalled

A place waiting on its caller for five minutes, or for the launch's bound where it sets one, SHALL be stalled, but for one whose agent its caller stopped: status SHALL say so, and the settle that reads it SHALL deliver to each recipient, to the role the stop-short it waits on named, of whichever stream, and to the answerer behind the place's own stream where it is none of them, once each, that it is stalled, which move is theirs, and that stop-short's words, key and addressee (43, 130, 193).

#### Scenario: Stalled after five minutes

- **WHEN** a construct ends short needing an answer and no retry comes for five minutes of the fake clock under a watch, in a stream no role stands behind, each recipient's inbox having read the stop-short
- **THEN** the watch's settle reads the place stalled, status says so, and each recipient gets one notice of the stall, whose inbox names the retry of construct as the move, and no second notice once its inbox read it

#### Scenario: The stall reaches the answerer

- **WHEN** the same place, launched from the pane `ops`, stalls in the stream `east`, behind which the scratch source `acme` declares `east/operator` with a run, and no run of it stands
- **THEN** the stall is delivered once to `ops` by notice and once to `east/operator` by the first prompt of its run, which the settle wakes, it stands pending for each until that one confirms it, and the run's `flume inbox` gives the stall with the stop-short's words and its key (193, S94)

#### Scenario: The role a question named

- **WHEN** a construct of a place in `east` whose recipient is `east/planner` stopped short naming `ops`, and no one answers it for five minutes
- **THEN** the stall is delivered to `east/planner`, to `east/ops` and to `east/operator`, the answerer, once each

#### Scenario: Another stream's role named

- **WHEN** the same construct stopped short naming `west/design` instead, and `west/operator` stands behind `west`
- **THEN** the stall is delivered to `east/planner`, to `west/design` and to `east/operator`, the answerer behind the place's own stream, once each, and not to `west/operator` (S98)

#### Scenario: The answerer is the recipient

- **WHEN** a place whose one recipient is its stream's answerer stalls
- **THEN** the stall is delivered to the answerer once

#### Scenario: The launch's bound

- **WHEN** a launch sets a bound of thirty minutes and its place waits on its caller
- **THEN** it is not stalled at five minutes, and is at thirty
