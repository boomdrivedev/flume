# stage-runs Specification

## Purpose
How one stage runs: one fresh agent under an identity of its own, its
prompt filled and delivered, and its end read from its deliverable, its
agent's stop-short or a conversation's finish, and never from a quiet
terminal (I1, I2, I5; 24 to 45, 107 to 110, 118).

## Requirements

### Requirement: One fresh agent per stage

Each start of a stage SHALL start exactly one fresh agent through the
agent seam's command and the terminal seam's open, under an identity
naming its repository, place, stage and start, and with a secret of
that start's alone. No agent SHALL start while another of the place's
is live (30, 33, 41).

#### Scenario: A second start while an agent is live

- **WHEN** a settle and a retry both try to start a stage of one place at once over one fake store
- **THEN** one agent is opened, and the fake terminal's log holds one open (30, 75)

#### Scenario: Identities never shared

- **WHEN** a stage is started three times
- **THEN** each start's identity names its start number and none equals another (33)

### Requirement: The prompt is filled before it is sent

A stage's prompt SHALL be rendered from the launch, the place and any
retry's words, with every part it asks for filled and the agent seam's
one way to stop short in it (27, 28). A part with nothing to fill it
SHALL leave the stage refused, naming the part, with no agent started.
Rendering SHALL start nothing (29).

#### Scenario: A retry's words asked for and missing

- **WHEN** a stage whose prompt asks for a retry's words is reached with none
- **THEN** it stands refused naming the part and starts no agent, and a retry with words starts it with them in its prompt (S32)

#### Scenario: The prompt rendered

- **WHEN** a stage's prompt is rendered for a place
- **THEN** the text holds the brief whole as the caller wrote it and the way to stop short, and no fake records a call (5, 29)

### Requirement: Words a stage is started again with stand in its prompt

Words that a stage is started again with SHALL stand in its prompt
always: at `{{words}}` where the prompt has it, else once at its end,
before the way to stop short where that comes last, under one line that
says that they answer what the stage asked or say what to do now
(`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A prompt with no place for words

- **WHEN** the engine scenario "retry: words stand once in every fresh prompt, at its end where it has no place for them" retries with words a lost stage whose prompt has no `{{words}}`, one that ends with `{{needs}}`, one that begins with it, and one that has `{{words}}`
- **THEN** the first two agents get the words whole and once, under that line and before the way to stop short, the third gets them so at the end, and the fourth gets them at `{{words}}` alone

#### Scenario: A conversation whose prompt has no place for words

- **WHEN** the engine scenario "retry: words reach a lost talk whose prompt has no place for them, resumed or fresh" retries such a lost talk with words, its conversation carried and then not
- **THEN** each agent gets the words whole and once, before the way to stop short

### Requirement: A prompt is received or reported never begun

The core SHALL send a prompt only once its agent is waiting and not
asking, SHALL read within 60 seconds of each sending whether it was
received, and SHALL send once more where the terminal can send, and
report the stage never begun when no sending is received (37, 38).

#### Scenario: A slow start and a second sending

- **WHEN** the fake agent takes four minutes to come up, then misses the first sending
- **THEN** its start reads unknown until it waits, the prompt is sent once more, it is received, and the stage reads begun (S5, 35)

#### Scenario: A terminal that cannot send

- **WHEN** the fake terminal refuses every send and the agent never records the prompt
- **THEN** the start carries the one sending and the stage reads never begun (38)

### Requirement: A stage ends at its deliverable, read at one head

A stage that is not a conversation SHALL end only when its deliverable exists in its form, made since the stage's last ask, every fact of it read at one head of the place's branch, or when its agent stops short (24, 25, 39). A delivered stage SHALL end once its agent is quiet (40). One whose agent has yet to confirm an amendment's message SHALL first wait for the confirm, for the stage's quiet limit at most, counted from the message.

#### Scenario: Waiting on own work

- **WHEN** a code stage's agent ticks the last task, then waits twelve fake minutes on own work it started
- **THEN** the stage is neither ended nor sent back nor stuck until own work ends and the agent is quiet (S3)

#### Scenario: Tasks ticked over four commits

- **WHEN** a code stage's agent ticks two of five tasks, then all five, over four commits
- **THEN** status shows two of five, then five of five, and the stage delivers only at the head that ticks the fifth (S2, 24)

#### Scenario: Facts never paired across heads

- **WHEN** the head moves between the change's read and the newest commit's read in one settle
- **THEN** the settle takes every fact at the head that it read first and never pairs the two, and the next settle reads every fact at the new head (25)

#### Scenario: Answered, a file changed, quiet

- **WHEN** the conformance scenario "an answered code agent that changes a file and goes quiet is kept at work" has a fix's code agent commit, stop short needing an answer at that head, take the answer in its session kept open, change `lock.rs` and go quiet
- **THEN** code is not delivered and reads begun under its first start, and the stop check sends the agent back naming a commit past the head at its answer; once it commits and the fake place holds nothing uncommitted, code delivers at the new head (25, 110, 198)

#### Scenario: A report written before the answer

- **WHEN** the conformance scenario "a report written before an answer is owed again after it" has a stage that delivers `report:{{state}}/notes.md` write the report, stop short needing an answer, take the answer in its session and go quiet, writing nothing
- **THEN** the stage is not delivered and the stop check names the report since the answer; once the agent writes it again, uncommitted, the stage delivers (24, 25, 110)

#### Scenario: An amendment that the delivered stage's agent has yet to confirm

- **WHEN** the engine scenario `amendments: a delivered stage waits for its agent to confirm one` amends a place whose code agent just delivered and is quiet, and the agent then reads its inbox, commits a change and confirms
- **THEN** the agent is not ended before its confirm, the stage delivers at the new head, and the agent is ended once it is quiet again

#### Scenario: An agent that never confirms

- **WHEN** the engine scenario `amendments: a delivered stage waits no longer than its quiet limit` has that agent stay quiet and confirm nothing past the stage's quiet limit
- **THEN** the stage ends delivered; where another agent stage follows, its agent gets the amendment in its prompt, and otherwise the place waits on its caller

### Requirement: A stop-short ends the stage short

The core SHALL take a stop-short only under the identity of the place's
current stage's live agent and that start's secret, saying whether it
needs an answer or found work, SHALL end the stage short with the
agent's words whole and its kind, and SHALL start no next stage but the
fix round a found from the kind's last stage starts where that round is
before it. A stop-short after an answer taken in its session SHALL be an
end of its own, keyed apart from the one answered (41, 42, 43, 131,
198).

#### Scenario: A construct stops short

- **WHEN** a construct's agent stops short needing an answer, with its words
- **THEN** the stage ends short, no code stage starts, and status gives the words whole and that it needs an answer (S4)

#### Scenario: A stop-short with another start's secret

- **WHEN** a stop-short carries the place's identity and the secret of an earlier start
- **THEN** it is refused and the stage goes on (41)

#### Scenario: A second stop-short in one session

- **WHEN** a code agent answered in its session stops short again with other words
- **THEN** a second end of code's first start is recorded under its own key and delivered once to each recipient, the first staying delivered, and the agent is kept open for `keep_open` from the second stop-short (43, 74, 198)

### Requirement: A question stands once until it is answered

An open question of an agent SHALL stay open under its id until it is answered, its stage is finished, its place is over, or its agent asks another one (`each-wait-of-a-place-on-its-caller-is-one-question`). The end of the agent's turn, a settle, a message and a restart of flume host SHALL end no wait on it.

#### Scenario: What ends no wait

- **WHEN** the engine scenario `what_ends_no_wait` has the agent's turn end, a settle and a restart of flume host come between two askings of one question
- **THEN** the question keeps its id, and the place waits on it since the first asking

### Requirement: The same question asked again is the open one

A stop-short with the words, parts, reason and role of its agent's open question, as a person sees them, SHALL be that question. flume SHALL take the stop-short, SHALL write no end, no question and no wait for it, and SHALL keep each answer on its way to it. Once a question has its answer, the same words SHALL be a question of their own (`each-wait-of-a-place-on-its-caller-is-one-question`).

#### Scenario: The same question twice

- **WHEN** the engine scenario `the_same_question_twice` has an answered code agent ask, and ask the same again five seconds after
- **THEN** the store holds one end, one question and one wait of it, with the id and the time of the first asking, and the answer given to that id is taken

#### Scenario: The same question after a stall

- **WHEN** the engine scenario `the_same_after_a_stall` asks an open question again once its place stalled on it
- **THEN** nothing is written, and the place stays stalled since the first asking until the question is answered

#### Scenario: The same words after an answer

- **WHEN** the engine scenario `an_answer_between` has a code agent ask, get its answer, and ask the same words again
- **THEN** the second is a question of its own, and the first keeps its answer

#### Scenario: Asked again past its time

- **WHEN** the engine scenario `asked_again_past_its_time` has an agent that was let go, and that works on, ask its open question again
- **THEN** it is kept open anew, and the question keeps its key, its id and its time

### Requirement: What nobody sees makes no other question

flume SHALL compare each text of two questions in Unicode's normal form NFC, with each run of white space as one space and none at either end, and a part's options in any order. The question that stands SHALL keep its words and its order. Each other difference SHALL make another question: a word, a letter's case, a punctuation mark, an option or its id, a stake, an advice or a file, and a set against its text as plain words.

#### Scenario: What nobody sees

- **WHEN** the engine scenario `what_nobody_sees` asks an open question again with a letter in another Unicode form, and with other spaces and line breaks
- **THEN** the question stands and nothing is written, and the same with another case, mark, accent or word is another question

#### Scenario: A set with its options in another order

- **WHEN** the engine scenario `a_set_in_another_order` asks an open set again with its options turned round
- **THEN** the set stands with its own order, and one with a stake, an advice, a file or an option less is another question

#### Scenario: A set and then its text

- **WHEN** the engine scenario `a_set_and_then_its_text` asks an open set, and then its text as plain words
- **THEN** the second is a question of its own with no parts, also after a restart, and the first keeps its parts

### Requirement: Another question takes the place of the open one

Any other stop-short of an agent whose question is open SHALL be an end of its own under a key of its own, and the place SHALL wait on its answer from then (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`). It SHALL count as no answer: the answer count of a stage's end SHALL be how many answers its start took.

