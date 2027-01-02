# question-moves Specification

## Purpose
The moves that each question of a place takes, and flume host doing each member's move once, through flume's own acts, and answering it once in flume's store.

## Requirements

### Requirement: A move is done only while its question takes it

A move of a question the store does not hold, of a place whose work is over, whose words do not fit it, words or answers by each part for `answer`, one of the two, and neither for `retry` and `drop`, or that its question takes no longer SHALL be answered not done, with the reason, and nothing done. Flume SHALL claim the move only while its question takes it, in the place's own turn, before or with the first event that changes the place.

#### Scenario: A move its question takes no longer

- **WHEN** a member's `retry` is made on the question of a lost code stage after `flume retry` started the stage again, and flume host does it over the fakes
- **THEN** no agent is started, and the move is answered not done, its words naming `retry` and saying that the question takes no move now

#### Scenario: A retry claimed after a retry

- **WHEN** a member's `retry` of a lost code stage reaches the place's queue after `flume retry` at the host started the stage again
- **THEN** the turn refuses it, naming the question and that it takes no move now, starts no second run, and records nothing

#### Scenario: Words a move does not take

- **WHEN** a member's `retry` with words, and a member's `answer` with none, are made on the question of a lost code stage, and flume host does each over the fakes
- **THEN** each is answered not done, its words naming the move and what it takes, and nothing is started

#### Scenario: A move of no question

- **WHEN** a member's move names a question id that the store holds of no question of its place, and flume host does it over the fakes
- **THEN** the move is answered not done, its words naming the question's id

#### Scenario: A move of a place whose work is over

- **WHEN** a member's `retry` is made on the question of a place that the store holds ended `dropped`, and flume host does it over the fakes
- **THEN** the move is answered not done, its words saying that the place's work is over

#### Scenario: A member's hold

- **WHEN** the test `a_members_hold_is_answered_not_done` brings a `v1.MoveMade` of `hold` on the question of a lost code stage
- **THEN** the move is answered not done with the words that work has no hold, and the question takes `retry` and `drop` as before

### Requirement: A move with a secret is refused as it is taken

A move that the place has not taken, and whose words, answers, picks or new words hold a sure secret, SHALL be answered not done, with nothing of it taken. The answer SHALL name the part that holds the secret, its line and its length, and never the value, and SHALL say that the question still takes an answer. A move SHALL never be refused for a run that only looks like a secret. A move that the place took before SHALL be handed on whole.

#### Scenario: A token in each part

- **WHEN** the engine scenario `question sets: a member's answer, asking back or new words with a sure secret are answered not done` makes a move with a token in a part's words, in one text, in the new words, and in what was picked
- **THEN** each is answered not done, naming the part, the line and the length and not the token, the place is as it was, and a later answer is taken

#### Scenario: An asking back by a command

- **WHEN** the engine scenario `question sets: an asking back with a sure secret` asks back with a token in the words, then in what was picked, and then with a name and a path that only look like one
- **THEN** the first two are refused with the line and the length and nothing recorded, and the third is taken

### Requirement: A question asked as a set takes picks that fit it

