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

### Requirement: The caller's hold

A stage or a submission its launch holds SHALL start only on a retry
that names it, and flume SHALL start nothing on hold of its own accord
(47, 70).

#### Scenario: Two held places

- **WHEN** a caller launches two places with every stage after construct and each submission on hold, and later retries one place's code stage, then its submission
- **THEN** only that place's code stage starts, then its submission is made, and no third place is made (S7)

### Requirement: Stop

A stop SHALL end the place's agent and nothing else: the stage neither
ends nor moves on, and waits for a retry or a drop. An agent that is not
quiet SHALL be stopped only when forced, and an end the agent did not
take SHALL be reported as a failure. Since a retry ends each agent of
the place before it runs its stage, the place's agents are of one stage
entry, and a stop SHALL name no entry (31, 51).

#### Scenario: A working agent stopped

- **WHEN** a caller stops a working agent unforced, then forced
- **THEN** the first stop is refused, the forced one ends the agent, and the stage waits for a retry neither ended nor moved on (S20)

### Requirement: Drop and done

A drop SHALL make a place's work over, end its agent, one not quiet only
when forced, and start nothing more (52). A done SHALL do the same for
a place whose kind does not land, and SHALL be refused, naming the
place, for one whose kind lands (114).

#### Scenario: Done on a fix

- **WHEN** a caller declares a fix place done
- **THEN** it is refused naming the place, and a drop of it is taken (S26)

#### Scenario: A drop that keeps the branch

- **WHEN** a caller drops a fix whose branch holds a commit its base lacks, its agent quiet
- **THEN** the agent is ended, the place removed through the place seam, and the branch kept and named in the answer (S9)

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

A retry with words naming a stage ended short needing an answer, or a
message to its place, while its agent is kept open, SHALL be its
answer: the core SHALL hand that agent the question and the answer as a
message is handed, record the answer on the stop-short it answers with
its act and when it was sent and received, end each hold on the stage,
and carry the stage on as begun under the same start, starting and
ending no agent and counting no start (42, 47 to 50, 53 to 55, 198).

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

- **WHEN** an answer is given while the asking agent is asking a person in its pane, until the message's bound passes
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

### Requirement: How a take's words are read reaching the agent kept open

A take's words SHALL read reached where its program took the sending
off the agent's start, where the agent's own record reads them
received, or, for a profile that builds no such record, where the
agent reads working or asking after a sending; and not reached where
nothing was sent, the agent ended, or it waits for input 60 seconds
after the last sending. An untaken sending SHALL be taken back as the
take goes. An agent read neither way SHALL keep its take until it
lapses (42, 53, 75).

#### Scenario: A take whose words the agent's program took

- **WHEN** a take's words were put on the agent's start, its program took them, and the command ended
- **THEN** the next settle records the answer, sent when the program took them, and the words leave the start

### Requirement: A take on another host holds until it lapses

A take on another host, and one that names no command, SHALL hold until
it lapses, and the settle that reads it lapsed SHALL let it go (42,
75).

#### Scenario: A take on another host

- **WHEN** a take names another host and a command no process of this host runs
- **THEN** each settle leaves it until it lapses, and the settle that reads it lapsed lets it go

### Requirement: A message to a place's agent

A message naming a place SHALL hand its words to the current stage's
agent as a prompt once it waits, received or sent again as a prompt is,
and SHALL be refused with nothing typed when the place has no live
agent and no hibernating stage, its agent asks, its stage waits on an
answer its agent is neither kept open nor hibernated for, or the bound
passes, ten minutes where none is given. It SHALL move no stage, but as
an answer to an agent kept open or as a resume (53 to 55, 198, 213).

#### Scenario: A message into a question, then into work

- **WHEN** a caller messages an agent that is asking, then messages it again while it works
- **THEN** the first is refused with nothing sent, the second reaches the agent once it waits, and the stage is unchanged (S6)

#### Scenario: A message once the agent is let go

- **WHEN** a caller messages a place whose code ended short needing an answer and whose agent was let go
- **THEN** the message is refused with nothing typed, naming the retry that answers the stage (42, 53, S104)

### Requirement: A message reaches a place's agent by its deliver part

A message to a place whose agent's profile offers deliver SHALL wait on
the agent's start for its take, within its bound, and SHALL send
nothing through the terminal; one not taken within the bound SHALL be
taken back with nothing typed, and one taken and not received SHALL be
put back for one more take (38, 54, 215).

#### Scenario: A message taken by the deliver part