#### Scenario: A second question before an answer

- **WHEN** a code agent kept open stops short again with other words, nobody having answered its first question
- **THEN** the first end holds no answer, the second stands under a key of its own, and code waits on its answer since the second

#### Scenario: A log of an earlier flume

- **WHEN** the engine scenario `a_log_of_an_earlier_flume` reads a log whose ends count each replaced question as answered, and which holds the same words asked twice
- **THEN** each question keeps its key and its id, the open one takes its answer, and the next end counts the answers alone

### Requirement: An answer to a replaced question is told why

An answer to a question that another one replaced, by a command or by a member's move, SHALL be refused, saying that the agent asked another question in its place. The refusal SHALL name that one by the first line of its words, and no question by its key. It SHALL say whether that one waits for its answer or was answered already. Of several, it SHALL name the first that took an answer, or else the newest.

#### Scenario: An answer to the earlier question

- **WHEN** the engine scenario `another_question` answers the first question, by a command and by a member's move, once the agent asked another
- **THEN** each is refused with the first line of the question that took its place, the second still waits, and its end counts no answer

#### Scenario: An answer once the later question was answered

- **WHEN** the engine scenario `answered_in_its_place` answers the first question after the one in its place took its answer
- **THEN** it is refused with the first line of that one, which was answered already, also once the agent asked a further question

### Requirement: A question asked while an answer is on its way is refused

