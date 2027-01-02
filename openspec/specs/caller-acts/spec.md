# caller-acts Specification

## Purpose
What a caller does to a place after its launch: retry a stage or the
submission, stop its agent, drop it, declare it done, finish a
conversation, tell its agent, and release what its launch held, each as
Part A says and none ending an agent that is not quiet unless forced
(I2, I6; 47 to 55, 109, 114).

## Requirements

### Requirement: Retry

A retry SHALL end each agent that runs in the place, then start the
stage it names, the current one where it names none, with a fresh
agent, its words the ones the stage was sent back with, then the
question of the stop-short the stage ended with, then the retry's, the
stages after it then running again in order, the host's room allowing,
but where it answers an agent kept open. A retry naming the submission
SHALL submit the place's head again and start no agent (42, 49, 50, 70,
198).

#### Scenario: A retry with words

- **WHEN** a construct ended short needing an answer, its agent let go and ended, and its caller retries it with the answer as its words
- **THEN** construct's second start is a fresh agent whose prompt carries the question, then the answer (S4, 42, 49)

#### Scenario: A retry with no words while the agent is kept open

- **WHEN** a construct ended short needing an answer, its agent kept open and quiet, and its caller retries it with no words
- **THEN** the asking agent is ended, and a fresh agent starts whose prompt carries the question alone (49, 50)

#### Scenario: A retry of the first stage after readiness failed

- **WHEN** a change's readiness failed and its caller retries construct
- **THEN** readiness runs again as its launch read it, and construct starts once it passes (12)

### Requirement: A place runs one stage entry's agents at a time

A place SHALL run the agents of one stage entry at a time. A retry
SHALL first end each agent that runs in the place, as a stop ends one
and with its record, one that is not quiet only when forced, and none
while one such is not quiet and the retry is not forced; on a
statechart place the other sessions of the entry the retry runs work on
(30, 49, 51).

#### Scenario: A retry ends each agent first

- **WHEN** a session waits on an earlier entry's agent that works on, and its caller retries the session unforced, then forced
- **THEN** the first retry is refused naming that agent and ends nothing, and the forced one ends it, its session read stopped, before the session's one fresh agent opens (30, 31, 49, 51)

### Requirement: A retry of a place whose work is over

A retry SHALL be refused, naming the place, once the place's work is
over (49, 50).

#### Scenario: A retry of a landed place

- **WHEN** a retry names a stage of a place whose work landed
- **THEN** it is refused naming the place (S21)

### Requirement: Stop

A stop SHALL end the place's agent and nothing else: the stage neither
ends nor moves on, and waits for a retry or a drop. An agent that is not
quiet SHALL be stopped only when forced, and an end the agent did not
take SHALL be reported as a failure, naming what the caller does next. Since a retry ends each agent of
the place before it runs its stage, the place's agents are of one stage
entry, and a stop SHALL name no entry (31, 51).

#### Scenario: A working agent stopped

- **WHEN** a caller stops a working agent unforced, then forced
- **THEN** the first stop is refused, the forced one ends the agent, and the stage waits for a retry neither ended nor moved on (S20)

### Requirement: A stop takes its turn with the place's settle

A stop SHALL be recorded only between two settles of its place, so it waits for the one that runs, and SHALL then end the agent that lives, so no settle starts a stage again beside it (`flume-host-decides-each-places-events-in-turn`). No settle and no act SHALL wait for its close. It SHALL be recorded also where the agent exited and no settle judged it.

#### Scenario: A stop beside a settle that moves the stage on

- **WHEN** the engine scenario "account pools: a caller's stop made while a settle moves a started stage on from a spent account waits for that settle, and leaves no agent of the stage running" asks the stop as the settle ends the spent agent
- **THEN** no agent of the stage runs once the stop answered

### Requirement: A stop waits for no other place

A stop SHALL wait on nothing that another place does. Before it acts it SHALL settle no place but its own, whoever keeps watch, and SHALL start nothing that waits for room (`places-are-independent`). Its answer SHALL come once the agent ended, the status in it waiting one second at most for the merge queue.

#### Scenario: A stop while another place's settle hangs

- **WHEN** the engine scenario "stop: with no watch kept, a stop ends its agent while another place's settle hangs at its submit, and opens no agent of a place that waits for room" asks the stop with the fake clock held
- **THEN** the stop is taken and its agent ended while the submit still hangs, and only a later settle opens the agent that waits for room

#### Scenario: A stop while its place's settle launches a role's run

- **WHEN** the engine scenario "stop: a stop ends its agent while a settle of its own place launches a role's run that hangs, and that settle starts nothing again" asks the stop with the fake clock held
- **THEN** the stop is taken and its agent ended while the launch still hangs, the run is launched once, and the stage is started no second time

### Requirement: Drop and done

A drop SHALL make a place's work over, end its agent, one not quiet only
when forced, and start nothing more (52). It SHALL take what the merge
queue holds of the place out of it, as settling's "A drop takes the
place's work out of the merge queue" says. A done SHALL do the same for
a place whose kind does not land, and SHALL be refused, naming the
place, for one whose kind lands (114).

#### Scenario: Done on a fix

- **WHEN** a caller declares a fix place done
- **THEN** it is refused naming the place, and a drop of it is taken (S26)

#### Scenario: A drop that keeps the branch

- **WHEN** a caller drops a fix whose branch holds a commit its base lacks, its agent quiet
- **THEN** the agent is ended, the place removed through the place seam, and the branch kept and named in the answer (S9)

### Requirement: A drop at a place's end ends it dropped

The settle that a drop or a done runs first SHALL leave the end of its place to that act, so a place whose kind lands nothing, dropped as it reaches its kind's end, SHALL end `dropped` (`a-drop-or-a-done-makes-the-work-over`).

#### Scenario: A drop before the end was read

- **WHEN** the stage of a kind that lands nothing has delivered, no settle has read it, and its caller drops the place
- **THEN** the place ends `dropped`, with no end `done`

### Requirement: A drop submits nothing of its place

The settle that a drop runs first, where no caller keeps watch, SHALL
submit nothing of the place it drops
(`a-drop-or-a-done-makes-the-work-over`).

#### Scenario: A drop with nobody watching lands nothing

- **WHEN** no caller keeps watch, a fix's quiet agent has committed, and a caller drops the fix (the engine scenario `a_second_try_goes_on_from_the_kept_branch`)
- **THEN** the merge queue is asked to submit nothing, the branch is kept at that commit, and a later try of the work goes on from it

### Requirement: Finish

A finish SHALL end a conversation's agent once it is quiet, one not
quiet only when forced, and the conversation SHALL then count as
delivered; a hibernating conversation SHALL be finished with no agent
to end (109, 212).