Flume SHALL hold an `answer`'s `answers` to the question's set before it does anything of the move. Where they do not fit, or the question was asked in one text, the move SHALL be answered not done with each reason, and nothing done. An answer in one text SHALL be taken for a set as for a text, with no picks (`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: Picks that fit

- **WHEN** a member's `answer` to a set picks an option with own words beside it and sets the number that the option asks for, and flume host does it over the fakes
- **THEN** the agent kept open gets once each part's question with the option's label, the member's words as they stand and the number with its unit, the store's question holds the answers as they were given beside that text, and the move is answered done

#### Scenario: Picks that do not fit

- **WHEN** a member's `answer` leaves out a part that must be answered, names an option or a part that the set has not, answers a part whose option is not picked, or gives a number past its `most`
- **THEN** each is answered not done, its words naming the part and why, the place is as it was, and the question takes a later answer

#### Scenario: One text for a set

- **WHEN** a member's `answer` with words, or `flume retry` with words, answers a set over the fakes
- **THEN** the store's answer has the words, and no answers by part

#### Scenario: Picks that nothing takes

- **WHEN** a member's `answer` gives answers by part on a question asked in one text, or beside words
- **THEN** it is answered not done, saying that the question is answered in words, or that an answer is said once

### Requirement: An answer's text names each part of the set

The text that flume writes of `answers` SHALL name every part of the set by its question, in the set's order. A part that was asked and has no answer SHALL read "Left empty." after its question. A part that was never shown, since its `only_if` did not hold, SHALL read "Not asked." and never as left empty. The `answers` that the store holds SHALL stay as they were given, with no entry for either (`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: Parts with no answer

- **WHEN** the test `an_answers_text_names_each_part_that_has_none` reads as one text the answers of a set that leave out an optional part, a part whose option is not picked, and every part
- **THEN** the text names each part once in the set's order, the first as left empty, the second as not asked, and each of the last as left empty

#### Scenario: No answer behind an unknown word

- **WHEN** the test `an_answers_text_names_a_part_behind_an_unknown_word_as_left_empty` reads as one text an answer with none for a part that waits on an option of a part whose `answer` flume does not know
- **THEN** the text names that part as left empty, since it was shown

### Requirement: What fits a set

Answers fit a set where each part and option that they name is in it, and each part that is asked and not optional has an answer. A part behind an `only_if` SHALL have one only where that option is picked. `one` SHALL take one option, and a number and a count of options SHALL lie within their `least` and `most`. A person's own words alone SHALL answer any part.

#### Scenario: Own words alone

- **WHEN** the test `answers_that_fit_are_taken` holds to a set a part to pick from and a number, each answered in words alone
- **THEN** the set takes both

#### Scenario: What does not fit

- **WHEN** the test `answers_that_do_not_fit_say_why` holds to a set two options of `one`, an option picked twice, a count past its `most`, and a number for a part in words
- **THEN** each is refused, naming the part and why

#### Scenario: The shared table of cases

- **WHEN** the tests `each_set_of_the_table_is_asked_or_refused_as_it_says` and `each_answer_of_the_table_is_taken_or_refused_as_it_says` judge each set and each answer of the table that every judge of the form shares
- **THEN** flume asks, takes and refuses each as the table says, and a refused answer's words name the table's part

### Requirement: An answer that holds nothing is refused

An entry with no pick, no number and no words but white space SHALL be refused, also for an optional part, and so SHALL an answer in one text of only white space.

#### Scenario: An answer that holds nothing

- **WHEN** the test `an_answer_that_holds_nothing_is_refused` holds to a set an empty entry, and one of only white space, for a part that must be answered and for an optional one
- **THEN** each is refused, naming the part

### Requirement: A set with a word that flume does not know is read

`answer` and `takes` are open words of the form. Flume SHALL read a set that holds one it does not know, and refuse no event for it. A part whose `answer` it does not know SHALL show its text and its options, and take words alone. A `takes` that flume does not know SHALL take any words (`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: An unknown word

- **WHEN** the test `a_set_with_a_word_that_flume_does_not_know_is_read_and_answered_in_words` reads a set with an unknown `answer` and an unknown `takes`
- **THEN** its text shows each part, words answer each, and a pick of the first part's option is refused

### Requirement: A part behind an unknown word is held up the chain

A part that waits on an option of a part whose `answer` flume does not know SHALL be shown and MAY be answered where that part is itself asked, and SHALL have no answer where it is not. What waits on a pick of the part shown SHALL be asked once that option is picked.

#### Scenario: Behind an unknown word

- **WHEN** the test `a_part_behind_a_word_that_flume_does_not_know_is_held_up_the_chain` answers a part behind an unknown `answer` that is not asked, and leaves out a part whose option is picked of a part behind one that is asked
- **THEN** each is refused, naming the part

### Requirement: Each move is answered once

flume host SHALL answer each move once, by its id, with `MoveAnswered`: its place, the place's lease as the store holds it, whether it was done, what flume says of it, the host's own id for the store's drive, as the attachment of the account that holds the drive names it, or none, and the time. While the place stands, its queue SHALL write the answer: in the turn that does the move where the act ends with it, else in a turn after the act.

#### Scenario: The question's moves before the answer

- **WHEN** a member's `retry` of a lost code stage is done by flume host over the fakes
- **THEN** the events of the fake drive store's commits hold the `QuestionMovesChanged` of the question's id with no move before the move's `MoveAnswered`

#### Scenario: A move changes its own place

- **WHEN** a member's `drop` of one fix's lost code stage is done by flume host over the fakes, while another fix's wait moved on that no run of the lead has brought into the store
- **THEN** flume host commits nothing of the other place, whose question still takes `retry` and `drop`

#### Scenario: The host's id for a drive

- **WHEN** the unit test `the_hosts_id_for_a_drive_is_the_one_its_accounts_attachment_names` attaches a host to an account that holds a drive
- **THEN** the host's id for that drive is the one its attachment names, and there is none for the drive `local`, for a drive no attachment holds, or where no attachment is read

#### Scenario: A move read again

- **WHEN** flume host does a member's `retry` of a lost code stage over the fakes, and a core built afresh over the same held state and store reads the moves again
- **THEN** the store holds one `MoveAnswered` of the move, and the code stage has one run started since the move

### Requirement: A move of a place another host holds is left to it

The host whose own store registered a place SHALL answer each move of it, also after it let the place go. Every other host SHALL leave the move unanswered, also where the place's work is over.

#### Scenario: A place this host does not hold

- **WHEN** a member's move names a place that the fake drive store holds launched and not ended, and that this host did not register, and flume host reads the moves over the fakes
- **THEN** it does nothing for the move, and commits no answer of it

#### Scenario: An ended place of another host

- **WHEN** the test `an_ended_place_of_two_hosts_gets_one_answer_from_the_host_that_registered_it` has a host drop a place and let it go, a move and a `reprioritise` of the place are asked, and two hosts, each with its own real stores and queues, do the moves and the controls twice each
- **THEN** the host that registered the place answers each not done, once, and the other leaves both and writes nothing

### Requirement: flume host learns each move through its store's wait

flume host's lead SHALL do the moves with no answer of each store, one at a time in order of its id, at its start, once a minute, and at each wake of weir-resident's wait on those moves in any of its stores, which runs over that store's moves alone. A move that a store brings SHALL wake the wait with no settle and no event in flume's state folder. Where a store's wait cannot be taken, the lead SHALL say so once, take it again at each run, and do the moves meanwhile.

#### Scenario: A move the store brings

- **WHEN** the unit test `a_move_the_store_holds_wakes_the_lead` starts flume host's lead in weir-resident's kit over an open store holding a place whose code stage was read lost, and commits a `MoveMade` `drop` of its question to the open store as its sync would bring it, with no settle asked
- **THEN** the unit waits on the move's answer with weir-resident's `Watch::until` on the kit's paused clock, before the wait's minute, and the store holds the move answered done, and the place ended `dropped`

#### Scenario: A move another drive's store brings

- **WHEN** the unit test `a_move_in_an_attached_drives_store_wakes_the_lead` starts flume host's lead in the kit over the stores of `local` and of one attached drive, the second holding a place whose code stage was read lost, and commits a `MoveMade` `drop` of its question to that store, with no settle asked
- **THEN** the lead wakes before the wait's minute, and the attached drive's store holds the move answered done

### Requirement: A read never acts

A `read` ask's run of flume host's lead SHALL do no member's move. The lead SHALL answer a read only after each run that a change heard before it calls for, which does the moves.

#### Scenario: A read ask

- **WHEN** the unit test `a_read_of_every_place_runs_no_lead` reads every place of a store
- **THEN** no run of the lead begins, so no member's move is done

### Requirement: A move's record decides its answer

The act's claim SHALL reserve the move in the place, and the act's first write that changes the place SHALL mark it taken. A move taken SHALL be answered done, with the words of a later refusal of the act, and no act run again. A claim never taken SHALL stand until its move's answer, not done with the act's words, ends it, after a restart too. A tidied place that records a move SHALL stay on the host.

#### Scenario: A restart before the answer

- **WHEN** flume host does a member's `retry` of a lost code stage over the fakes while the store refuses each `MoveAnswered`, and a core built afresh over the same held state and a store that takes it reads the moves again
- **THEN** the move is answered done, the code stage has one run started since the move, and the held state records the move no longer

#### Scenario: An act that refuses after its record

- **WHEN** a member's `answer` to a stop-short whose agent ended is done over the fakes while the terminal opens no agent and the store refuses each `MoveAnswered`, and a core built afresh reads the moves again once the store takes it
- **THEN** the record holds the terminal's words, the move is answered done with them, the store's `AnswerReceived` names the member, and the record goes

#### Scenario: An act that refuses before it changes the place

- **WHEN** a member's `answer` to a stop-short whose agent is kept open for it is done over the fakes while the terminal sends nothing and the store refuses each `MoveAnswered`, and a core built afresh reads the moves again once the store takes it
- **THEN** the move is answered not done with the terminal's words, the answer ends the claim, and the store's question holds no answer and still takes `answer`, `retry` and `drop`

#### Scenario: A record goes with its answer

- **WHEN** a place records a move whose answer the store refuses, and a move the store does not hold, and the moves are read again, first while the store refuses each answer and then once it takes it
- **THEN** both records stay while the store holds no answer, and only the first goes once the store holds its answer

#### Scenario: A drop's record outlives its tidy

- **WHEN** flume host does a member's `drop` of a place whose code stage was read lost over the fakes while the store refuses each `MoveAnswered`
- **THEN** the place is tidied once, its worktree removed, and stays on the host with its record of the move at the next settle; once the store takes the answer and the moves are read again, the move is answered done, and the place stays only for its pending ends

#### Scenario: A stop before the answer of an act that refused

- **WHEN** a move is taken, its act then refuses, and flume host stops before the answer
- **THEN** the move is answered done after the start, without the act's words, which memory alone held

### Requirement: A move that comes at a wrong moment waits

A member's `answer`, `retry` or `ask` that flume host reads while a retry of its place that names its question runs, and any move not taken once flume host was asked to end, SHALL get no answer and SHALL change nothing. flume host SHALL say so in a line. Its next run that finds neither SHALL do the move while its question takes it, so nobody sends the words again.

#### Scenario: While a retry runs

- **WHEN** the unit test `a_members_words_wait_while_a_retry_that_names_its_question_runs` makes a member's `answer` to a stop-short, and a member's `retry` of a lost stage, and has the moves read while a retry that names the question runs, and once more after it
- **THEN** the first reading answers neither and leaves the place as it was, and the second does each once, the answer with the member's words

#### Scenario: While flume host ends

- **WHEN** the unit test `a_members_words_wait_for_the_next_run_while_flume_host_ends` makes the same moves, and has the moves read once flume host was asked to end, and again by its next run
- **THEN** the store holds each with no answer until the next run does it once

### Requirement: A move waits while its question's agent wakes

A member's move, but a `retry`, that flume host reads while the agent that asked its question is woken with that question open, from the wait for room until that agent has begun, SHALL get no answer and SHALL change nothing. flume host SHALL say so in a line. Its next run after the agent has begun SHALL do the move while the question takes it (`flume-host-does-a-members-move-once-while-its-question-takes-it`).

#### Scenario: An answer on a full computer

- **WHEN** the engine scenario `waiting talks: an answer while a message wakes the talk` has a member answer while conclude waits for room, and again while its agent has yet to start
- **THEN** the store holds the move with no answer at each, also after a restart, and once the agent has begun the next run does it in the same session

### Requirement: A retry while the agent wakes says so

A member's `retry` that flume host reads while the agent that asked its question is woken with that question open SHALL be answered at once, not done, since it changes nothing. Its words SHALL say that the agent is being woken already and goes on where it was, and that its question stays open. It SHALL start nothing beside that wake (`flume-host-does-a-members-move-once-while-its-question-takes-it`).

#### Scenario: A second press on a full computer

- **WHEN** the engine scenario `proposing stages: Try again on a talk that sleeps` has a member retry draft, which sleeps on its question, twice while the computer has no room
- **THEN** the first is answered done and the second not done, its words saying that the agent is being woken already, draft stands as it did, and its one resume goes on in its session once there is room

#### Scenario: A press on a talk that a message wakes

- **WHEN** the engine scenario `waiting talks: an answer while a message wakes the talk` has a member retry conclude while it waits for room, and again while its agent has yet to start
- **THEN** each is answered not done with the same words and starts nothing, and the member's answer made between them waits on

### Requirement: An answer the store refuses is answered again

Where the store refuses a move's answer, flume host SHALL say so in a line, and SHALL answer the move again at its next run. A move of a place the store does not hold is the store's error: flume host SHALL say it in one line while it stands, and not again at each run.

#### Scenario: A refused answer

- **WHEN** the unit test `a_refused_answer_is_committed_again` has flume host's lead do a member's `retry` of a lost code stage while its store refuses each `MoveAnswered`, and then run again once the store takes it
- **THEN** the first run says the refusal in a line, the second commits the answer done, the code stage has one run started since the move, and the wait on the moves that the lead could not take is said once

#### Scenario: A move of a place the store lacks

- **WHEN** the unit test `a_move_of_a_place_the_store_lacks_is_said_once` has flume host's lead run three times over a store whose moves with no answer give a move of a place it holds no launch of
- **THEN** the lead says the move and the place in one line, once

### Requirement: A member's answer reaches a stop-short through flume host

A member's `answer` that flume's store holds SHALL reach the stop-short it answers through flume host alone, with no command of flume's asked.

#### Scenario: End to end

- **WHEN** the end-to-end test `a_members_answer_moves_a_stop_short_through_flume_host` launches a fix on a scratch host whose flume host the kit serves, its code stage stops short needing an answer, and a `MoveMade` `answer` of its question with words is committed through flume host's `commit` ask
- **THEN** one `flume store --json` read after the commit gives the move answered done, and the question answered with the move's words by the member and taking no move, and `flume status --json` gives the place no longer waiting on an answer

### Requirement: A move is answered in the store that holds it

flume host SHALL do the moves of each drive's store, and SHALL commit each move's `MoveAnswered` in the store that holds the move, naming the host's own id for that store's drive, as the attachment of the account that holds the drive names it, or none for `local` (`a-members-move-on-a-places-question-is-an-event-in-flumes-store`).

#### Scenario: A move in an attached drive's store

- **WHEN** a member's `drop` of a lost code stage is committed in the fake store of a drive whose attachment names the host `hst-a`, and flume host does the moves of each store over the fakes
- **THEN** the fake store of that drive holds the move's `MoveAnswered` done, naming `hst-a`, and the fake store of `local` holds no event of it

### Requirement: A question names the moves that it takes

Each question SHALL take, in the order `answer`, `retry`, `drop`: `answer` where it is an agent's own stop-short the place waits on with no answer, or a decision standing with none given; `retry` where it is the move the place waits on and that move is a retry; and `drop` where it is the move the place waits on, or takes another. Every other question SHALL take none.

#### Scenario: A stop-short waited on

- **WHEN** a fix's code stage stops short needing an answer over the fakes
- **THEN** the stop-short's question takes `answer`, `retry` and `drop`

#### Scenario: A decision

- **WHEN** a statechart place's decision waits on a person over the fakes
- **THEN** the decision's question takes `answer` and `drop`

#### Scenario: A lost agent

- **WHEN** a fix's code stage is read lost over the fakes
- **THEN** the lost wait's question takes `retry` and `drop`

#### Scenario: A stage that its kind has wait

- **WHEN** the stage before one that its kind has wait for its caller delivers over the fakes
- **THEN** the wait's question takes `retry` and `drop`

#### Scenario: A kind that does not land, delivered

- **WHEN** the last stage, a manual one, of a place whose kind does not land delivers over the fakes
- **THEN** the question of its wait on done takes `drop`

#### Scenario: Answered

- **WHEN** the stop-short of a fix's code stage is answered by `flume retry` with words
- **THEN** its question takes no move

### Requirement: A question of flume's own end takes no answer

Where flume ended a stage short itself, for its quiet agent or for finding no round of its own, its question SHALL take `retry` and `drop` and no `answer`, since no agent asked anything. The store's question SHALL keep the moves it was asked with, and what it takes now SHALL be read from the place's end (`a-stuck-stage-ends-short-in-flumes-words-with-one-notice`).

#### Scenario: A stage ended for its quiet agent

- **WHEN** flume ends a fix's code stage short, its agent quiet past the stage's limit, over the fakes
- **THEN** the end's question takes `retry` and `drop`

#### Scenario: A stage ended for no round of its own

- **WHEN** flume ends a stage that proposes short, the claim store holding no round of its own, over the fakes
- **THEN** the end's question takes `retry` and `drop`

#### Scenario: A question that an older flume asked

- **WHEN** the question of a stage that flume ended for its quiet agent stands in the store with `answer`, `retry` and `drop`, and a newer flume settles its place and does a member's `answer` and then a member's `retry`
- **THEN** the question takes `retry` and `drop`, the answer is answered not done naming them, and the retry is answered done

### Requirement: A member's move runs the act of flume's own command

flume host SHALL do a move through the act its own command runs: `answer` as `flume retry <place> <stage> --words <words> --answers <key>` for a stop-short and as `flume answer <place> <region> <words>` for a decision, each given by the move's `by`; `retry` as `flume retry` naming the wait's stage, or its submission, but as `flume resume` for an elaboration's talk that sleeps; and `drop` as `flume drop <place>`, unforced.

#### Scenario: A member's answer to a stop-short

- **WHEN** a member's `answer` with words is made on the question of a fix's code stage that stopped short needing an answer, and flume host does it over the fakes
- **THEN** the stop-short holds the answer with the words and the member as who gave it, the store's `AnswerReceived` names the member in `answered_by`, and the move is answered done

#### Scenario: A member's answer to a decision

- **WHEN** a member's `answer` with words is made on the question of a statechart place's decision, and flume host does it over the fakes
- **THEN** the decision holds the answer given by the member, the store's `QuestionAnswered` names the member in `answered_by`, and the move is answered done

#### Scenario: A member's retry of a lost stage

- **WHEN** a member's `retry` is made on the question of a fix's code stage read lost, and flume host does it over the fakes
- **THEN** the code stage starts its run 2 as `flume retry` starts it, the question takes no move, and the move is answered done

#### Scenario: A member's drop

- **WHEN** a member's `drop` is made on the question of a lost code stage, and flume host does it over the fakes
- **THEN** the store holds the place ended `dropped`, and the move is answered done

#### Scenario: A drop flume drop refuses

- **WHEN** a member's `drop` is made on the question of a place whose agent is not quiet, and flume host does it over the fakes
- **THEN** the place stays live, and the move is answered not done with the words that `flume drop` unforced answers

### Requirement: A person asks back

`flume retry <place> <stage> --ask-back --words "<words>"` SHALL end the open question of a stop-short under its id and give the words to the agent's session as a message. The words SHALL say that nothing was answered, give the question's id and ask for the same set again with a reply. It SHALL record a `QuestionAskedBack` and no answer (`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: Asked back

- **WHEN** the scenario `question moves: a person asks back` has conclude stop short with a set, and ada asks back "what does the second one cost"
- **THEN** conclude's session resumes with those words and the question's id, the store holds one `QuestionAskedBack` and no answer, and the question takes no move

#### Scenario: What was picked

- **WHEN** the same command gives `--picked` with one option of the set, and in another run an option that the set does not have
- **THEN** the event holds what was picked, and the second is refused naming the option, the question standing

#### Scenario: A question of flume's own

- **WHEN** a person asks back on the question of a stage that flume ended short itself
- **THEN** it is refused, since no agent asked anything

### Requirement: Asking back is no answer to count from

What a stage made SHALL count from the ask or the answer before the question that was asked back.

#### Scenario: Proposed before it was asked back

- **WHEN** the scenario `question moves: asking back moves no count` has draft propose `a@1`, stop short, be asked back, and go quiet with nothing more
- **THEN** `a@1` counts, and draft waits on its round

### Requirement: A set asked again names the question before it

A set MAY hold `replies` and `follows`, both or neither. flume SHALL refuse to ask a set that holds one alone, or whose `follows` names no question of the place that was asked back, naming what to mend. Status SHALL give the replies with the question.

#### Scenario: Asked again with a reply

- **WHEN** the scenario `question moves: a set is asked again` has conclude, asked back, ask the set again with a reply and the id of the question before
- **THEN** the new question stands under an id of its own, with the reply and the id, and takes `answer`

#### Scenario: A question that nobody asked back

- **WHEN** a set names in `follows` a question that was answered
- **THEN** the ask is refused, naming `follows`

### Requirement: flume does each move of version 10

flume host SHALL do each `v10.MoveMade` with no answer as it does one of version 1, and answer it by `v1.MoveAnswered`. An `ask` SHALL ask back in the member's name, with what they had picked. A question SHALL take `ask` only where an agent asked it (`flume-host-does-a-members-move-once-while-its-question-takes-it`).

#### Scenario: Each move

- **WHEN** the scenario `question moves: each move of version 10` makes an answer, a retry, a drop and an ask, each on a question that takes it, and reads them twice
- **THEN** each is done once and answered done, and the ask leaves a `QuestionAskedBack` by the member with what was picked

#### Scenario: No agent asked

- **WHEN** a member asks back on a decision, on a wait, or on a stage that flume ended short in its own words
- **THEN** the question's moves hold no `ask`, and the move is answered not done

### Requirement: An answer holds steps and files

An answer MAY give, for a part that is answered by steps, each step that is done and the one that failed with words, and for any part one to four files. flume SHALL refuse a step that the part does not have, one that stands twice, a failed step without words, and more than four files in one answer. The agent's text SHALL say of each step whether it is done, what failed with the words, and each file with its name, type and digest.

#### Scenario: A step that failed

- **WHEN** the test `an_answer_with_steps_and_files_reads_as_text` answers a part of three steps with the first done, the second failed with "It prints nothing." and one picture
- **THEN** the text names the first as done, the second as failed with those words, the third as not done, and the picture by its name

### Requirement: New words go along with a move

The new words that a move carries SHALL reach the agent after the answer or the ask, each with its signal. A move that no agent would hear of, a retry, a drop or an answer to a decision, SHALL be answered not done where it carries any.

#### Scenario: With an answer

- **WHEN** the scenario `question moves: new words go along` answers a question with the words of one signal, and in another run drops the place with them
- **THEN** the agent gets the answer and then the words with their signal, and the drop is answered not done and the place goes on