While an answer to the open question is being taken, each stop-short of its agent SHALL be refused, naming that answer. The same question, asked before its answer was recorded, SHALL be refused too once it is recorded, and SHALL be no new one (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`).

#### Scenario: A question while an answer is on its way

- **WHEN** the engine scenario `an_answer_on_its_way` has the agent ask while the answer to its open question is being handed to it
- **THEN** the same question and another one are each refused, naming the answer that is being taken, and the answer is recorded on the open question

#### Scenario: An answer read and not yet recorded

- **WHEN** the engine scenario `an_answer_read_and_not_yet_recorded` has an agent that committed read its answer, stop, and ask the same again, and the answer is recorded during that ask
- **THEN** the stop check says once that the answer is being taken, the ask is refused with the answer's giver, and the store holds one question, answered

#### Scenario: An agent quicker than the record

- **WHEN** the engine scenario `an_agent_quicker_than_the_record` has an agent commit by its answer and stop within the five seconds before flume records it, and ask the same six seconds after
- **THEN** the stop check says that the answer is being taken and not to ask again, and the store holds one question

### Requirement: Another question stalls by its own time

A place that stalled on a question SHALL take its agent's next one in its place, SHALL not be stalled then, and SHALL stall again its bound after the new question (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: A second question after the place stalled

- **WHEN** the engine scenario of `a_question_after_a_stall` has a code agent ask another question once its place stalled on its first
- **THEN** the second question is taken, the place waits on it since then and not stalled, its open wait in the drive's store names the second question, and it stalls once more five minutes after

### Requirement: The stop check

When the agent seam asks whether an agent of a stage that is not a conversation may go quiet with its deliverable missing, nothing said, no own work and no question open, the core SHALL answer with words naming the deliverable as owed since the stage's last ask, the head at it where it is an answer, each file that git tracks and that differs from the head for `commits`, and the way to stop short (110, 115).

#### Scenario: An agent that would stop with nothing made

- **WHEN** a code stage's fake agent would go quiet with no commit and nothing said
- **THEN** it is sent back with words naming commits and the way to stop short, it commits, and the stage ends at its deliverable (S24)

#### Scenario: An answered agent that would stop with a file changed

- **WHEN** the conformance scenario "an answered code agent that changes a file and goes quiet is kept at work" asks the stop check for code's agent, answered in its session, with `lock.rs` changed and no commit past the head at its answer
- **THEN** the words name a commit on the place's branch since the answer it took, the head then, and the way to stop short (110, 198)

### Requirement: Stuck, lost and working past its limit

A stage SHALL read stuck once its agent has been quiet past its limit,
30 minutes where none is declared, with nothing delivered or said; lost
once its agent stopped with nothing delivered or said; and its agent
working past its limit when it works that long with nothing delivered,
from the latest of the stage's beginning, its last answer's receipt in
its session and the place's last head move. A stuck stage SHALL end
short. The core SHALL end no agent for any of these (44, 45, 118,
198).

#### Scenario: Stuck under a program with no send-back

- **WHEN** the fake agent gives no way to send back and stays quiet past the limit with nothing delivered
- **THEN** the stage ends short naming the agent, the agent is not ended, and after a retry's words wake it in its session and it ticks the last task the stage ends at its deliverable (S17)

#### Scenario: Limits after an answer

- **WHEN** a code stage began two hours before its agent received an answer in its session, and the agent then works 20 minutes with nothing delivered under a 30-minute limit
- **THEN** it is not read working past its limit, and it is read so once it has worked 30 minutes since the answer (44, 118)

#### Scenario: Quiet after an answer

- **WHEN** a code agent answered in its session by its terminal works five minutes and then stays quiet with nothing delivered, under the watch's settles
- **THEN** it is read quiet from the first settle that reads it so, and the settle at its 30-minute limit ends code short in flume's words, its agent kept open and not ended (42, 44, 118)

### Requirement: A conversation ends on its caller's finish

A conversation SHALL have no quiet limit and no stop check, SHALL never
read stuck, and SHALL end only on its caller's finish, which ends its
agent once quiet, or, where it hibernates, ends none, and counts the
stage delivered (109, 212).

#### Scenario: An hour beside the operator

- **WHEN** a conversation's fake agent goes quiet many times over an hour, then its caller finishes it
- **THEN** it is never sent back nor reported stuck, and the finish ends the quiet agent and the stage reads delivered (S23)

### Requirement: The guard's refusals reach status

Each act the agent seam's guard reports refused SHALL appear in status
for its place, and the stage SHALL go on (108, 116).

#### Scenario: An agent tries to submit

- **WHEN** the fake agent's guard reports a refused submission
- **THEN** status reports the refusal, the fake merge queue records no submission, and the stage goes on (S25)

### Requirement: A start is starting until its agent says it started

The core SHALL hold a start starting until the agent seam's `started`
reads yes, send no prompt meanwhile, and give the terminal's screen with
it in status; it SHALL read the start never begun at once when its
agent stops with no started word, at the stage's limit while it stays
starting, or on its caller's stop or retry (35, 37, 44, 135, 136;
record 0016).

#### Scenario: The trust question, then the started word

- **WHEN** a code stage's agent shows the folder-trust question, flume answers it, and the agent's started word comes
- **THEN** only then is the prompt sent, and the stage begins once it is received (S39)

#### Scenario: A question the terminal reads and flume does not answer

- **WHEN** a starting stage's terminal reads on its agent's screen a question flume does not answer, whatever state it reads the agent in
- **THEN** the settle holds the start at it, the place waits on a person with the question's words and since when, the start is never begun at no limit, and it goes on once a person answered it and its agent says it started (35, 44, 130)

#### Scenario: Held at a dialog a terminal cannot name

- **WHEN** a code stage's agent stops at a dialog under a terminal whose open cannot read a start held, and nobody answers it
- **THEN** no prompt is sent, status gives the start starting with the dialog's lines, and at the stage's limit it is reported never begun with the screen (35, 44)

### Requirement: A start the terminal reads held or never come up

The core SHALL read a start never begun at once when the terminal's
open answers it held at a question its program asks before it starts,
or its program not come up, delivered with the screen the open gave,
and SHALL send it no prompt (35, 43, 94; record 0018).

#### Scenario: Held at the bypass warning

- **WHEN** a code stage's agent stops at the warning about bypassing permissions, and the terminal's open answers the start held with the warning's lines
- **THEN** no prompt is sent, and the start is reported never begun at once with those lines (S40)

#### Scenario: A program that never comes up

- **WHEN** the terminal's open answers that the stage's program did not come up within its bound
- **THEN** no prompt is sent, and the start is reported never begun at once with the screen the open gave (S45)

### Requirement: The terminal's clues follow each stage

The core SHALL call the terminal's `show` at each settle that changes
the place's current stage's state, the short form of its line, or the
count of the places of its repository on its base, with the stage, its
state, that short form, read from the facts the settle read, and that
count of places running, asking, waiting on their caller and stalled;
a show that fails SHALL be logged on the host and fail nothing, and
nothing the core decides SHALL read a clue back (139; record 0018).

#### Scenario: Titles follow a stage

- **WHEN** a code stage's agent starts, waits, works and asks, a settle between each
- **THEN** show is called once at each, its state starting, waiting, working and asking, and a show that fails is logged while the settle goes on (S49)

#### Scenario: The line alone changes

- **WHEN** a change place's code stage keeps working while the change at its head goes from 2 tasks ticked of 5 to 3, a settle running at each
- **THEN** show is called once more, with the line's short form ending `tasks 3/5 · working`, and not again at a settle that changes nothing (139)

### Requirement: The count of a base that the clues show is in no event

The core SHALL keep the count that a place's clues last showed in its
process's memory and record it in no event, since it moves with other
places. So the first settle of a place after the process starts again
SHALL call `show` once more.

#### Scenario: Places launched beside one

- **WHEN** the test `a_place_is_given_as_much_among_3_places_as_among_30` settles one place at the launch of each other place on its base
- **THEN** its records are as many among 30 places as among 3

### Requirement: The terminal tidies with the place

The core SHALL call the terminal's `tidy` when a place goes, landed or
dropped, and give what the terminal closed and kept in the tidy's
answer; status SHALL name each thing the terminal keeps for what it did
not make, with what holds it (56, 137, 138; record 0018).

#### Scenario: The last place on a base

- **WHEN** the last place on a repository's base is done and tidied
- **THEN** the terminal closes its tab, then the base's workspace (S47)

#### Scenario: A person's pane

- **WHEN** a person's pane stands in a base's workspace the terminal made and the last place on that base is dropped
- **THEN** the place's tab is closed, the workspace kept, and status's host part names it with the person's pane (S48)

### Requirement: An agent with no started word is no agent of the stage's

The core SHALL take an agent the terminal brought back with no started
word for its start as no agent of the stage's, read the stage lost, and
end that agent once it is quiet (31, 77; record 0016).

#### Scenario: herdr resumes the agent bare

- **WHEN** herdr's server restarts and resumes a working code stage's session with no started word for its start
- **THEN** the stage is read lost, delivered with the agent's last words and the commits since the start, and the agent is ended once quiet (S41)

### Requirement: An end carries what was read

The core SHALL deliver a stuck, lost or never-begun end, and the end
of a stage it ended short for its quiet agent, with the agent's last
words, the commits on the place's branch since the start and, for
never begun, the terminal's screen (43, 44; record 0016).

#### Scenario: A stuck stage's notice

- **WHEN** a code stage's agent stays quiet past its limit after two commits, its last message asking nothing
- **THEN** the stage's end carries that message and both commits

### Requirement: A good end closes with the agent's last words

The `StageEnded` of a stage that delivered or finished, a repetition's among them, SHALL hold in `closing_message` the last words of its agent as the agent's own record holds them, cleaned and cut as "Outside words are cleaned before they are decided on" says. The end of a stage that its caller finished as one that owes nothing SHALL hold there, in their place, the words that say so, which the place's state holds too.

#### Scenario: Last words at a good end

- **WHEN** the unit test `a_good_end_closes_with_the_agents_last_words` ends a stage delivered, finished and as a repetition, its agent's last words `1 sentence is left: it names no place`
- **THEN** each event's `closing_message` holds those words whole

#### Scenario: Last words over the most

- **WHEN** the unit test `a_good_ends_long_last_words_are_cut_and_say_so` ends a stage delivered whose agent's last words are 8001 characters
- **THEN** `closing_message` holds at most 8000 characters, says that some are left out, and names the file of the whole

### Requirement: A good end's last words go into its event alone

The last words that a good end closes with SHALL go into no notice, inbox or status of that end (`each-event-of-a-place-holds-its-own-facts`).

#### Scenario: The place read back

- **WHEN** the unit test `a_good_end_closes_with_the_agents_last_words` reads the place back from its events
- **THEN** its stage's end holds none of the words

### Requirement: A good end with no last words says none

The `closing_message` of a good end SHALL be null where the agent said nothing, or where its profile reads last words from its terminal, whose bytes no event carries.

#### Scenario: No last words

- **WHEN** the unit test `a_good_end_with_no_last_words_leaves_them_empty` ends a stage delivered whose agent said nothing, and one whose agent's last words are read from its terminal
- **THEN** each event's `closing_message` is null

### Requirement: An asking agent is kept open for its answer

Where the terminal of its start hands a running agent words, the core
SHALL keep the agent of a stage ended short needing an answer live and
kept open for that answer until the stop-short's time plus its
settings' `keep_open`, one hour where no layer gives one, and SHALL
record that time on the stage's end; where the terminal does not, the
core SHALL keep no agent open (32, 42, 53, 95, 198).

#### Scenario: An hour by default

- **WHEN** a code agent stops short needing an answer at a time t, on a terminal that hands a running agent words, with no layer giving `keep_open`
- **THEN** its agent stays live, and its end records it kept open until t plus one hour (198)

#### Scenario: A host's time for a stream

- **WHEN** the host gives `[agents.streams.work] keep_open = "10m"`, and a code agent of a place in the stream `work` stops short needing an answer
- **THEN** its agent is kept open until ten minutes after the stop-short (32, 198, S104)

#### Scenario: Kept open for no time

- **WHEN** the launch gives `--agent keep_open=0`, and code's agent stops short needing an answer and goes quiet
- **THEN** the settle its going quiet runs lets it go by its time and ends it, and code waits on its answer (198)

#### Scenario: Not kept open under a terminal that hands no words

- **WHEN** the fake terminal hands no words to a running agent, and a code agent stops short needing an answer
- **THEN** its end holds no time kept open, and its agent is left as a stop-short leaves it under that terminal today (198, C.5)

#### Scenario: Found work from a stage before the last

- **WHEN** a construct agent stops short having found work, construct not the kind's last stage
- **THEN** its agent is kept open for an answer, as for a question (131, 198)

### Requirement: Each prompt that a person types starts the time anew

A prompt that a person types to an agent kept open SHALL start the time that it is kept open anew, `keep_open` long. A letting go for the time that passed, its agent not yet ended, SHALL stand no more then (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`).

