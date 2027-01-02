# amendments Specification

## Purpose
How Flume keeps each amendment of a unit's words with the unit's place, gives it to each agent of the unit, keeps the unit from the merge queue until an agent has it, and says who has it.

## Requirements

### Requirement: Flume keeps each amendment with its place in order

Flume SHALL keep each amendment of a place whose work has not ended, in the order that they came: the published `unit_amendment` whole and unchanged. It SHALL do so while the place is made, waits for room, runs an agent, is between agents or waits on its caller, and SHALL answer that it is kept once the drive's store holds its `v10.AmendmentKept`.

#### Scenario: Two amendments of a place between agents

- **WHEN** the engine scenario `amendments: two amendments are kept in the order that they came` amends a place two times while it waits on its caller
- **THEN** both answers say kept, the drive's store holds two `v10.AmendmentKept` in that order, and the place reads back with both, in that order, after flume host starts again

#### Scenario: A place whose launch is still made

- **WHEN** the engine scenario `amendments: a place that is still made keeps an amendment` amends a place before its worktree is ready
- **THEN** the answer says kept, and the first agent's prompt ends with the amendment

### Requirement: An amendment is kept once

An amendment whose id the place holds SHALL write nothing, and SHALL get the answer that its id got when it was kept, `queued` among it, whatever words come with it: the first record of an id stands (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: The same amendment two times

- **WHEN** the engine scenario `amendments: the same amendment again writes nothing` amends a place with one id two times, the second time with other words
- **THEN** both answers say kept, the store holds one `v10.AmendmentKept` with the first words, and the agent gets one message

#### Scenario: The same amendment once the work is queued

- **WHEN** the engine scenario `amendments: the same amendment again gets the answer that it got` amends a running place, and again with the same id once the place is submitted, and once it landed
- **THEN** each of the three answers says kept and not queued

### Requirement: An amendment changes nothing that the launch fixed

An amendment SHALL change neither the brief nor any other input of its place, and SHALL change no byte of an agent's standing prompt. It SHALL end no agent and start none.

#### Scenario: The input and the standing prompt after an amendment

- **WHEN** the engine scenario `amendments: the brief and the standing prompt stay as they were` amends a place whose first agent runs, and the next stage then starts
- **THEN** the first agent runs on under its first start, status gives the same brief, and the two agents' standing prompts are byte for byte those of a place with no amendment

### Requirement: A place that ended refuses an amendment

Flume SHALL refuse an amendment of a place whose work is over, and SHALL write no event for it. The refusal SHALL say `landed`, or `ended` for work that ended in another way. An id that the ended place already holds SHALL still be answered kept while the host holds the place.

#### Scenario: A landed place and a dropped place

- **WHEN** the engine scenario `amendments: a place that landed or ended refuses one` amends a place that landed and a place that was dropped
- **THEN** the first is refused naming that it landed, the second naming that it ended, and no store holds a new event

### Requirement: A place that runs no unit's agent keeps no amendment

Flume SHALL answer `not_kept`, with the reason `no_agent`, to an amendment of a base place, of a role's place and of a place whose kind has no stage that runs an agent, SHALL say in its longer explanation which of the three it is, and SHALL write nothing. Flume SHALL turn away no other place that has not ended because no agent runs.

#### Scenario: A base place, a role's place and a kind of commands alone

- **WHEN** the engine scenario `amendments: a place that runs no agent of a unit refuses one` amends one place of each
- **THEN** each is answered not kept for `no_agent`, each with its own explanation, and no store holds a new event

### Requirement: An amendment with a secret is not kept

Flume SHALL NOT keep an amendment whose words or what to change hold a sure secret, that of a start or a value of a known form, or whose other fields hold a secret, a value shaped as one or a path of the computer, and SHALL write nothing for it. It SHALL answer `not_kept` with `secret_in_words` or `secret_in_change`, and with `other` for another field. Neither the answer nor its explanation SHALL repeat the value (`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A token beside a path

- **WHEN** the unit test `an_amendment_with_a_secret_is_refused_and_nothing_is_written` amends a place with a token of a known form in its words, then with one beside a path in what to change, and then with a path as a claim
- **THEN** the first is not kept for `secret_in_words`, the second for `secret_in_change` and the third for `other`, no answer holds the value, and no store changed

### Requirement: An amendment is not refused for a likeness

Flume SHALL NOT answer `not_kept` for words or a change in which a run only looks like a secret. Where the store takes no such run, the amendment SHALL have no answer, so that the same one can be kept later.

#### Scenario: A run that only looks like a secret

- **WHEN** the unit test `an_amendment_is_not_refused_for_what_only_looks_like_a_secret` amends a place with a long name of letters of both cases and digits in its words
- **THEN** the amendment is kept, or has no answer while the store takes no such run, and is not answered `not_kept`

### Requirement: An amendment's words keep a path as it was written

The words of an amendment and what it says to change MAY name a path of the computer. Flume SHALL keep both and give them to each agent letter by letter. It SHALL never answer `path_in_words` or `path_in_change`, which the published form still has.

#### Scenario: Paths in both

- **WHEN** the unit test `an_amendments_words_keep_a_path_as_it_was_written` amends a place with a path under a home folder and one in the repository in its words, and one whose folder has a long name with a number in what to change
- **THEN** the amendment is kept, the place reads back with both letter by letter, and Flume's log holds none of them

#### Scenario: The agents that read them

- **WHEN** the engine scenario `amendments: words that name a path reach each agent as they were written` amends a place whose first stage works with such words, and the place goes on to its next stage
- **THEN** the running agent's inbox and the next agent's prompt give both letter by letter, and no span, no record and no line of the log holds them

### Requirement: An amendment that follows one the place never kept is not kept

Flume SHALL answer `not_kept`, with the reason `follows`, to an amendment whose `follows` names an amendment that its place does not keep, and SHALL write nothing for it. Flume SHALL compare `follows` with nothing else.

#### Scenario: One that follows an unknown amendment

- **WHEN** the engine scenario `amendments: one that follows an amendment never kept is not kept` amends a place with one that follows an id the place does not keep, and then with one that follows none
- **THEN** the first is answered not kept for `follows`, the second is kept, and the store holds one `v10.AmendmentKept`

### Requirement: A drive's store that does not take the events refuses the amendment

Where the drive's store does not take the version that holds `AmendmentKept`, Flume SHALL keep nothing of the amendment and SHALL refuse the ask in its own words, naming the drive and the version. It SHALL give none of the published answers, since the fault is the computer's. The place SHALL go on as before.

#### Scenario: A store that is behind

- **WHEN** the engine scenario `amendments: a store that does not take the events keeps none` amends a running place two times, each time with settles after it, while its fake drive store takes the versions before that one alone, and the store then takes them all
- **THEN** each ask is refused naming the drive and the version; while the store is behind, status gives no amendment, the store holds no new event and the same agent runs on; and once the store takes them all, the place is submitted

### Requirement: A running agent gets an amendment as a message

Flume SHALL record one message at the address of the place's agent for each amendment that a running agent lacks, in the amendments' order, with the amendment whole. The agent SHALL get it as any message: a notice, then its inbox, then its confirm. Flume SHALL end no agent for it (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A running agent

- **WHEN** the engine scenario `amendments: a running agent gets it as a message at the end of its session` amends a place whose code agent works, and the agent reads its inbox and confirms
- **THEN** one notice is posted, the inbox gives the new words, each claim with the version that it replaces, and what to change, and the same start of the agent runs throughout

#### Scenario: Two amendments of a running agent

- **WHEN** the engine scenario `amendments: a running agent gets two in their order` amends such a place two times before the agent reads its inbox
- **THEN** the inbox gives both in their order, one notice stood, and one confirm of the second gives the agent both

#### Scenario: An amendment longer than a message

- **WHEN** the engine scenario `amendments: the longest amendment reaches a running agent whole` amends such a place with 8000 characters of words, 8000 of what to change and three claims
- **THEN** the amendment is kept, and the inbox gives every character of it

### Requirement: Each agent that runs in one place gets its own message

Where several agents run in one place, each SHALL get a message of its own for each amendment that it lacks. Flume SHALL record and post the messages of one agent at a time, naming the agent's session in the message, and SHALL record those of the next once the agent before confirmed or ended.

#### Scenario: Two sessions of one stage

- **WHEN** the engine scenario `amendments: each of two sessions gets it` amends a place whose stage runs two sessions, and each agent confirms its message once it is noticed
- **THEN** each agent is noticed for its own message, and status gives both sessions as having the amendment

### Requirement: Each agent that starts later gets each amendment in its prompt

The prompt of each fresh start of an agent SHALL end with each amendment of the place, whole and in order, after all else that the prompt holds, and SHALL say that the later one stands where two differ. This SHALL hold for each stage and for a first agent that waited for room. `flume prompt` SHALL show the same text.

#### Scenario: Two amendments of work that waits for room

- **WHEN** the engine scenario `amendments: two amendments of work that waits for room are in its first agent's prompt` amends a place two times while its first stage waits for room, and room then comes free
- **THEN** no message is recorded, the first agent's prompt ends with both amendments in their order, and status gives that agent as having both

#### Scenario: Each later stage

- **WHEN** the engine scenario `amendments: each later stage's agent gets it in its first prompt` amends a place in its first of three stages, and the place runs through
- **THEN** the prompts of the second and the third agent each end with the amendment

#### Scenario: No amendment

- **WHEN** the engine scenario `amendments: a place with none has the prompt it had` starts a fix with no amendment
- **THEN** its prompt is the template and the way to stop short alone

### Requirement: A resumed session gets what it lacks

The prompt that resumes an agent's session SHALL end with each amendment that no start of that session has, in order, and with no other. A stage that starts afresh in place of its session SHALL get them all.

#### Scenario: A resume with one old and one new amendment

- **WHEN** the engine scenario `amendments: a resume carries only what its session lacks` has an agent confirm one amendment and hibernate, a second amendment come, and a caller's message resume the stage
- **THEN** the resume's prompt ends with the second amendment and does not hold the first

### Requirement: An amendment in a prompt stands in it once

Where a start's prompt holds an amendment whose message waits unconfirmed at the address, the prompt SHALL give that message by its key and the command that confirms it, and SHALL give the amendment's words once, at the prompt's end.

#### Scenario: An agent that ended before it confirmed

- **WHEN** the engine scenario `amendments: an amendment stands once in a prompt` has an agent end with the amendment's message unconfirmed, and its stage is retried
- **THEN** the new prompt holds the amendment's words one time, at its end, and the message's key with its confirm

### Requirement: An amendment answers no question

An amendment SHALL never be taken as the answer that a stage waits on. While a stage waits on an answer, Flume SHALL record and post no message of the amendment to its agent. The answer, or the prompt of the agent that the answer starts, SHALL end with each amendment that the agent lacks (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: An agent kept open for its answer

- **WHEN** the engine scenario `amendments: one that comes while the agent waits on an answer goes with the answer` amends a place whose agent is kept open for an answer, settles it, and then answers it
- **THEN** nothing is typed or posted before the answer, the question stands until then, and the words typed are the answer and then the amendment

### Requirement: An amendment resumes nothing

An amendment SHALL never resume a hibernating stage, whether it came while the stage slept or its message was unread when the stage began to sleep. It SHALL go with the resume that comes for another reason.

#### Scenario: A hibernating stage

- **WHEN** the engine scenario `amendments: one that comes while the stage hibernates resumes nothing` amends a place whose stage hibernates, and settles it two times
- **THEN** no agent starts, no message is recorded, and status gives the stage as hibernating and says that the amendment waits for its resume

### Requirement: An agent has an amendment once it confirmed it or got it in a prompt

Flume SHALL record that a run's agent has an amendment by one `v10.AmendmentReceived`: by `message` once the agent confirmed the message, or by `prompt` once the agent received the prompt or the answer that held it. A notice, a message that was only read, and a start that never began SHALL record none.

#### Scenario: Read and not confirmed

- **WHEN** the engine scenario `amendments: a message read and not confirmed gives the agent nothing` has the agent read its inbox and confirm nothing, and later confirm
- **THEN** no agent has the amendment before the confirm, and after it the store holds one `v10.AmendmentReceived` by `message` with that run

#### Scenario: A start that never began

- **WHEN** the engine scenario `amendments: a start that never began has none` has the first agent never receive its prompt, and a retry start another
- **THEN** the store holds one `v10.AmendmentReceived` by `prompt`, with the second run

### Requirement: Work is submitted only once an agent has each amendment

Flume SHALL submit no place, and SHALL end no place's work as done by itself, while one of its amendments has reached no agent. The check and the claim of the submission, or that end, SHALL be one decision, so that no amendment kept before it is passed over. A caller's own done or drop SHALL end the work.

#### Scenario: An amendment that comes just before the submission

- **WHEN** the engine scenario `amendments: one kept before the claim keeps the place from the merge queue` keeps an amendment after the last agent ended and before the place is submitted
- **THEN** the fake merge queue is asked for no submission

#### Scenario: A caller's retry of the submission

- **WHEN** the engine scenario `amendments: a retry of the submission alone is refused` then has the caller retry the submission
- **THEN** it is refused naming the amendment and the retry of the stage that gives it to an agent

#### Scenario: Work with nothing to land

- **WHEN** the engine scenario `amendments: work with nothing to land waits for an agent to have one` amends a fix whose last agent ended and whose branch holds no commit
- **THEN** the work is not over, and the place waits on its caller for that retry

### Requirement: Work whose amendment no agent is left to take waits on its caller

Where the last stage delivered, no agent of the place is live and an amendment has reached no agent, the place SHALL wait on its caller. Status SHALL name the amendment and `flume retry <place> --stage <stage>`, with the newest stage that ran an agent. Once that retry's agent has it and the stage delivers, Flume SHALL submit the place.

#### Scenario: The retry that status names

- **WHEN** the engine scenario `amendments: the retry that status names gives it to an agent and the place is submitted` amends a fix after its last agent ended, reads status, and runs the command that status names
- **THEN** the fresh agent's prompt ends with the amendment, and once it delivers the place is submitted one time

#### Scenario: A place whose submission was withdrawn

- **WHEN** the engine scenario `amendments: one that comes after a withdrawal waits on the retry of a stage` amends a place that waits on its caller since its submission was withdrawn
- **THEN** status names the retry of the newest stage that ran an agent, in place of the retry of the submission

### Requirement: Work in the merge queue may land without a newer amendment

An amendment of a place whose submission is being made or is open SHALL be kept, SHALL leave the submission as it is, and SHALL be answered as kept with the words that the queued work can land without it. Where the submission fails or conflicts, the agent that the failure starts SHALL get it in its prompt.

#### Scenario: Queued work that lands

- **WHEN** the engine scenario `amendments: queued work can land without it, and the answer says so` amends a submitted place, and the fake merge queue lands it
- **THEN** the answer says that the work is in the merge queue and can land without the amendment, nothing is withdrawn, and the place is over as landed

#### Scenario: Queued work that fails

- **WHEN** the engine scenario `amendments: queued work that fails gives it to the next agent` amends a submitted place, and the fake merge queue fails it
- **THEN** the prompt of the agent that fixes it ends with the amendment, and the place is submitted again once it delivers

### Requirement: Status gives each amendment whole

Status of a place SHALL give `amendments`: each amendment of the place in the order kept, each the published `unit_amendment` whole, `made_by` and `follows` included, and no other field in it. It SHALL give them also for a place whose work landed or ended while the host holds it. The JSON of status SHALL only gain fields.

#### Scenario: Two amendments in status

- **WHEN** the engine scenario `amendments: status gives each amendment whole in the order kept` amends a place two times, reads status, and reads it again once the place landed and is still held
- **THEN** both give the two amendments in their order, each equal to the object that came in, and each passes the check of `v10.AmendmentKept` in its field

### Requirement: Status gives who has each amendment

Beside `amendments`, status SHALL give `amendments_held`: for each amendment, by `amendment_id`, when it was kept, `queued`, and each agent that has it with its stage, its run, how and when. For one that no agent has in work that is not over, it SHALL say what the amendment waits for: a running agent's confirm, the next agent, a resume, an answer, the merge queue or the caller's retry.

#### Scenario: One that two agents have and one that none has

- **WHEN** the engine scenario `amendments: status gives the agents that have each and says that none has one` reads status of a place with an amendment that two stages' agents have and a newer one that waits for a confirm
- **THEN** the first gives both agents, one by `message` and one by `prompt`, and the second gives no agent and that it waits for the running agent's confirm

#### Scenario: The printed lines

- **WHEN** the test `the_amendments_of_a_place_are_printed` prints such a status
- **THEN** each amendment has its line with its id, the first line of its words and its agents, or `no agent has it` and what it waits for

### Requirement: Logs and telemetry hold no words of an amendment

Flume's log and its telemetry SHALL name an amendment by its id and its place alone, and never by its words, its claims or what to change.

#### Scenario: The log of an amendment from the cloud

- **WHEN** the test `an_amendments_log_line_names_its_id_alone` has flume host take, refuse and fail to read an amendment
- **THEN** each line holds the place and, where it read, the id, and none holds the words, a claim or the change