#### Scenario: Finish while the agent works

- **WHEN** a caller finishes a conversation whose agent is working, unforced
- **THEN** the finish is refused and the stage goes on

#### Scenario: A hibernating conversation finished

- **WHEN** a caller finishes a place whose talk conversation hibernates
- **THEN** talk reads delivered and the next stage starts as 40 and 47 allow, no agent closed through the terminal (40, 109, 212)

### Requirement: A finish ends a stage that waits on its question

A finish SHALL take a stage that stopped short needing an answer: its
agent SHALL be asked nothing and ended, once quiet or when forced, and
the stage SHALL end delivered, or finished where it is manual or its
caller says that it owes nothing. No next
stage SHALL start, nothing SHALL be submitted and no place SHALL be over
while that agent lives, and a settle SHALL end one that the finish did
not. The finish SHALL be recorded as one, never as an answer (109, 24,
40, 42).

#### Scenario: A fix that committed and then asked

- **WHEN** a fix's code agent commits, stops short needing an answer, and its caller finishes the place
- **THEN** code reads delivered, its agent is sent no word and is ended, and the fix is submitted (24, 47, 109)

#### Scenario: The agent does not end

- **WHEN** the terminal does not end the agent at the finish of its question
- **THEN** the finish says that the stage is finished and the agent did not end, code reads delivered, nothing is submitted, and the settle that ends the agent submits the fix (31, 40, 109)

#### Scenario: The store refuses the finish

- **WHEN** a caller finishes a conversation that waits on its question, and the store refuses the commit
- **THEN** the finish is refused in the store's words, the agent is not ended, and the place stands as it stood, since when its agent is quiet among it (109)

### Requirement: A finish of a question is a manual stage's word