#### Scenario: A person who types past the hour

- **WHEN** the conformance scenario of `typing_past_the_hour` types a prompt to a code agent kept open each 59 minutes, three times, and then none
- **THEN** each settle keeps the agent open, and one an hour after the last prompt ends it

### Requirement: An agent that made something while its question is open is sent back once

The stop check SHALL send back, once for each question, an agent that committed, or proposed a version, since it asked and has no answer recorded, with words to record the answer, naming the question's key and each prompt typed since, or to ask again. While an answer is being taken, it SHALL say that instead, once, with words to ask nothing. Otherwise it SHALL let the stop of an agent whose question is open through (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: A commit while the question is open

- **WHEN** the conformance scenario of `a_commit_while_it_is_open` has the agent commit after a prompt with nothing recorded, and go quiet twice
- **THEN** the first stop is blocked with both keys, and the second goes through

### Requirement: An agent let go is ended

The core SHALL read an agent kept open let go at a settle once its time
has passed, it is read stopped or its session ended, or its account is
spent, recording when and why; SHALL then end the agent once it is
quiet, never forced, freeing its room and its account; and the stage
SHALL keep waiting on its answer under the same move and since, a later
answer being a retry with a fresh agent, or, for one hibernated, a
resume of its session (31, 42, 70, 96, 130, 134, 146, 198, 212, 213).

#### Scenario: The time passing

- **WHEN** an hour passes on the fake clock after a code agent stopped short needing an answer, the agent quiet, with another place's stage waiting for room on a host at its bound, and a settle runs
- **THEN** the agent reads let go by its time and is ended through the terminal, code still reads ended short waiting on its answer since the stop-short, and the other place's stage starts (70, 130, 198, S104)

#### Scenario: Not quiet once its time has passed

- **WHEN** the asking agent works on once its time has passed
- **THEN** it reads let go, and it is not ended until a settle reads it quiet (31, 198)

#### Scenario: The agent dying within its time

- **WHEN** the asking agent's pane is gone within its hour
- **THEN** the next settle records it let go, ended, and the stage waits on its answer with no agent (96, 198, S105)

#### Scenario: The account spent within its time

- **WHEN** another agent of the asking agent's account reaches the account's usage limit within the hour
- **THEN** the next settle records the agent let go by its account spent, and ends it once it is quiet (146, 198, S105)

#### Scenario: Past its pool's threshold within its time

- **WHEN** the asking agent's account passes its pool's threshold within the hour, and is not spent
- **THEN** the agent stays kept open (185, 198)

#### Scenario: A late answer

- **WHEN** a code agent was let go by its time and ended, and its caller retries code with "notes.md"
- **THEN** code's second start is a fresh agent whose prompt carries the question, then the answer (42, 49, S104)

#### Scenario: Two settles at once

- **WHEN** two settles read an agent let go at once
- **THEN** it is recorded let go once, and its agent is closed once (74, 75)

#### Scenario: Hibernated at its time, not quiet

- **WHEN** a code agent of a stage that hibernates works on once its keep-open time has passed
- **THEN** its close reads hibernated, and it is ended, and its hibernation recorded, only once a settle reads it quiet (31, 198, 212)

### Requirement: A conversation's asking agent lost is carried at its answer

The core SHALL read an agent kept open let go `agent_ended` where the
agent in its pane is not its start's, as a restart leaves one brought
back bare, leaving that agent in a conversation's pane and ending it
once quiet elsewhere, and `stopped` where a caller's stop ended it; and
a retry with words of a conversation's stage so let go `agent_ended`
SHALL carry its conversation as a retry of one reported lost does, the
question and the answer its words (45, 49, 51, 77, 179, 198, 207).

#### Scenario: Brought back bare in a conversation's pane

- **WHEN** a research talk's agent, kept open for its answer, is brought back bare in its pane by the terminal after a restart, and a settle runs
- **THEN** it reads let go, `agent_ended`, the agent left in its pane, sent nothing and not ended, and talk still waits on its answer (77, 198; core.10)

#### Scenario: Brought back bare in another stage

- **WHEN** a code agent kept open for its answer is brought back bare in its pane after a restart, quiet, and a settle runs
- **THEN** it reads let go, `agent_ended`, and the bare agent is ended (77, 198, S116)

#### Scenario: The answer carries the conversation

- **WHEN** the caller retries that talk with "notes.md" while the bare agent runs its conversation, and the bare agent then ends
- **THEN** talk waits while the bare agent runs, status naming its process, and the next settle after it ends starts talk resuming the session on the account its lost start ran under, its prompt flume's words then the question and the answer (49, 179, 198, 207)

#### Scenario: Stopped by its caller

- **WHEN** a caller stops a talk's agent kept open, and then retries talk with "notes.md"
- **THEN** the next settle reads it let go, `stopped`, and the retry starts a fresh agent carrying no conversation, its prompt carrying the question and the answer (49, 51, 198)

### Requirement: A fresh start carries what its stage was told

A fresh start the core makes on its own of a stage, after a spent
account its program carries no conversation from or after a start
begun without its settings, SHALL carry the words the stage was sent
back with, then flume's own words, then the other words its earlier
start was given and each answer that start took in its session, in
order (42, 146, 161).

#### Scenario: Spent after an answer

- **WHEN** a code agent answered "notes.md" in its session then stops at its account's usage limit, its program carrying no conversation
- **THEN** code's fresh start on the pool's next account carries flume's words, then the question and the answer (42, 146)

#### Scenario: Unsettled after a retry

- **WHEN** code's second start, its words a question and its answer, begins without the settings it recorded
- **THEN** the fresh start after it carries flume's words, then the question and the answer (42, 161)

### Requirement: The way to stop short lists the roles an agent may address

The way to stop short in a stage's prompt SHALL list, with its
source's `answers` words, every address the host's sources declare with
`answers`, but a role's run's own: the place's own stream's first, by
the role alone, then every other stream's, by the whole address. It
SHALL be read at each start, and placed after every part the stage's
repetitions share (28, 41, 132, 193; core.31).

#### Scenario: A place of the stream's work

- **WHEN** a place in the stream `east` names `east/planner`, a source declares runs for `east/planner`, `east/design`, `east/ops` and `west/ops`, each with its `answers`, and a stage's prompt is rendered
- **THEN** the way to stop short names `design`, `ops` and `planner` first, each with its source's words, then `west/ops` with its words, after the rest of the prompt