- **WHEN** the fake agent's profile offers deliver, and a caller messages its place while it works
- **THEN** nothing is sent through the fake terminal, the message waits on the start untaken, and once the agent waits and takes it, it is read received and the message answers acted (54, 215)

#### Scenario: A message the deliver part never takes

- **WHEN** the fake agent's profile offers deliver, a caller messages its place with a bound of a minute, and the agent works past it
- **THEN** the message is refused with nothing typed, the start holds no message waiting, and a take after the bound gets nothing (54)

#### Scenario: A message taken and not received

- **WHEN** the fake agent's profile offers deliver, takes a message and reads it not received within 60 seconds, then takes it again and reads it not received again
- **THEN** the message is refused naming that the agent did not receive the words, and it was taken twice (38, 54)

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
- **THEN** the answer gives a key `message/east/planner/<token>`, the address and its run woken; the host's deliveries hold one delivery under that key whose one reader is `east/planner` and whose message begins `ops messages east/planner:` with the words after it; and one run of the address is launched (132, 214)

### Requirement: A message no address can take is refused

A message naming an address no source declares, two declare, or whose
stream the host does not declare SHALL be refused naming why, recording
nothing; and one naming an address with `--within` or `--answers` SHALL
be refused naming that a bound and an answer are a place's (42, 53,
132, 193).

#### Scenario: A message to an address no source declares

- **WHEN** a caller messages `east/nobody`, which no source declares
- **THEN** it is refused naming that no source declares it, and the host's deliveries are unchanged (132)

#### Scenario: A bound with an address

- **WHEN** a caller messages `east/planner` with `--within 1m`
- **THEN** it is refused naming that a bound is how long a message waits for a place's agent, and nothing is recorded

### Requirement: A message's target

A message's target SHALL be a role's address where it is
`<stream>/<role>`, each part a word and neither `.` nor `..`, and
otherwise SHALL name a place as every command names one (53, 132).

#### Scenario: An address and a place

- **WHEN** `flume message east/planner "words"` and `flume message fix--one "words"` run against the fakes, and `./east/planner` names a place's location
- **THEN** the first is a delivery at `east/planner`, the second a message to `fix--one`'s agent, and `flume message ./east/planner "words"` messages that place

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

A message naming a place whose stage hibernates SHALL be taken at once
and SHALL resume the stage, its words the resumed agent's prompt, or,
where the stage waits on its answer, the question then its words as
that answer (53, 198, 213).

#### Scenario: A message to a hibernating stage

- **WHEN** a caller messages a place whose talk hibernates "go on"
- **THEN** the message is taken at once, and talk resumes with "go on" as its prompt (53, 213)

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

Where a retry's start never began, or waited for room, on a hold or on readiness, the stage SHALL keep the retry's words and the question before them. A later retry with words SHALL replace the words and keep the question. One with none SHALL give both (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: Two retries with words

- **WHEN** the engine scenario "retry: words that no agent read are kept until other words replace them" has a retry with words whose start never begins, then a second with other words
- **THEN** the second's agent gets the second's words and none of the first's

#### Scenario: A second retry with none

- **WHEN** the same scenario makes the second retry with no words
- **THEN** its agent gets the first's words

#### Scenario: Words beside a send-back

- **WHEN** the engine scenario "fix round: the words of a send-back stand before the retry's" retries with words a fix round whose start never began, and in another run one that waits for room
- **THEN** each fresh agent's prompt holds the merge queue's words, then the retry's

### Requirement: A retry whose words can reach no agent is refused

A retry with words SHALL be refused, saying why, before it ends or changes anything, where it names the submission, or a stage whose prompt asks for no words and whose start would be a fresh one. Where the stage waits on readiness and readiness fails again, the retry SHALL be refused with the failed step's words, and its own words SHALL be kept for the next retry (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: The submission

- **WHEN** the engine scenario "retry: words for the submission are refused" retries a fix's submission on hold with words, then a base place's
- **THEN** each is refused saying that a submission runs no agent, the hold stands, and the fake merge queue logs no submit

#### Scenario: A prompt that asks for no words

- **WHEN** the engine scenario "retry: words for a stage whose prompt asks for none are refused" retries a lost stage of such a kind with words, then with none
- **THEN** the first is refused naming the stage and that its prompt takes no words, no agent opened, and the second starts it

#### Scenario: Readiness fails again

- **WHEN** the engine scenario "retry: words beside a readiness that fails again are refused and kept" retries a change's construct with words while readiness fails, then with none once it passes
- **THEN** the first is refused with the failed step and says that the words are kept, and the second's agent gets them