A finish of a manual stage that waits on its question SHALL be the word that the stage waits for, so its place SHALL go on as after an auto stage: the next stage starts, or the place of a kind that lands nothing is over as `done` (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: The last stage of a kind that lands nothing

- **WHEN** the one stage of a kind that lands nothing, auto or manual, of either format, commits and asks, and its caller finishes the place
- **THEN** the place's work is over as `done`, nothing is submitted, and the place is removed

#### Scenario: A stage with another after it

- **WHEN** a manual stage commits and asks, another stage after it, and its caller finishes the place
- **THEN** the next stage starts with no other word, and the place is not over

#### Scenario: The agent of a statechart's stage does not end

- **WHEN** the terminal does not end the agent at such a finish
- **THEN** the place is live and nothing more starts, and the settle that ends the agent makes the place's work over

### Requirement: A finish of a statechart's delivered manual stage has it pass

A finish of a statechart place whose manual stage delivered and has another after it SHALL end that session finished, and its stage SHALL then pass, so the next stage starts and nothing is submitted. A retry of the submission before that finish SHALL be refused, naming the finish (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: The finish, then another

- **WHEN** such a stage waits, its caller finishes the place, and finishes it again
- **THEN** the next stage's session starts at the first finish, and the second is refused

### Requirement: A finish of a delivered manual last stage submits its place

A finish of a place whose kind lands and whose manual last stage delivered SHALL end that stage finished and have the place submitted. A retry of its submission before that finish SHALL be refused, naming the finish (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A retry of the submission, then the finish

- **WHEN** the one stage of a kind that lands, manual, of either format, delivers, and its caller retries the submission, and then finishes the place, and finishes it again
- **THEN** the retry is refused with `flume finish` in its words and nothing is submitted, the first finish submits the place, and the second is refused

### Requirement: A finish of a question counts from the stage's entry

A finish of a stage that waits on its question SHALL count its
deliverable from the stage's entry, whatever answers it took since. It
SHALL be refused, naming what is missing, where the deliverable does not
exist, unless its caller says that the stage owes nothing, or where a file
that git tracks holds an uncommitted change, forced or not. A refusal for
a missing deliverable SHALL name the option by which the caller says that
the stage owes nothing (24, 25, 109).

#### Scenario: Committed before its last answer

- **WHEN** a code agent commits, asks, takes an answer in its session, asks again with no new commit, and its caller finishes the place
- **THEN** code reads delivered at that commit (25, 109)

#### Scenario: Something is missing

- **WHEN** a caller finishes a stage that asked with a task open, with a tracked file changed, or with nothing made
- **THEN** the finish is refused naming the task, the file or the commits that are missing, and `--owes-nothing` where the deliverable is, the agent is not ended, and the question stands (24, 109)

### Requirement: A caller says that a stage owes nothing

A finish with `--owes-nothing` of a stage that waits on its question and whose deliverable does not exist SHALL end the stage finished and never delivered, auto or manual, its words saying that no deliverable was made and who said that it owes nothing. The place SHALL go on from the head as it stands; one whose branch holds no change against its base SHALL be over as `done`, nothing submitted.

#### Scenario: A fix with nothing to do

- **WHEN** a fix's code agent asks with no commit made, and its caller `ops` finishes the place with `--owes-nothing`
- **THEN** code's end in the store is `finished`, its closing message says that no deliverable was made and that `ops` said that the stage owes nothing, no end of code reads delivered, nothing is submitted, and the place is over as `done`

#### Scenario: A place that had stalled

- **WHEN** a fix's place stalled on its code agent's first question, the agent asked anew with nothing made, and the caller finishes the place with `--owes-nothing`
- **THEN** code ends finished, no wait of the place stands open, and the place is over as `done`

#### Scenario: A stage after it

- **WHEN** a stage asks, takes an answer, asks again with nothing made, another stage after it, and its caller finishes the place with `--owes-nothing`
- **THEN** the next stage starts, the branch's head unmoved

### Requirement: What saying that a stage owes nothing leaves as it is

A stage whose deliverable exists SHALL end at a finish with `--owes-nothing` as at one without. A file that git tracks with an uncommitted change SHALL refuse that finish, forced or not. The stop check SHALL send back no agent of a stage so finished, also while that agent lives.

#### Scenario: A stage that did deliver

- **WHEN** a fix's code agent commits and asks, and its caller finishes the place with `--owes-nothing`
- **THEN** code reads delivered and the fix is submitted

#### Scenario: A tracked file is changed

- **WHEN** a caller finishes with `--owes-nothing`, forced or not, a stage that asked while a tracked file holds an uncommitted change
- **THEN** the finish is refused naming the file, and the question stands

#### Scenario: The agent lives after the finish

- **WHEN** the terminal does not end the agent at such a finish, and the agent would go quiet
- **THEN** the stop check gives it no words

#### Scenario: The option on the command line

- **WHEN** the unit test `finish_reads_that_a_stage_owes_nothing` reads `flume finish fix--one` with `--owes-nothing` and with `--force`
- **THEN** the finish says that the stage owes nothing only with the first

### Requirement: A finish of a question that is refused

A finish of a stage that waits on its question SHALL be refused while a
take on the question holds, for a stage that delivers claims, and where
versions of the place wait on the person. Of a finish and an answer that
come at one moment, one alone SHALL be taken (42, 53, 109, 212).

#### Scenario: A finish while an answer is taken

- **WHEN** a caller finishes the place while an answer's words are being handed to its agent
- **THEN** the finish is refused naming the answer being taken, the answer is recorded and the stage goes on (42, 53)

#### Scenario: An answer after the finish

- **WHEN** an answer names the question of a stage that its caller finished
- **THEN** the answer is refused and nothing is typed (42)

#### Scenario: Claims wait

- **WHEN** a caller finishes a stage that asked and delivers claims, or one whose place has versions that wait on the person
- **THEN** the finish is refused naming the stage, and the versions where they wait (109, 212)

### Requirement: A retry of a lost conversation waits while its session runs

A retry of a conversation's stage reported lost SHALL be taken at once
and SHALL end no agent of that stage: an agent standing in its lost
start's pane, and any process running its session, are left as they
are. The retry SHALL mark the stage's start to carry the lost start's
conversation and SHALL answer that the stage waits for its conversation
to end, naming each process, where one runs it (49, 50, 77, 207).

#### Scenario: A bare agent at work in a lost talk's pane

- **WHEN** the fake terminal brought a lost talk's agent back bare and reads it working, its session scripted live, and the caller retries talk unforced
- **THEN** the retry is taken, its answer says talk waits for its conversation to end naming the process, and the fake terminal's log shows no close and no send (49, 77, 207)

#### Scenario: A session run in a pane flume did not make

- **WHEN** a lost talk's session runs in a pane of a caller's own, scripted live, and the caller retries talk forced
- **THEN** the retry is taken, talk waits, and flume closes nothing, forced or not (49, 207; core.18)

### Requirement: An answer reaches the agent kept open

A retry with words naming a stage ended short needing an answer, or a message to its place, while its agent is kept open, SHALL be its answer: the core SHALL hand the question and the answer to that agent, record the answer on that stop-short with its act and when it was sent and received, and carry the stage on as begun under the same start, starting and ending no agent and counting no start (42, 47 to 50, 53 to 55, 198).

#### Scenario: A retry's answer

- **WHEN** a code agent ended short needing an answer, "Which file?", its agent kept open, and its caller retries code with the words "notes.md"
- **THEN** the same agent receives "The question: Which file?" then "The answer: notes.md" as one prompt, code reads begun under its first start and started once, and the stop-short's end holds the answer "notes.md" with `retry` and when it was sent and received (S4, 42, 49, 50)

#### Scenario: A tell's answer

- **WHEN** a caller runs `flume tell`, message's alias, with "notes.md" to a place whose code ended short needing an answer, its agent kept open
- **THEN** the same agent receives the question then the answer, code reads begun under its first start, and the stop-short's end holds the answer with `message` (42, 53, 55)

#### Scenario: A message's answer

- **WHEN** a caller messages "notes.md" to a place whose code ended short needing an answer, its agent kept open
- **THEN** the same agent receives the question then the answer, code reads begun under its first start, and the stop-short's end holds the answer with `message` (42, 53, 55)

#### Scenario: An answer taken before its session ends

- **WHEN** a code agent kept open takes a message's answer, commits and ends its session, and a settle reads it let go, `agent_ended`, before the message reads the answer received
- **THEN** the stop-short's end holds the answer with `message`, and code, carried on under its first start, reads delivered from its commit (42, 96, 121)

#### Scenario: A repeating stage's answer

- **WHEN** the third repetition of change@2's code stops short needing an answer, its agent kept open, and its caller retries code with words
- **THEN** the same agent receives the question and the answer, and code carries on its third group under the same start, never its first group with a task unticked (142, 198)

#### Scenario: An answer the agent does not take

- **WHEN** an answer is given while the asking agent is asking a person in its pane, until ten minutes pass
- **THEN** it is refused with nothing typed, nothing is recorded, and the stage still waits on its answer (53, 54)

#### Scenario: An answer after the time passed

- **WHEN** a retry with words comes once the agent's time kept open has passed, before any settle read it let go
- **THEN** the agent reads let go, it is ended once quiet, and a fresh agent starts whose prompt carries the question and the answer (42, 49, 198)

### Requirement: An answer names the stop-short it answers by its key

A retry, or a message that answers an agent kept open (198), naming a
stop-short's key by `--answers <key>` SHALL be taken only while the
place waits on that stop-short, and SHALL record on its end the
answer's words, who gave them, as the command's recipient names it,
and when. Otherwise it SHALL be refused, naming the answer taken, who
gave it and when, or the move the place waits on now, and SHALL end,
start and type nothing. An answer with no key SHALL be taken as before
(42, 49, 53).

#### Scenario: One answer taken by a fresh agent

- **WHEN** a construct ended short needing an answer under the key `stage/construct/1/ended-short`, naming `east/ops`, on a host that keeps no agent open, and the run of `east/ops` retries construct with that key and its words
- **THEN** a fresh agent starts whose prompt carries the question, then the words, and status gives the end answered by `east/ops`, with when

#### Scenario: One answer taken by the agent kept open

- **WHEN** the same stop-short's agent is kept open for its answer, and the run of `east/ops` retries construct with that key and its words within its time
- **THEN** the answer reaches that agent's session, no agent is ended or started, the stage carries on under its first start, and status gives the end answered by `east/ops`, with when (S93)

#### Scenario: A second answer to the same question

- **WHEN** a retry from the pane `ops` names the same key a minute later
- **THEN** it is refused naming `east/ops`, its words and when, and no agent is ended or started (S93)

#### Scenario: A tell naming an answered key

- **WHEN** a message from the pane `ops`, by `flume tell` or `flume message`, names the same key with its words, while the agent is still kept open
- **THEN** it is refused naming `east/ops`, its words and when, and nothing is typed

#### Scenario: An answer after the place moved on

- **WHEN** construct, retried with an answer, delivers, code starts, and a late retry names construct with the first stop-short's key
- **THEN** it is refused naming the move the place waits on now, none, and code goes on

#### Scenario: A second stop-short of one start

- **WHEN** construct's agent, kept open, takes an answer in its session and then stops short again
- **THEN** the second stop-short's key is `stage/construct/1/ended-short/1`, a retry naming it is taken, and one naming `stage/construct/1/ended-short` is refused as answered

#### Scenario: An answer with no key

- **WHEN** a caller retries a stage that ended short with words and no key
- **THEN** it is taken as before, and the end records the answer with no key named

### Requirement: A retry names the question of a wait

A retry naming by `--answers` the key or the id of a wait's question, a lost stage's among them, SHALL be taken only while that question takes a retry, and SHALL start what the question waits on. It needs no words. Otherwise it SHALL be refused before anything is ended or started, saying that the question was answered, that the place holds no such question, or that the question is another stage's (`each-wait-of-a-place-on-its-caller-is-one-question`).

#### Scenario: One question named twice

- **WHEN** the engine scenario `cut off: a second retry that names an answered question is refused as answered, by its key and by its id, and starts nothing` names a lost code stage's question in two retries
- **THEN** the first starts code's run 2, and the second is refused, saying that the question was answered, with one agent started

#### Scenario: A question answered since a retry read it

- **WHEN** the unit test `a_retry_whose_question_was_answered_writes_nothing` has two retries that name one question write one after the other
- **THEN** the second is told that the question was answered, and the place's state stays as it was

#### Scenario: Two restarts in ten minutes

- **WHEN** the engine scenario `cut off: two restarts of the computer in ten minutes ask two questions, and a retry of each starts one agent` reboots the fake host, retries by the question, and reboots it again ten minutes later
- **THEN** the second loss is a new question, a retry naming the first starts nothing, and one naming the second starts code again

#### Scenario: A question misnamed

- **WHEN** the engine scenario `cut off: a retry that names no question of the place, or another stage than its question's, is refused and starts nothing` names a key that the place never asked, and names code's question for the submission
- **THEN** each is refused, saying why, and no agent starts

#### Scenario: On the command line

- **WHEN** the test `a_retry_names_a_lost_stages_question_once` runs `flume retry <place> --answers <key>` twice with the key of a lost stage's question
- **THEN** the first starts code again, and the second is refused, saying that the question was answered

### Requirement: A retry that names its question runs alone

flume host SHALL take no retry of a place while one that names its question is under way, and none that names its question while any other is. The refusal SHALL come before anything is read, ended or started, and SHALL say that another retry is being taken now. So no retry ends the fresh agent of another that answered the same question (`each-wait-of-a-place-on-its-caller-is-one-question`).

#### Scenario: Two callers at the same moment

- **WHEN** the engine scenario `cut off: two callers that name one question at the same moment start one agent, which no close ends, and one of them is refused` has a second caller name the question while the terminal opens the first one's agent, and has two callers begin together forty times
- **THEN** one retry is taken each time, one agent is opened and lives, and nothing is closed

#### Scenario: What runs beside what

- **WHEN** the unit test `a_retry_that_names_its_question_runs_alone` begins retries of two places
- **THEN** one with its question's name runs beside none of its own place, and those with none run beside each other

### Requirement: An answer is claimed before it is typed

An answer handed to the agent kept open, and one naming its key that a
fresh agent carries, SHALL claim its stop-short's end by
compare-and-set, taken only while the place waits on that stop-short,
no answer is recorded on it and no other answer's claim holds, and SHALL
let the claim go where its answer is not recorded. An answer that finds
another's claim SHALL be refused, naming who gives it, since when and
when it lapses, and SHALL end, start and type nothing (42, 53, 75;
core.54).

#### Scenario: Two answers at once

- **WHEN** the run of `east/ops` retries construct naming its key while the agent kept open has not yet waited for input, and a retry from the pane `ops` naming the same key is checked meanwhile
- **THEN** the second is refused naming the answer `east/ops` gives, nothing of it is typed, and once the agent waits the first reaches its session and is recorded, no claim left on the end (75)

#### Scenario: An answer not taken

- **WHEN** an answer naming the key is refused because the agent kept open does not wait for input within the hand's bound
- **THEN** nothing is typed, the end holds no claim, and a later answer naming the key is taken

### Requirement: A take names its host, its command and its words

The claim, an answer's take, SHALL name the host it was taken on, the
command of flume's that took it by its process's id and start, so a
reused id never reads as the same process, and the answer's words, all
written before any word is typed, and SHALL be marked sent before each
sending of the words to the agent kept open (42, 53, 75).

#### Scenario: A take written before a word is typed

- **WHEN** `east/ops`'s answer naming the key waits for the agent kept open to wait for input
- **THEN** the end's take names the fake host, the answering command and the answer's words, nothing sent, and once the agent waits the answer is typed and recorded, no take left (75)

#### Scenario: A take that holds names its lapse

- **WHEN** a retry from the pane `ops` naming the key finds `east/ops`'s take, whose command lives
- **THEN** it is refused naming `east/ops`, when the take was made, the command and host that made it and when it lapses, and nothing is typed (75)

### Requirement: A take whose command ended is settled from the agent kept open

Where a take's command no longer lives on the host it was taken on, the
next settle of the place or answer to it SHALL settle the take. One a
fresh agent or a resume carries SHALL be let go. One handed to the
agent kept open SHALL be recorded as the stop-short's answer, given by
the take's giver at the take's time, the stage going on in that
session, where its words reached the agent, and let go where they did
not. An answer SHALL never be typed twice (42, 53, 75).

#### Scenario: A take whose command ended after typing

- **WHEN** `east/ops`'s take on construct's stop-short is left by a command that ended once its words reached the agent kept open, which works
- **THEN** the next settle records the answer, given by `east/ops` at the take's time, no take left, and status gives construct begun under its first start, nothing more typed

#### Scenario: A take whose command ended before typing

- **WHEN** a take is left by a command that ended before any word was typed, and a retry from the pane `ops` names the key
- **THEN** the take is let go, the retry's words are typed once and recorded as `ops`'s

### Requirement: An answer goes through the agent's channel where it has one

The core SHALL post the question and the answer once to the channel of the agent's session, whatever the agent does, and type nothing in its terminal. Where its program gives no channel, or the channel is not reached, it SHALL type them at the agent's prompt, as a prompt is sent (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: An answer to an agent that works

- **WHEN** the conformance scenario of `the_page_answers_by_the_channel` answers a code agent whose program gives a channel, kept open and working
- **THEN** its channel takes one line, the question and the answer, its terminal is typed nothing, and the stop-short holds the answer

#### Scenario: A half-typed line

- **WHEN** a person typed a line in the terminal of an agent whose program gives a channel and did not send it, and an answer comes from elsewhere
- **THEN** the answer reaches the agent by its channel, and the line stands as it was typed

### Requirement: An answer posted to a channel is never typed besides

Where the channel took the question and the answer and the agent's own record does not read them received within 60 seconds, the answer SHALL be refused with nothing typed, and the stage SHALL still wait on its answer (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`).

#### Scenario: A session that takes no line

- **WHEN** the conformance scenario of `a_channel_that_holds_the_answer` answers an agent whose session does not take the line
- **THEN** the answer is refused, nothing is typed, and the question still takes an answer

### Requirement: A posted answer that its session reads late is the answer while the question is open

Where the line of an answer that was refused turns up in the agent's own record while its question is open and no other answer is being taken, the core SHALL record it as the answer, with who gave it and when it was sent, the stage's last ask what stood then (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`, `a-deliverable-counts-only-when-made-since-its-stages-last-ask`).

#### Scenario: A line read late

- **WHEN** the conformance scenario of `a_line_read_late` has the session take the line after the answer was refused, the agent commit, and another caller answer
- **THEN** the first answer is recorded with its giver and the time it was posted, the second is refused and sent nowhere, and code delivers at that commit

#### Scenario: A question after a line read late

- **WHEN** the conformance scenario of `a_question_after_a_line_read_late` has the session take the line and the agent stop short again
- **THEN** the first question holds the answer, and the second stands under a key of its own

### Requirement: A posted answer is noted before it is posted, and looked for

The core SHALL note each answer that it posts to a session's channel in the place's own folder before it posts it. It SHALL look for the lines of the refused ones before the steps of a settle, before another answer is taken, and at the agent's own stop-short and stop check (`a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).

#### Scenario: A restart between

- **WHEN** the conformance scenario of `a_line_read_after_a_restart` starts flume host again between the refusal and the line's turning up
- **THEN** the answer is recorded with its giver and the time it was posted

### Requirement: A posted answer read once its question is closed changes nothing

Where the line of a refused answer turns up in the session after its question took another answer, or after a new question took its place, the core SHALL record nothing of it (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`).

#### Scenario: Another answer came first

- **WHEN** the conformance scenario of `a_line_read_after_another_answer` records a typed answer after the refusal, and the line turns up then
- **THEN** the typed answer stands, and the place's ends and its start's count of answers stay as they were

### Requirement: Words typed to an agent answer its question once it records them

`flume answered` SHALL record what a person typed in the terminal of a stage's live agent as the answer to its open question, only with the identity and the secret of the agent's start, and in one write. The answer SHALL be the words of the prompts named, whole, which the core reads from the agent's own session, for a question asked in words, and the parts given for one asked as a set (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: A typed answer

- **WHEN** the conformance scenario of `a_typed_answer` types an answer to a code agent whose question is open, and the agent commits and then records it
- **THEN** the question and the place's wait close, no agent is started and nothing is typed, and code delivers at that commit

#### Scenario: The parts of a set

- **WHEN** the conformance scenario of `a_set_answered` records picks, words and a number from two prompts
- **THEN** the end holds them as given and both prompts, in the order in which they were typed

### Requirement: A typed answer names its prompts and no person

The end SHALL hold with a typed answer its prompts with their times and the computer, its name shortened where an event cannot hold it, and no name of who typed them. The stage SHALL go on under the same start, its last ask the first prompt named, with the head, the time and the claim store's entry that the core noted at that prompt (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: What was made before the record

- **WHEN** the conformance scenario of `a_typed_answer` commits after the prompt and records the answer later
- **THEN** the start's last ask holds the prompt's time and the head before the commit

### Requirement: A record that rests on no person's words is refused

The core SHALL refuse a recorded answer, say why and leave the question open, where the question is not the stage's open one; where the answer does not fit the question's form; where words given for a part are not in the prompts named; where more than 500 prompts are named; and where a prompt named is not in the session, came before the question, or was sent by flume, another agent or a task (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: Prompts that are no answer

- **WHEN** the conformance scenario of `prompts_that_are_no_answer` names a prompt that flume sent, one of another agent, one from before the question, one that the session does not hold, none, and 501
- **THEN** each is refused with its reason, and the question stays open

### Requirement: One answer counts, the first that flume took

An answer recorded by the agent after another was taken SHALL be refused with that answer's words and who gave it, and an answer from elsewhere after a recorded one SHALL be refused as any second answer (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`).

#### Scenario: Two at one time

- **WHEN** the conformance scenario of `the_first_counts` answers from elsewhere and then records a typed answer, and the other way round
- **THEN** the first of each counts, the second is refused with the first's words, and the agent gets one answer

### Requirement: A typed prompt closes no question

A prompt that a person types SHALL change nothing of an open question but the time that its agent is kept open. The core SHALL note with it what stood then, under the prompt's key, in the place's own folder, and SHALL write none of its words anywhere (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`, `a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing`).

#### Scenario: A question back

- **WHEN** the conformance scenario of `a_question_back` types a question back to a code agent whose question is open
- **THEN** the question stays open, neither the store nor the place's folder holds the words, and a later answer is taken

### Requirement: How a take's words are read reaching the agent kept open

A take's words SHALL read reached where the agent's own record reads them received, as a prompt or from its channel, or, for a profile that builds no such record, where the agent reads working or asking after a sending; and not reached where nothing was sent, the agent ended, or it waits for input 60 seconds after the last sending. An agent read neither way SHALL keep its take until it lapses. No answer SHALL wait on a start for its agent to take it (42, 53, 75).

#### Scenario: A take whose words the agent's program took

- **WHEN** a take's words were sent to the agent kept open, its own record reads them received, and the command ended
- **THEN** the next settle records the answer, sent when the take's sending was marked

### Requirement: A take on another host holds until it lapses

A take on another host, and one that names no command, SHALL hold until
it lapses, and the settle that reads it lapsed SHALL let it go (42,
75).

#### Scenario: A take on another host

- **WHEN** a take names another host and a command no process of this host runs
- **THEN** each settle leaves it until it lapses, and the settle that reads it lapsed lets it go

### Requirement: A message to a place's agent

A message naming a place, but one that is its stage's answer, SHALL wait at the address of the place's agent, or at the role's address where the place is a role's. It SHALL start, end, hold and move no stage, but as the answer to an agent kept open or as the resume of a hibernating stage, and nothing of it SHALL be typed into an agent that works or asks (53 to 55, 198, 213; `a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: A message into a question, then into work

- **WHEN** a caller messages an agent that is asking, then messages it again while it works
- **THEN** each is recorded at once and nothing is typed, the question still stands, and the stage is unchanged (S6)

#### Scenario: A message once the agent is let go

- **WHEN** a caller messages a place whose code ended short needing an answer and whose agent was let go
- **THEN** the message is recorded and waits, the stage still waits on its answer, and the status answered names the retry that answers it, whose fresh agent's prompt carries the message (42, 53, S104)

#### Scenario: A message naming a role's place

- **WHEN** a caller messages the place of `east/planner`'s run, which works
- **THEN** the message is a delivery at `east/planner`, and the place has no address of its own

### Requirement: A message to a role's address

A message naming a role's address that one source of the host declares,
with a run, a standing agent or carried, SHALL be recorded at once as a
delivery to that address, keyed `message/<stream>/<role>/<token>`, its
words after a first line naming who sent it; SHALL wake the address's
run where its source gives it a run and none is live or waiting for
room; and SHALL answer with its key, the address and what it found,
waiting on no bound (53, 132, 193, 214, C.7).

#### Scenario: A message to a role with no run live

- **WHEN** the pane `ops` messages `east/planner`, whose source gives it a run and none is live, "the nightly job failed"
- **THEN** the answer gives a key `message/east/planner/<token>`, the address and its run woken; the host's deliveries hold one delivery under that key whose one reader is `east/planner` and whose message begins `ops messages:` with the words after it; and one run of the address is launched (132, 214)

### Requirement: A message no address can take is refused

A message naming a role's address no source declares, two declare, or whose stream the host does not declare SHALL be refused naming why, recording nothing; and one naming an address with `--answers` SHALL be refused naming that an answer is a place's (42, 53, 132, 193).

#### Scenario: A message to an address no source declares

- **WHEN** a caller messages `east/nobody`, which no source declares
- **THEN** it is refused naming that no source declares it, and the host's deliveries are unchanged (132)

#### Scenario: A bound with an address

- **WHEN** a caller messages `east/planner` with `--within 1m`
- **THEN** it is refused as an option `flume message` does not know, and nothing is recorded

#### Scenario: An answer with an address

- **WHEN** a caller messages `east/planner` with `--answers stage/code/1/ended-short`
- **THEN** it is refused naming that an answer goes to the place that asked it, and nothing is recorded

### Requirement: A message's target

A message's target SHALL be a role's address where it is `<stream>/<role>`, each part a word and neither `.` nor `..`; the agent of the place that holds it where it is `place/<kind>--<name>/<token>`, refused where no place that stands holds that address; and otherwise SHALL name a place as every command names one (53, 132).

#### Scenario: An address and a place

- **WHEN** `flume message east/planner "words"` and `flume message fix--one "words"` run against the fakes, and `./east/planner` names a place's location
- **THEN** the first is a delivery at `east/planner`, the second a message to `fix--one`'s agent, and `flume message ./east/planner "words"` messages that place

#### Scenario: A reply to a place's agent

- **WHEN** the agent of `fix--two` messages `fix--one`, and `fix--one`'s agent runs `flume message` with the sender its inbox names, then with that address and another token
- **THEN** the first is a message to `fix--two`'s agent, and the second is refused naming that no place holds the address

### Requirement: A member's retry of a talk that sleeps is its resume

A member's `retry` with no words, on the talk of an open elaboration whose agent sleeps, SHALL resume its session as `flume resume` does, its question open still, and count no start. Where its resume waits for room already, it SHALL change nothing and start nothing beside it (`a-resume-goes-on-with-the-hibernating-stages-own-session`).

#### Scenario: Try again after three weeks

- **WHEN** a talk of an open elaboration sleeps on its question for three weeks, and a member makes `retry` on that question
- **THEN** its session goes on, its starts unchanged and its question open, and the move is answered done

#### Scenario: Try again twice with no room

- **WHEN** the host has no room, and the member makes `retry` twice
- **THEN** one resume waits for room, the second `retry` changes nothing, and once there is room that resume goes on in the session

#### Scenario: Try again where the transcript is gone

- **WHEN** the transcript of the sleeping talk is gone, and a member makes `retry` on its question
- **THEN** the talk starts afresh, and flume's words say why

### Requirement: A retry names the session it left

Where `flume retry` starts a talk anew that slept, or whose resume waited for room, its answer SHALL name the talk's stage and the session that it left, and say that `flume resume`, or the resume that waited, would have gone on with it. The transcript of that session SHALL be kept.

#### Scenario: A command's retry of a talk that sleeps

- **WHEN** `flume retry` with no words names the place of a sleeping talk, and in another run one whose resume waits for room
- **THEN** each starts the talk anew, and the answer names the session `s-1`, and whether its resume waited for room

### Requirement: A retry of a hibernating stage

A retry with words naming a stage that waits on its answer and whose
agent hibernated SHALL resume that agent's session, the question then
the words its prompt, counting no start. A retry of any other
hibernating stage SHALL start it afresh as any retry does, its
hibernation over, carrying no conversation (42, 49, 212, 213).

#### Scenario: A retry with words answers a hibernated agent

- **WHEN** a code stage of a kind that hibernates it ended short needing an answer and its agent hibernated at the end of its keep-open time, and its caller retries code with "notes.md"
- **THEN** code resumes its session, its starts unchanged, its prompt the question then "notes.md" (42, 49, 213)

#### Scenario: A retry of a hibernating conversation

- **WHEN** a caller retries a place whose talk conversation hibernates, with no words
- **THEN** talk's second start is a fresh agent that resumes no conversation, and its hibernation is over (49, 212)

### Requirement: A stop of a hibernating stage

A stop of a place whose stage hibernates SHALL be taken with no agent
to end: the hibernation SHALL be over and the stage read stopped, or,
where it waits on its answer, stay ended short with its close read
stopped, so nothing resumes it after (42, 51, 212).

#### Scenario: A hibernating conversation stopped

- **WHEN** a caller stops a place whose talk hibernates, then messages it
- **THEN** the stop is taken and talk reads stopped, and the message is refused naming the place's want of a live agent, nothing typed and nothing started (51, 53, 212)

### Requirement: A message to a hibernating stage resumes it

A message naming a place whose stage hibernates SHALL resume the stage: recorded at its agent's address, what waits there the resumed agent's prompt, each with its confirm; or, where the stage waits on its answer, recorded as that answer on its stop-short alone, the prompt the question, its words and then what waits (53, 198, 213).

#### Scenario: A message to a hibernating stage

- **WHEN** a caller messages a place whose talk hibernates "go on"
- **THEN** the message is recorded, and talk resumes by `message` with a prompt holding who sent it, "go on" and the command that confirms it (53, 213)

### Requirement: A retry replaces the place's run

A retry of a stage that waits for room SHALL end that wait in a write of its own, before its fresh run starts or waits again. Of the words that retries gave the stage, that fresh run SHALL carry the last alone. In a place of a simple kind it SHALL end the place's one wait, whatever stage waits. A retry SHALL never open its fresh agent beside a live agent of the place (30, 49, 50, 70).

#### Scenario: A retry of a stage that waits for room

- **WHEN** a code stage waits for room on a full host, and its caller retries it with words, then again with other words
- **THEN** each retry ends the wait and the stage waits anew since the retry, with that retry's words alone, and once room frees one agent opens, given the last retry's words and not the first's (30, 49, 70)

#### Scenario: A retry of a stage whose agent is live

- **WHEN** a stage's agent stopped short needing an answer and is kept open and quiet, and its caller retries the stage with no words
- **THEN** the fake terminal's log holds the close of that agent before the open of the fresh one, and two agents are opened in all (30, 49, 50)

### Requirement: No act goes past a start that the terminal has not answered for

While the terminal has not answered whether anything of a place's unanswered start runs, a retry, a stop, a drop or a done of the place, forced or not, SHALL be refused before it changes anything, naming the start and the terminal's words. Once what the open left is found, the act SHALL end it as it ends any agent, one not quiet only when forced (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: A retry before the terminal answers

- **WHEN** the engine scenario `late opens: no act goes past a start the terminal has not answered for` launches a fix whose open goes unanswered, then retries, force-retries and force-drops it, and then the fake terminal answers that nothing of the start runs and the caller retries again
- **THEN** each of the first three is refused naming the start and that the terminal did not answer, with the held state unchanged and no open logged, and the last opens the stage's second start

#### Scenario: A retry beside a late agent

- **WHEN** the engine scenario `late opens: a retry ends a late agent only once quiet or forced` retries a fix whose late agent works, then retries it forced
- **THEN** the first is refused naming the agent and ends nothing, and the second closes it before the stage's second start opens

### Requirement: A submission waits for each stage before it

A place whose kind lands SHALL be submitted only once no stage that its kind names is still to come, whoever asks: a caller's retry, forced or not, a move on a question or flume's own next step. A stage that has not started, waits, runs or stopped short is still to come, and that no agent is live SHALL never count as its end (`flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict`).

#### Scenario: Asked for between two stages, and in the middle of the last

- **WHEN** the engine scenario `a_submission_before_the_last_stage` asks for the submission of a fix with the stages code and check, once code has delivered and check has not started, and again while check's agent works and while it is quiet
- **THEN** each ask is refused with `not submitted: check is still to come`, the merge queue gets no submit, check runs on, and the place is submitted once, at the commit that check delivers

#### Scenario: Each stage delivered, and the submission refused

- **WHEN** the same scenario has the merge queue refuse that submission, and the caller retries it
- **THEN** the retry submits the head

### Requirement: A stage that the kind leaves out holds no submission back

A stage that the kind's own rule leaves out, as the close of an elaboration does, SHALL hold no submission back. A statechart's stages SHALL be over once its run is.

A stage that a retry of a later one passed over SHALL be still to come. Where the last stage delivered past it, the place SHALL not be submitted, and SHALL wait on its caller to retry the stage passed over.

#### Scenario: A stage passed over

- **WHEN** the engine scenario `a_stage_that_a_retry_passed_over` stops a fix's code, retries check, which delivers, and then retries code
- **THEN** the place is not submitted once check delivered and waits on a retry of code, and after code check runs again and the place is submitted at what it delivers

#### Scenario: A statechart's run that is not over

- **WHEN** the engine scenario `a_submission_before_a_run_is_over` asks for the submission of a statechart place whose stage `main.test` works
- **THEN** the ask is refused naming `main.test`, and nothing is submitted

### Requirement: Status names the retry of a stage passed over

Once the last stage of a place delivered past a stage that a retry passed over, status SHALL name the retry of that stage whenever the merge queue has no submission of the place, also once an earlier submission of it landed, and where the last stage is manual, since a finish would submit nothing.

#### Scenario: A stage passed over, and the submission landed

- **WHEN** the engine scenario `a_passed_over_stage_whose_submission_lands` lands the submission that an older flume made of a place whose code was passed over
- **THEN** the place stays live, and status says that it waits on a retry of code

#### Scenario: A stage passed over before a manual last one

- **WHEN** the engine scenario `a_passed_over_stage_before_a_manual_last_one` has the manual check of a fix deliver past its stopped code
- **THEN** status says that the place waits on a retry of code, and names no finish

### Requirement: One decision says which commit may be sent

Which commit of a place may go to the merge queue SHALL be one decision, made from what the place holds: the head of its branch, once each stage before the submission has delivered and its caller has finished each manual one (`a-stages-end-takes-the-policy-auto-or-manual`). Each way to the merge queue SHALL ask it, and none SHALL read the head for itself.

#### Scenario: A retry, and flume's own step

- **WHEN** the engine scenario `a_submission_before_the_last_stage` has a caller ask early, and flume submit by itself once check has delivered
- **THEN** the first sends nothing, and the second sends the head

#### Scenario: A manual last stage

- **WHEN** the engine scenario `a_submission_before_a_manual_last_stage` asks for the submission before a fix's manual last stage has delivered, asks again once it has, and then finishes it
- **THEN** the first refusal names the stage as still to come, the second names `flume finish`, and the finish submits the head

### Requirement: A finished manual last stage has its finished commit sent alone

Where the last stage before the submission was a manual one, the decision of which commit may be sent SHALL name the commit that its finish was given at, and no later one. A finish SHALL be refused, and nothing recorded, while the branch's head cannot be read (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A later commit

- **WHEN** the engine scenario `a_commit_after_the_finish_waits_for_another` retries the submission once a commit came after the finish
- **THEN** the retry is refused, nothing is sent, and a second finish sends the later commit

### Requirement: A submission asked for too early is refused and not kept

A submission asked for while a stage is still to come SHALL be refused with words that name the stage and say that flume submits the place by itself after the last one. The refusal SHALL end no agent, send nothing and keep nothing of the ask.

#### Scenario: Nothing kept of a refused ask

- **WHEN** the engine scenario `a_submission_before_the_last_stage` asks for the submission, forced and unforced, before check has delivered
- **THEN** the place holds no submission due and none in flight after each refusal

### Requirement: A retry of the submission answers as the submit went

A retry naming the submission SHALL answer done only where the merge queue took the place's head, gave its entry back, or holds it landed. Where the merge queue refused it, or flume could not make it, the retry SHALL be refused with the words. Where no answer came, it SHALL be refused saying that it is not known yet whether the submit was made (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: The merge queue refuses

- **WHEN** the engine scenario "caller: a retry of a submission the merge queue refuses is refused with its words" has the fake merge queue refuse a retried submit with `the queue is closed`
- **THEN** the retry's answer is refused with those words, and the place waits on its caller with them

#### Scenario: A refused retry's exit

- **WHEN** the test `a_refused_retry_of_a_submission_exits_as_a_refusal` runs `flume retry <place> --submission` over a merge queue that refuses the submit
- **THEN** the command exits with a refusal's code and prints the merge queue's words

#### Scenario: No answer from flume host

- **WHEN** the engine scenario "caller: a retry with no answer says it is not known yet" has the fake submitter give no answer to a retry
- **THEN** the retry is refused with words that say it is not known yet whether the submit was made and name `flume status`, and none that say it was not made

#### Scenario: Taken

- **WHEN** the engine scenario "caller: a retry the merge queue takes answers done" retries a refused submission that the fake merge queue now takes, then one it decides at once
- **THEN** each retry answers done

### Requirement: A retry's words are kept until an agent has read them

Where a retry's start never began, or waited for room or on readiness, the stage SHALL keep the retry's words and the question before them. A later retry with words SHALL replace the words and keep the question. One with none SHALL give both (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: Two retries with words

- **WHEN** the engine scenario "retry: words that no agent read are kept until other words replace them" has a retry with words whose start never begins, then a second with other words
- **THEN** the second's agent gets the second's words and none of the first's

#### Scenario: A second retry with none

- **WHEN** the same scenario makes the second retry with no words
- **THEN** its agent gets the first's words

#### Scenario: Words beside a send-back

- **WHEN** the engine scenario "fix round: the words of a send-back stand before the retry's" retries with words a fix round whose start never began, and in another run one that waits for room
- **THEN** each fresh agent's prompt holds the merge queue's words, then the retry's

### Requirement: A stop-short right after a start is heard the first time

An agent that stops short has read the words. Its stop-short SHALL be taken the first time, also where no settle has read its prompt's receipt, and the stage SHALL then keep the words no longer. `flume host` SHALL first take in what the agent's hooks left in the place's folder, so the receipt that stands there is recorded with the end (`an-agent-stops-short-only-through-flume-with-its-starts-secret`).

#### Scenario: A stop-short before the receipt is taken in

- **WHEN** the test `a_retried_start_that_stops_short_at_once_is_heard_the_first_time` leaves the receipt of a retried start's prompt in the place's folder, and its agent then runs `flume needs`
- **THEN** the stop-short is taken, the stage ends short, and the prompt reads received

#### Scenario: A stop-short with no receipt read

- **WHEN** the engine scenario "retry: a retried start that stops short with no receipt read yet is heard the first time" has a retried start stop short whose receipt nothing gives
- **THEN** the stop-short is taken, and the stage keeps none of the retry's words

### Requirement: A retry whose words can reach no agent is refused

A retry with words SHALL be refused, saying why, before it ends or changes anything, where it names the submission or a command stage, which run no agent. Where the stage waits on readiness and readiness fails again, the retry SHALL be refused with the failed step's words, and its own words SHALL be kept for the next retry (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: The submission

- **WHEN** the engine scenario "retry: words for the submission are refused" retries a fix's submission that the merge queue refused with words, then a base place's
- **THEN** each is refused saying that a submission runs no agent, the place waits as before, and the fake merge queue logs no submit

#### Scenario: Readiness fails again

- **WHEN** the engine scenario "retry: words beside a readiness that fails again are refused and kept" retries a change's construct with words while readiness fails, then with none once it passes
- **THEN** the first is refused with the failed step and says that the words are kept, and the second's agent gets them

### Requirement: A retry of a stage that starts no more is refused first

A retry of a stage that the close of the place's elaboration passed over, or that a close came before, SHALL be refused, naming the close, before it ends an agent or writes anything, with force too. The agent of the later stage SHALL go on.

#### Scenario: A talk that a close passed over

- **WHEN** the scenario `elaborations: a retry of a stage that a close passed over` retries the closed talk `conclude` while `publish` works, with and without force
- **THEN** each retry is refused naming the close, publish's agent stays, and the place ends with publish's end

### Requirement: Each command is asked whole of flume host

Each command of flume SHALL send flume host its words, folder, environment and the files that it names, with an id that it makes, and SHALL print the output and take the exit that flume host answers. It SHALL act on nothing itself. Where no flume host answers, it SHALL be refused, naming the socket. `flume host`, the hooks, and `relay` and `open`, which are the person's screen and keys and write no event, alone SHALL run in their own process (`each-command-of-flume-asks-flume-host`).

#### Scenario: A command

- **WHEN** the test `a_commands_output_and_exit_are_those_of_its_code` runs commands through flume host
- **THEN** each prints and exits as its code does

#### Scenario: No flume host

- **WHEN** the test `a_command_with_no_flume_host_is_refused_and_writes_nothing` runs a command with no socket served
- **THEN** it is refused naming the socket, and nothing is written

#### Scenario: Words that do not parse

- **WHEN** the test `words_that_do_not_parse_ask_nothing` gives a command words that it does not take
- **THEN** it is refused in its own process, and flume host is asked nothing

#### Scenario: The caller's variables

- **WHEN** the test `a_commands_variables_are_its_callers` runs a command under variables that flume host lacks
- **THEN** the command reads its caller's variables

### Requirement: One command runs once for its id

flume host SHALL run a command once for its id. A second ask with that id SHALL get the answer of the first, waiting for it where it still runs. flume host SHALL keep its newest 256 answers in memory (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: A command asked twice

- **WHEN** the test `a_command_asked_twice_with_one_id_is_done_once` sends one command two times
- **THEN** it runs once, and both answers are the same

### Requirement: A command that waits says so

While a command runs, flume host SHALL send its client a line every ten seconds, and the command SHALL show it on its error stream, `flume wait` the first alone. A client that goes away SHALL end a `flume wait` alone: every other command SHALL run to its end. A client that gets no answer SHALL say that it is not known yet whether the command was done, never that it was not.

#### Scenario: A long submit

- **WHEN** the test `a_long_submit_sends_its_client_a_line_every_ten_seconds` asks a submit that the merge queue holds up
- **THEN** the client gets a line every ten seconds and then the answer

#### Scenario: The line beside the answer

- **WHEN** the test `a_command_that_waits_says_so_beside_its_answer` runs commands that flume host sends the line for
- **THEN** each shows the line on its error stream, `flume wait` once, and its output is its answer alone

#### Scenario: A client that goes away

- **WHEN** the test `a_retry_whose_client_left_runs_to_its_end` kills a retry's client while the merge queue holds the submit
- **THEN** the submit is made once, and recorded

#### Scenario: No answer

- **WHEN** the test `a_client_with_no_answer_says_it_is_not_known_yet` ends the connection before the answer
- **THEN** the command says that it is not known yet, and exits non-zero

### Requirement: A request is recorded before its act

A caller's retry, stop, drop and done SHALL be events of the place, with who asked and when, committed before the act that they ask for begins (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A drop

- **WHEN** the engine scenario "drive store: a drop commits PlaceEnded dropped before its agent is closed, and a drop repeated holds one PlaceEnded" drops a place two times
- **THEN** the store holds the drop before the close of the agent, and holds it once, its words `its caller dropped it`