#### Scenario: A role's own run

- **WHEN** a stage of the run of `east/ops` is rendered under the same sources
- **THEN** the way to stop short names `design` and `planner`, then `west/ops`, and not `ops`

#### Scenario: No roles

- **WHEN** a place's recipient is a pane and no source declares a role with `answers`
- **THEN** the way to stop short names no role

### Requirement: The way to stop short is the agent's one way to ask

The way to stop short in every stage's prompt SHALL say that a
stop-short is the agent's one way to ask for what its stage needs, and
that the agent writes no card and no message to a person, since
whoever answers the question decides whether it is a person's (28, 41,
69, 72).

#### Scenario: A change's construct

- **WHEN** a construct's prompt is rendered, with roles listed or none
- **THEN** its way to stop short says the agent asks by it alone, and writes no card and no message to a person

### Requirement: A stop-short may ask a set of questions

A stop-short that needs an answer SHALL take its question as a set of
parts. Its words SHALL be the set as one text, and its
`v10.QuestionAsked` SHALL hold the set beside them. A set that the form
refuses, that nobody could answer, or that holds a path of the computer
or a secret SHALL be refused, naming what to mend, and the stage goes on
(`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: A set asked

- **WHEN** a fix's code agent stops short asking a set of two parts over the fakes, and flume host starts again
- **THEN** the stop-short's words are the set as one text, and the store's question and the place's end hold the set

#### Scenario: A set to mend

- **WHEN** the agent asks a set with no questions, one whose `only_if` names no option, and one whose option's detail holds a path of the computer, and then a mended one
- **THEN** each of the three is refused naming the place in it, the path itself left out, the stage goes on, and the fourth is asked

### Requirement: What nobody could answer

Flume SHALL refuse a set with ids on only some parts, two parts or two
options of one id, an `answer` or a `takes` that it does not know, a field that the part's `answer` does not take, a part
to pick from with no options, or limits that nothing fits. It SHALL refuse
an `only_if` that names no option of another part or waits on itself, and
an advice that names no option.

#### Scenario: A word that flume does not know

- **WHEN** the test `a_word_that_flume_does_not_know_is_refused_and_named` reads a set whose `answer` is `sigle`, and one whose `takes` is `phone`
- **THEN** each is refused, naming the word and those that flume knows

#### Scenario: Each fault

- **WHEN** the test `a_set_that_nobody_could_answer_says_what_to_mend` reads a set with each of these faults, and one with two of them
- **THEN** each is refused naming the part and the fault, and the last names both

### Requirement: A stop-short may name the role it is for

A stop-short SHALL take an optional role or address, `flume needs
[--found] --to <role or address> "<words>"`, among those the stage's
prompt listed: a role alone names that role of the stream its agent
opened in, and an address names a role of any stream. Its end SHALL be
delivered to that address alone and not to the place's recipients, and
status SHALL give the whole address it named. A name outside the list
SHALL be refused, naming the list, and the stage SHALL go on (41, 43,
56, 132).

#### Scenario: A question for its own stream's ops

- **WHEN** a construct of a place in `east`, whose recipient is `east/operator`, stops short naming `ops`, and no run of `east/ops` stands
- **THEN** the stage ends short, the end stands pending for `east/ops` alone, the settle wakes `east/ops`, and `east/operator` is woken for none of it (S93)

#### Scenario: A question for another stream's role

- **WHEN** a construct of a place in `east` stops short naming `west/ops`, which its list gave
- **THEN** the end stands pending for `west/ops` alone, and the settle wakes `west/ops`, whose run runs in `west`

#### Scenario: A name outside the list

- **WHEN** an agent stops short naming `south/ops` or `reviewer`, neither in its list
- **THEN** the stop-short is refused naming the roles and addresses it may name, and the stage goes on

#### Scenario: No address named

- **WHEN** an agent stops short naming none
- **THEN** the end goes to the place's recipients, as before

#### Scenario: A role named after a move

- **WHEN** the engine scenario `a_moved_agents_stop_short_names_its_own_streams_role` has a construct of a place in `east`, whose prompt listed `east/ops`, moved to `west` by a live control while it runs, and the agent stops short naming `ops`
- **THEN** the stage ends short, and the end stands pending for `east/ops` alone (S93)

### Requirement: A hibernating stage is never stuck, lost or past its limit

While a stage hibernates, no settle SHALL read it stuck, lost or its
agent working past its limit, nor read any agent of it, and a
hibernating stage SHALL hold no room and no account (44, 45, 70, 118,
145, 212).

#### Scenario: A hibernating conversation over a day

- **WHEN** talk hibernates, its pane gone through the fake terminal, and settles run over a day
- **THEN** talk reads `hibernating` at each, never lost or stuck, and the fake terminal is asked nothing of its agent (45, 212)

#### Scenario: A hibernating code stage

- **WHEN** a caller hibernates a place whose code stage of a kind that hibernates it runs, then settles run past code's quiet limit
- **THEN** code reads `hibernating` at each, never stuck, and another place's stage waiting for room on a host at its bound starts (44, 70, 212)

### Requirement: A stage counts from the first of its starts since it last delivered

A stage SHALL have started, for its deliverable, at the first of its starts since it last delivered: any start of a stage that has not delivered since SHALL count what an earlier start of the stage made, so an agent that finds its work already committed ends it delivered with no commit of its own (25, 49, 146). Each delivery, an agent's and a command's alike, SHALL let go of the stage's count. A fix round or a retry that goes back to a stage before it SHALL leave its count as it stands (25, 49).

#### Scenario: An answered stop-short delivers what its start committed

- **WHEN** a fix place's code agent commits its fix, then stops short needing an answer, and the caller retries code with the answer
- **THEN** the fresh agent, making no commit, goes quiet and code delivers at the head the first start's commit reached, and the place is submitted (25, 49, S131)

#### Scenario: The start after a spent account counts the spent agent's commit

- **WHEN** a fix place's code agent commits, then stops at its account's usage limit, and the stage's next start, on another account, makes no commit and goes quiet
- **THEN** code delivers at the head the spent agent's commit reached (25, 146)

#### Scenario: A report written by an earlier start

- **WHEN** a stage that delivers a report has its agent write the report and then stop short needing an answer, and the retry's agent leaves the report as it stands and goes quiet
- **THEN** the stage delivers with that report (24, 25, 49)

#### Scenario: A going-back past a stage leaves its count

- **WHEN** a change place's code agent ticks every task and commits, then stops short needing an answer, and the caller retries construct, whose agent commits a change to the design, every task left ticked, and delivers
- **THEN** code's next agent, making no commit, goes quiet and code delivers, since code has not delivered since its first start (25, 49)

#### Scenario: A command's delivery lets go of its stage's count

- **WHEN** a command stage delivers, and a later start of the stage runs its command again
- **THEN** the later start counts only what is made after it, as after an agent's delivery

### Requirement: A receipt is recorded only while its start runs

A settle SHALL record a prompt's receipt, or the agent's word that it
started, only while the start is live and its stage still starts. Thus
a settle never writes the stage begun over an end that another settle
recorded after the first settle read the stage (35, 38, 75).

#### Scenario: A receipt read before another settle ended the start

- **WHEN** a settle reads code's prompt received, and another settle ends code lost before the first settle writes
- **THEN** the first settle writes no receipt, and code stays lost with its start not live (35, 38, 75)

### Requirement: A stop-short records its prompt's receipt

Where no settle recorded a start's prompt received, the core SHALL read the receipt from the agent when it takes the agent's stop-short. It SHALL record the receipt with the end. The terminal then hands the answer that the agent waits for, once it waits, as a prompt is sent (38, 42, 53).

#### Scenario: A stop-short before any settle read the prompt received

- **WHEN** a code agent takes its prompt and stops short before any settle reads the receipt, and a retry answers `notes.md`
- **THEN** the stop-short records the receipt, the fake terminal hands the answer to the agent kept open, and code reads begun under its first start (S4, 38, 42)

### Requirement: A stuck stage ends short in flume's words

The settle that reads a stage stuck SHALL end it short, needing an
answer, in flume's own words: that flume ended it, the agent, the time
it was quiet, and `flume retry <place>`, the one command that clears
it, naming the stage with `--stage` in a statechart place. Its end SHALL
record `idle_since`, flume's first reading of the agent quiet. The core
SHALL end no agent for it, and SHALL keep the agent open for the answer
as for an agent's own stop-short (41, 42, 44, 198).

#### Scenario: The retry clears it

- **WHEN** a code stage ended short for its quiet agent, and the caller runs the retry its words name
- **THEN** the quiet agent is ended, and code starts again with a fresh agent (44, 49)

#### Scenario: A working agent is never ended short

- **WHEN** a code agent works an hour with nothing delivered under a 30-minute limit
- **THEN** it is read working past its limit, its stage stays begun, and no agent is ended (44, 118)

### Requirement: A stuck stage's end is its one notice

The end short of a stuck stage SHALL be the one end of that quiet spell, delivered once to each of the place's recipients. Its message, as the inbox gives it, SHALL add `clear:` and the command that clears it. No stuck end SHALL be recorded beside it (43, 44).

#### Scenario: An idle agent's stage ends short with one notice

- **WHEN** a fix's code agent, with no way to send back, stays quiet past the 30-minute limit with nothing delivered, and the place is settled again and again, `ops`'s inbox reading what its notice names
- **THEN** code ends short with flume's words naming the agent and `flume retry fix--one`, `ops` gets one notice that code ended short, its inbox gives the end with `clear: flume retry fix--one`, the agent is not ended, and the place waits on that stop-short (41, 43, 44)

### Requirement: A sending the terminal answers counts from its answer

Where the agent's profile builds received, the core SHALL hold a sending at the time the terminal answered that it took the prompt, and SHALL read its receipt within 60 seconds of then. A sending the terminal refused SHALL read the stage never begun at once. A sending by the send that watches its turn SHALL keep the time it was made (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt herdr takes late

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_reads_not_ready_once_begins_from_its_taking` settles a fix's code stage through the core with the herdr profile handing its prompt off to herdr's recorded answers, which answer the first `agent prompt` `agent_not_ready` while 90 seconds pass on the host's clock and take the second
- **THEN** code begins on one sending, held at the time herdr took it, 90 seconds after it was made

#### Scenario: A prompt herdr refuses

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_refuses_is_never_begun` settles the same stage with herdr's recorded answers refusing `agent prompt` with `agent_pane_busy`
- **THEN** code is never begun at once, its one failure naming herdr's refusal in herdr's words

### Requirement: A sending its terminal leaves unanswered waits for its receipt

Where the agent's profile builds received, a sending the terminal gave no answer within its bound once handed the prompt SHALL be held at the time the core stopped waiting on it, and its receipt read within 60 seconds of then, before the prompt is sent again or the stage read never begun; the core SHALL record no failure and no end for it (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A prompt herdr answers past its bound

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_answers_late_begins_on_its_receipt` settles a fix's code stage through the core with the herdr profile handing its prompt off to herdr's recorded answers, which give `agent prompt` no answer within its bound 47 seconds after the sending was made, and the agent records the prompt 20 seconds after that
- **THEN** code begins on one sending, held at the late answer, its receipt read 67 seconds after the sending was made, with no never-begun end recorded or delivered and no failure

### Requirement: An agent flume cannot read is said so

Each settle that reads a begun stage's agent neither quiet nor working, asking or waiting on its own work, a part of it unread, SHALL keep on its start since when it first read it so, and flume's log SHALL say so once. It SHALL go at any other reading and at an answer handed to its session. Such an agent SHALL NOT be read quiet, stuck or working past its limit (31, 44).

#### Scenario: An agent flume cannot read

- **WHEN** a code agent's state cannot be read for an hour with nothing delivered, and then it is read waiting
- **THEN** its stage is neither stuck nor past its limit and status names its state unread; once read waiting, its quiet counts from then and it ends short at its limit (31, 44, 118)

### Requirement: An agent unread past its working limit is reported

A settle that reads a live start's agent neither quiet nor working, asking or waiting on its own work, a part of it unread, at or past its stage's working limit SHALL record an end of the place for that start, keyed `unread/<stage>/<start>`, naming since when the agent was read unread and what flume could not read of it, and delivered to each of the place's recipients as every end is. Such an agent SHALL NOT be read stuck or ended (31, 43, 44, 118).

#### Scenario: An agent unread past its limit

- **WHEN** a fix's code agent, launched for `ops`, has a state the terminal cannot read from its beginning, with nothing delivered, and the place is settled again and again for an hour, `ops`'s inbox reading what its notice names
- **THEN** `ops` gets no notice short of the 30-minute limit and one past it naming `code agent unread past its limit`, and its inbox gives the end with `the agent's state` and `unread/code/1`; code stays begun and no agent is ended (31, 43, 44, 118)

### Requirement: An unread report goes once per start

A start SHALL record one unread report at most, however many settles read its agent unread past its limit. A start whose agent a reading cleared before its limit SHALL record none (43, 44).

#### Scenario: Settled again and again

- **WHEN** the agent unread past its limit is settled every five minutes for the rest of the hour, `ops`'s inbox having read the report
- **THEN** `ops` gets no second notice and the place holds one unread report (43)

#### Scenario: An agent read before its limit

- **WHEN** the same agent is unread for 20 minutes and then read waiting, and the place is settled again and again until 45 minutes from its beginning
- **THEN** `ops` gets no notice and the place records no end (31, 43, 44)

### Requirement: A prompt's checks are its merge queue's

A prompt's `{{checks}}` SHALL fill with the checks the place's bound
merge queue gives for the place. Where the repository binds no merge
queue, or the place has no branch, nothing SHALL fill it, and a stage
that asks for it SHALL stand refused naming `checks` with no agent
started. Filling it SHALL run nothing
(`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`,
`a-prompt-is-filled-whole-and-never-sent-with-a-blank`).

#### Scenario: Checks filled from the fake merge queue

- **WHEN** a stage whose prompt asks for `{{checks}}` starts in a place on `main` whose repository binds the fake merge queue
- **THEN** its agent's prompt holds `queue-checks main` where the prompt asked for it, and the fake merge queue's log holds no call for it

#### Scenario: No merge queue bound

- **WHEN** a stage whose prompt asks for `{{checks}}` is reached in a place whose repository binds no merge queue
- **THEN** it stands refused naming `checks`, and no agent is started

### Requirement: A start the terminal refuses ends with the refusal

The core SHALL read a start never begun at once when the terminal refuses its open, and SHALL send it no prompt. In the same write, it SHALL write the terminal's words, as the place's failures give them, as the stage's end. Status SHALL give them as the stage's end, and the never-begun end delivered to the place's recipients SHALL carry them.

#### Scenario: A start the terminal refuses

- **WHEN** the conformance scenario "a start the terminal refuses is never begun at once, its end the terminal's words" launches a fix while the fake terminal refuses every open with its words
- **THEN** the code stage is never begun at once, no prompt is sent, and status gives the stage's end with the terminal's words

### Requirement: A settle keeps since when an agent waits on its own work

A settle that reads a live start's agent waiting, asking no one, with its own work running SHALL keep on its start since when it first read it so, and SHALL clear it at any other reading. Such an agent SHALL NOT be read quiet, stuck or ended (`the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: Own work that ends before the limit

- **WHEN** a fix's code agent works 40 minutes, then waits on its own work for 20 minutes, and then its own work ends with nothing delivered
- **THEN** `ops` gets no notice of its own work and the place records no own-work end

### Requirement: An agent waiting on its own work past its limit is reported

A settle that reads an agent waiting on its own work at or past its stage's working limit SHALL record an end of the place for that start, keyed `own-work/<stage>/<start>`, naming each task by its id alone. The limit SHALL count from the latest of that first reading, the stage's beginning, its last answer and the head's last move. No conversation's agent SHALL be reported so (`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`).

#### Scenario: An agent waiting on its own work past its limit

- **WHEN** a fix's code agent, launched for `ops`, delivers its commits and is read waiting with its own work running, the task `b1` described `run the suite`, and the place is settled again and again for an hour, `ops`'s inbox reading what its notice names
- **THEN** `ops` gets no notice short of the 30-minute limit and one past it naming `code agent waiting on its own work past its limit`, and its inbox gives the end with `the task b1` and `own-work/code/1`, and nothing of `run the suite`, the agent's own words, which stay in the start's folder on its computer and which `flume status` reads there; code stays begun and no agent is ended

### Requirement: The words of an agent's own work stay on its computer

What an agent said that each task of its own work is SHALL stand in the start's folder on its computer, where `flume status` reads it, and in no event.

#### Scenario: A task's words in no event

- **WHEN** the agent of the scenario "An agent waiting on its own work past its limit" is reported, its task `b1` described `run the suite`
- **THEN** the end names `b1` and holds nothing of `run the suite`, which `flume status` gives

### Requirement: An own-work report goes once per start

A start SHALL record one own-work report at most, however many settles read its agent waiting on its own work past its limit (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: Settled again and again on its own work

- **WHEN** the agent waiting on its own work past its limit is settled every five minutes for the rest of the hour, `ops`'s inbox having read the report
- **THEN** `ops` gets no second notice and the place holds one own-work report

### Requirement: A stage that waits for room counts from its entry

Where the first start of a stage since it last delivered waits for room, the stage SHALL have started, for its deliverable, when it came to wait: its count SHALL hold the branch's head, the time and the lines of `made.jsonl` then, and the start made later SHALL carry it. A start made at once SHALL count from itself (25, 70).

#### Scenario: What lands while a session waits for room is its own

- **WHEN** the conformance scenario "a session entered while the host has no room counts what the place commits while it waits" enters build again on a host with no room, a commit lands on the place's branch while build's session waits, and then the host has room and the session's agent makes no commit and goes quiet
- **THEN** the session delivers on the commit made while it waited, and where nothing was committed since it came to wait, it does not deliver on a commit made before (25, 70)

### Requirement: A place of a simple kind runs one stage at a time

A place of a simple kind SHALL have at most one stage run working, starting or waiting for room at a time, a run that waits for room counting as that run. A start beside it SHALL be refused, the refusal naming that run's stage, run number and state, and a wait for room that is not that run SHALL end (30, 70).

#### Scenario: A second wait beside the place's run

- **WHEN** the conformance scenario "a place left with a second stage waiting for room beside its current one" frees the host's room for a place of the stages `a` then `b`, `a` its current stage and both waiting for room
- **THEN** one agent opens, `a`'s, and `b` reads not reached with no wait, its start refused and its words gone (30, 70)

### Requirement: An answer moves its start's last ask

A start's last ask SHALL be the newest answer it took, else its stage's count. An answer handed to the agent kept open, or that resumes a hibernated stage, SHALL write its ask, the branch's head, the time and the lines of `made.jsonl`, on its take before a word is typed, and the write that records it SHALL move the start's last ask there. A retry's start SHALL carry no ask, and a resume its start's (25, 49, 198).

#### Scenario: An answer taken in the session

- **WHEN** the conformance scenario "an answer taken in its session moves the start's last ask" has a fix's code agent commit, stop short needing an answer, and take a retry's answer in its session while kept open
- **THEN** code's first start's last ask holds the head of the agent's commit, the time the answer was claimed and the lines of `made.jsonl` then (25, 198)

#### Scenario: A commit made before the answer is recorded

- **WHEN** the conformance scenario "a commit made once the agent took its answer counts though its take's command ended" has a construct agent kept open receive an answer's words, its take's command end, and the agent commit its change, planning complete, before the next settle records the answer from the take
- **THEN** that settle records the answer, the start's last ask holds the head before the commit, and construct delivers at the commit once its agent is quiet (25, 198)

#### Scenario: An answer that resumes a hibernated stage

- **WHEN** the conformance scenario "an answer that resumes a hibernated code counts from the answer" has a code stage that hibernates commit, stop short needing an answer, hibernate at its time kept open, and resume on an answer, and the resumed agent makes no commit and goes quiet
- **THEN** code is not delivered, the resumed start's last ask is the answer's, and the stop check names a commit past the head at the answer (25, 110, 198)

#### Scenario: An answer given as a retry once its agent was let go

- **WHEN** the conformance scenario "end: an answered stop-short delivers what its start committed, and the place is submitted (S131)" retries a fix's code with the answer after its asking agent was let go
- **THEN** the retry's start holds no ask, and its fresh agent, making no commit, delivers code at the first start's commit (25, 49, S131)

### Requirement: A commits deliverable counts only on a tree that matches its head

A `commits` deliverable SHALL count only where the place's tree, read through its place seam in flume's own process, stands at the head its facts were read at and no file that git tracks differs from that head, staged or not. An untracked file SHALL hold nothing. A place read gone, unread or at another head SHALL NOT count. No other form SHALL read the tree (25, 110).

#### Scenario: A tracked file left changed

- **WHEN** the conformance scenario "a commits deliverable counts only once no tracked file differs from the head" has a fix's code agent commit, leave `lock.rs` changed and go quiet
- **THEN** code is not delivered and the stop check names `lock.rs`; once the fake place holds nothing uncommitted, code delivers at the commit's head (25, 110)

#### Scenario: An untracked file

- **WHEN** the same scenario has the agent commit and leave `notes.txt` untracked
- **THEN** code delivers at the commit's head (25)

#### Scenario: A change written with a tracked file changed

- **WHEN** the conformance scenario "a change written counts with a tracked file changed" has a construct agent commit the change, its planning complete, and leave `README.md` changed
- **THEN** construct delivers, since only `commits` reads the tree (24, 25)

### Requirement: An agent that outlives its start past its limit is said once

Where the agent of a start closed never begun has stayed not quiet, or unread, for its stage's working limit since a settle first read it so, that settle SHALL record one end of the place for the start, keyed `outlives/<stage>/<start>`, owed to each of the place's recipients, and none after it. The agent SHALL NOT be ended (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A late agent that never goes quiet

- **WHEN** the engine scenario `late opens: a late agent that never goes quiet is said once and not ended` launches a fix for `ops` whose open goes unanswered and whose agent comes up late and works, and settles the place every five minutes for an hour, `ops`'s inbox reading what its notice names
- **THEN** `ops` gets no notice of it short of the 30-minute limit and one past it, and its inbox gives the end, naming the agent, that it holds room and `outlives/code/1`; the place holds one such end, and the terminal's log holds no close

#### Scenario: A terminal that never answers

- **WHEN** the engine scenario `late opens: a terminal that never answers is said once` runs the same fix while the fake terminal never answers for the start
- **THEN** `ops` gets one notice past the limit and no second once its inbox read it, and the end the inbox gives says that the terminal has not answered whether the agent runs and that there is nothing to run, and names no command that ends it; a forced stop is refused, and the start still holds its room

#### Scenario: An agent that goes quiet before its limit

- **WHEN** the engine scenario `late opens: an agent that starts late is counted and stopped once quiet` runs
- **THEN** `ops` gets no `outlives` end

### Requirement: A start goes on from a word written while flume host was silent

Where an agent said that it is up while flume host was slow or away, flume host SHALL read that word at its next look at the place, within its watch's bound once it answers again. It SHALL move the start on with no act of a caller, and SHALL NOT wait for the stage's limit (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`, `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: flume host is silent for longer than the hook may take

- **WHEN** a fix's code agent starts while flume host answers nothing, its SessionStart and UserPromptSubmit hooks run, and flume host answers again only after more than the 20 seconds that Claude Code gives each hook
- **THEN** the code stage reads begun within a few of the watch's bounds, with no settle, retry or other act asked and nothing said by the agent again

#### Scenario: flume host is away

- **WHEN** a fix's code agent starts while no flume host runs, its SessionStart hook runs, and flume host is then started
- **THEN** the code stage reads started within a few of the watch's bounds, with no act asked, and it is not closed never begun

#### Scenario: The prompt is typed once the word is read

- **WHEN** a fix's fake agent waits at its empty prompt with no started word through a settle, its word is then written, and the host is settled at its watch's bound
- **THEN** the first settle sends nothing, the next sends the prompt once, and the stage reads begun once the prompt is received

### Requirement: A notice names a forced end only where flume takes it

The message of the end of an agent that outlives its start, as the inbox gives it, SHALL name the command that ends the agent by force only where flume would take it. While the terminal has not answered for an unanswered start of the place, whichever start the end is of, it SHALL name none and say that there is nothing to run (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: An answered start whose watch is lost

- **WHEN** the engine scenario `late opens: an answered start whose watch is lost is said with the forced end, which flume takes` closes a fix's code never begun while its agent works, its open answered, and then loses the watch on the agent past the limit
- **THEN** `ops` gets one notice, its inbox gives the end naming `flume stop fix--one --force`, and flume takes that command and closes the agent

#### Scenario: A busy agent beside an unanswered start

- **WHEN** the engine scenario `late opens: a busy agent beside an unanswered start is said with no command` runs a statechart stage of two sessions past the limit, the agent of one working after its start closed never begun and the open of the other unanswered
- **THEN** the message of the working agent's end says that there is nothing to run, naming the unanswered start and no command that ends the agent, and a forced stop and a forced retry are each refused naming the unanswered start

### Requirement: A send-back's words stand until others replace them

The words a stage was sent back with SHALL stand through a start that never began, a wait for room, a stop-short, each repetition of the stage and its delivery. Only a later send-back SHALL replace them, one past the kind's bound too, and only a retry of an earlier stage SHALL clear them (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: Each repetition

- **WHEN** the engine scenario "repeating stages: each repetition of a stage sent back gets the words" has verify untick a task of each of two groups and find work
- **THEN** the prompt of each of code's two repetitions holds the findings

#### Scenario: Past the kind's bound

- **WHEN** the engine scenario "fix round: a retry past the bound gets the last failure's words" fails a place's submission once more than its kind allows, with other words, and its caller retries the fix stage
- **THEN** the fresh agent's prompt holds the last failure's words and none of the one before

### Requirement: A fresh agent reads the send-back, the question and the answer in order

A fresh agent's words SHALL be, in order, the words its stage was sent back with, flume's own where flume makes the start, the question that the stage's last agent stopped with, and the retry's words. An agent still open, and one resumed in its session, SHALL get the question with the answer alone (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A fresh agent takes the answer

- **WHEN** the engine scenario "fix round: a fresh agent after a stop-short gets the send-back, the question and the answer" has a fix round's agent stop short needing an answer, let go at its time, and its caller retry with an answer
- **THEN** the fresh agent's prompt holds the merge queue's words, then the question, then the answer, each once

#### Scenario: The agent kept open takes it

- **WHEN** the engine scenario "fix round: an agent kept open gets the answer alone" has the caller answer while that agent is kept open
- **THEN** the words typed into its session hold the question and the answer, and none of the merge queue's

### Requirement: Work sent back keeps the words that sent it back

A stage that a failed or conflicting submission or found work sent back SHALL keep those words, held by the place from the write that sends it back. Each fresh agent of the stage, whoever starts it, SHALL get them first in its words, once (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`, `a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A conflict, and a start that never began

- **WHEN** the engine scenario "fix round: a conflict's words outlive a start that never began" puts a fix's submission in conflict, has the start of its fix round never begin, and its caller retries the stage with no words
- **THEN** the fresh agent's prompt holds the merge queue's words whole, the files contested and the base's revision tested against, once

#### Scenario: Found work, and a start that never began

- **WHEN** the engine scenario "fix round: a finding's words outlive a start that never began" has a change's verify find work, the start of code never begin, and its caller retry code with no words
- **THEN** the fresh agent's prompt holds the findings, once

#### Scenario: flume's own fresh start

- **WHEN** the engine scenario "fix round: flume's own fresh start keeps the words of a send-back" has the fix round's agent stop at its account's usage limit, its conversation not carried
- **THEN** the next agent's prompt holds the merge queue's words once, then flume's words

### Requirement: A fix round and the retry of a delivered stage start the stage afresh

A fix round, by failed submission or by finding, and a retry of a stage that has delivered, SHALL start the stage afresh, counting only what is made after it (25, 112, 131, S52).

#### Scenario: A fix round counts only what is made after it

- **WHEN** a fix place whose code delivered on an earlier start's commit is submitted, the submission fails, and the fix round's code agent makes no commit and goes quiet
- **THEN** code is not delivered and the stop check names the commit it lacks, and once the agent stops short, a retry of the submission is refused naming code, and the caller's finish saying that code owes nothing submits the same head again with no agent started (25, 49, 112, S52, S131)

#### Scenario: A retry of a stage that has delivered starts afresh

- **WHEN** a construct stage has delivered, and the caller retries construct and its fresh agent makes no commit and goes quiet
- **THEN** construct is not delivered, and the stop check names the change it lacks (25, 49)

### Requirement: A report is read under the place's own folder

A `report:{{state}}/<path>` deliverable SHALL be read at `<path>` under the place's own folder, outside the place's tree, and the prompt's `{{report}}` SHALL name that path (24, 128; `a-steps-report-is-written-where-no-gate-reads`, `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: A report in the place's own folder

- **WHEN** a stage that delivers `report:{{state}}/notes.md` is launched, and its agent writes the file at the path its prompt's `{{report}}` names and goes quiet
- **THEN** that path lies under the place's own folder and outside the place, and the stage delivers with that report (24, 25, 128)

### Requirement: The words that a stage keeps

A held stage SHALL carry the words it was sent back with, and the question and the words of a retry whose start has not begun, each left out of the JSON where none (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: Round trips

- **WHEN** the unit test `a_stages_kept_words_round_trip` writes to JSON and reads back a stage with each, and one with neither
- **THEN** each equals the value written, and the second's JSON holds no key for them

### Requirement: A base's count takes each other agent's last known state

The count of the places on a base that a settle shows SHALL take each other place's agent as the terminal last gave it to flume host, and SHALL ask the terminal nothing of it. An agent with no known state SHALL count as running. An agent's exit SHALL end what is known of it. No step SHALL decide by a last known state (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: Three places on one base

- **WHEN** the engine scenario "clues: a base's count takes each other agent's last known state" has three fixes on one base, settles one whose agent asks, and then settles another whose agent works
- **THEN** the second settle's show counts one asking and two running, and the fake terminal logs an ask of the settled place's agent alone

#### Scenario: After a restart and after an exit

- **WHEN** the same scenario builds the core again with no memory and settles one place, and in another run the asking agent exits and its place is settled before the other
- **THEN** the first count takes each agent not read yet as running, and the second counts no asking agent
