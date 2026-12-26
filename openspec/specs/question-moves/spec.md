# question-moves Specification

## Purpose
The moves that each question of a place takes, and flume host doing each member's move once, through flume's own acts, and answering it once in flume's store.

## Requirements

### Requirement: A question names the moves it takes now

Each question SHALL take, in the order `answer`, `retry`, `hold`, `drop`: `answer` where it is a stop-short the place waits on with no answer, or a decision standing with none given; `retry` where it is the move the place waits on and that move is a retry; `hold` where it is the move the place waits on, but a stage or a submission on hold, while no hold on that move stands; and `drop` where it takes another or a hold stands on it. Every other question SHALL take none.

#### Scenario: A stop-short waited on

- **WHEN** a fix's code stage stops short needing an answer over the fakes, and the core brings the store into line
- **THEN** the stop-short's question takes `answer`, `retry`, `hold` and `drop`

#### Scenario: A decision

- **WHEN** a statechart place's decision waits on a person over the fakes, and the core brings the store into line
- **THEN** the decision's question takes `answer`, `hold` and `drop`

#### Scenario: A lost agent

- **WHEN** a fix's code stage is read lost over the fakes, and the core brings the store into line
- **THEN** the lost wait's question takes `retry`, `hold` and `drop`

#### Scenario: A stage on hold

- **WHEN** a change launched with `--hold code=waiting on the schema card` has its construct deliver over the fakes, and the core brings the store into line
- **THEN** the hold's question takes `retry` and `drop`

#### Scenario: A kind that does not land, delivered

- **WHEN** the last stage of a place whose kind does not land delivers over the fakes, and the core brings the store into line
- **THEN** the question of its wait on done takes `hold` and `drop`

#### Scenario: Answered

- **WHEN** the stop-short of a fix's code stage is answered by `flume retry` with words, and the core brings the store into line
- **THEN** its question takes no move

#### Scenario: A wait held

- **WHEN** the core's unit test `a_held_waits_question_holds_its_hold_and_takes_no_hold` holds a lost wait, a dialog and a stop-short the place waits on, and lets a bounded hold lapse
- **THEN** the lost wait's question takes `retry` and `drop` and holds the hold, keeping its own words; the dialog takes `drop`; the stop-short takes `answer`, `retry` and `drop`; and once the hold lapsed the question takes `hold` again, keeping the hold's words

### Requirement: A member's move runs flume's own act

flume host SHALL do a move through the act its own command runs: `answer` as `flume retry <place> <stage> --words <words> --answers <key>` for a stop-short and as `flume answer <place> <region> <words>` for a decision, each given by the move's `by`; `retry` as `flume retry` naming the wait's stage, or its submission; `hold` as `flume hold <place> <words> --waiting`; and `drop` as `flume drop <place>`, unforced.

#### Scenario: A member's answer to a stop-short

- **WHEN** a member's `answer` with words is made on the question of a fix's code stage that stopped short needing an answer, and flume host does it over the fakes
- **THEN** the stop-short holds the answer with the words and the member as who gave it, the store's `QuestionAnswered` names the member in `by`, and the move is answered done

#### Scenario: A member's answer to a decision

- **WHEN** a member's `answer` with words is made on the question of a statechart place's decision, and flume host does it over the fakes
- **THEN** the decision holds the answer given by the member, the store's `QuestionAnswered` names the member in `by`, and the move is answered done

#### Scenario: A member's retry of a lost stage

- **WHEN** a member's `retry` is made on the question of a fix's code stage read lost, and flume host does it over the fakes
- **THEN** the code stage starts its run 2 as `flume retry` starts it, the question takes no move, and the move is answered done

#### Scenario: A member's hold

- **WHEN** a member's `hold` with the words "on the person's desk" is made on the question of a lost code stage, and flume host does it over the fakes
- **THEN** status gives the hold on the waiting move with those words and the member as who held it, the store's question holds the hold with those words and the member and takes `retry` and `drop`, status and the store agree, the place is not stalled five minutes on, and the move is answered done

#### Scenario: A member's drop

- **WHEN** a member's `drop` is made on the question of a lost code stage, and flume host does it over the fakes
- **THEN** the store holds the place ended `dropped`, and the move is answered done

#### Scenario: A drop flume drop refuses

- **WHEN** a member's `drop` is made on the question of a place whose agent is not quiet, and flume host does it over the fakes
- **THEN** the place stays live, and the move is answered not done with the words that `flume drop` unforced answers

### Requirement: A move is done only while its question takes it

A move of a question the store does not hold, of a place whose work is over, whose words do not fit it, words for `answer` and `hold` and none for `retry` and `drop`, or that its question takes no longer SHALL be answered not done, with the reason, and nothing done. The act SHALL take the move only while its question takes it, as the act's own compare-and-set write reads the place, in a write before it changes anything else.

#### Scenario: A move its question takes no longer

- **WHEN** a member's `retry` is made on the question of a lost code stage after `flume retry` started the stage again, and flume host does it over the fakes
- **THEN** no agent is started, and the move is answered not done, its words naming `retry` and saying that the question takes no move now

#### Scenario: A retry claimed after a retry

- **WHEN** a member's `retry` of a lost code stage reaches the act after `flume retry` at the host started the stage again
- **THEN** the act's own write refuses it, naming the question and that it takes no move now, starts no second run, and records nothing

#### Scenario: Words a move does not take

- **WHEN** a member's `retry` with words, and a member's `hold` with none, are made on the question of a lost code stage, and flume host does each over the fakes
- **THEN** each is answered not done, its words naming the move and what it takes, and nothing is started or held

#### Scenario: A move of no question

- **WHEN** a member's move names a question id that the store holds of no question of its place, and flume host does it over the fakes
- **THEN** the move is answered not done, its words naming the question's id

#### Scenario: A move of a place whose work is over

- **WHEN** a member's `retry` is made on the question of a place that the store holds ended `dropped`, and flume host does it over the fakes
- **THEN** the move is answered not done, its words saying that the place's work is over

### Requirement: Each move is answered once

flume host SHALL answer each move once, by its id, with `MoveAnswered`: its place, the place's lease as the store holds it, whether it was done, what flume says of it, the host's own id for the store's drive, as the attachment of the account that holds the drive names it, or none, and the time. It SHALL commit the answer once the act has answered and the move's place alone is brought into line.

#### Scenario: The question's moves before the answer

- **WHEN** a member's `retry` of a lost code stage is done by flume host over the fakes
- **THEN** the events of the fake drive store's commits hold the `QuestionMovesChanged` of the question's id with no move before the move's `MoveAnswered`

#### Scenario: A move changes its own place

- **WHEN** a member's `drop` of one fix's lost code stage is done by flume host over the fakes, while another fix's wait moved on that no run of the lead has brought into the store
- **THEN** flume host commits nothing of the other place, whose question still takes `retry`, `hold` and `drop`

#### Scenario: The host's id for a drive

- **WHEN** the unit test `the_hosts_id_for_a_drive_is_the_one_its_accounts_attachment_names` attaches a host to an account that holds a drive
- **THEN** the host's id for that drive is the one its attachment names, and there is none for the drive `local`, for a drive no attachment holds, or where no attachment is read

#### Scenario: A move read again

- **WHEN** flume host does a member's `retry` of a lost code stage over the fakes, and a core built afresh over the same held state and store reads the moves again
- **THEN** the store holds one `MoveAnswered` of the move, and the code stage has one run started since the move

### Requirement: A move of a place another host holds is left to it

flume host SHALL leave a move unanswered where the store holds its place with its work not over and this host holds no document of the place, for the host that holds it.

#### Scenario: A place this host does not hold

- **WHEN** a member's move names a place that the fake drive store holds launched and not ended, and the fake store holds no document of it, and flume host reads the moves over the fakes
- **THEN** it does nothing for the move, and commits no answer of it

### Requirement: flume host learns each move through its store's wait

flume host's lead SHALL do the moves with no answer of each store, one at a time in order of its id, at its start, at each wake of weir-resident's wait on those moves in any of its stores, and at each change it hears. A move that a store brings SHALL wake the wait with no settle and no event in flume's state folder. Where a store's wait cannot be taken, the lead SHALL say so once, take it again at each run, and do the moves meanwhile.

#### Scenario: A move the store brings

- **WHEN** the unit test `a_move_the_store_holds_wakes_the_lead` starts flume host's lead in weir-resident's kit over an open store holding a place whose code stage was read lost, and commits a `MoveMade` `drop` of its question to the open store as its sync would bring it, with no settle asked
- **THEN** the unit waits on the move's answer with weir-resident's `Watch::until` on the kit's paused clock, before the wait's minute, and the store holds the move answered done, and the place ended `dropped`

#### Scenario: A move another drive's store brings

- **WHEN** the unit test `a_move_in_an_attached_drives_store_wakes_the_lead` starts flume host's lead in the kit over the stores of `local` and of one attached drive, the second holding a place whose code stage was read lost, and commits a `MoveMade` `drop` of its question to that store, with no settle asked
- **THEN** the lead wakes before the wait's minute, and the attached drive's store holds the move answered done

### Requirement: A read never acts

A `read` ask's run of flume host's lead SHALL bring the store into line and do no member's move. The lead SHALL answer a read only after each run that a change heard before it calls for, which does the moves.

#### Scenario: A read ask

- **WHEN** the unit test `it_brings_the_store_into_line_at_start_and_after_each_settle` asks a read of the lead's store
- **THEN** the read's run brings the store into line, and does no member's move

### Requirement: A move's record decides its answer

The act's claim SHALL reserve the move in the place's held state, and the act's first write that changes the place SHALL mark it taken. A move taken SHALL be done, with the words of a later refusal of the act, kept with the record, and no act run again. A claim never taken SHALL be let go, and its move answered not done with the act's words, after a restart too. A record SHALL go once the store holds its move's answer. The tidy SHALL keep a document that records a move.

#### Scenario: A restart before the answer

- **WHEN** flume host does a member's `retry` of a lost code stage over the fakes while the store refuses each `MoveAnswered`, and a core built afresh over the same held state and a store that takes it reads the moves again
- **THEN** the move is answered done, the code stage has one run started since the move, and the held state records the move no longer

#### Scenario: An act that refuses after its record

- **WHEN** a member's `answer` to a stop-short whose agent ended is done over the fakes while the terminal opens no agent and the store refuses each `MoveAnswered`, and a core built afresh reads the moves again once the store takes it
- **THEN** the record holds the terminal's words, the move is answered done with them, the store's `QuestionAnswered` names the member, and the record goes

#### Scenario: An act that refuses before it changes the place

- **WHEN** a member's `answer` to a stop-short whose agent is kept open for it is done over the fakes while the terminal sends nothing and the store refuses each `MoveAnswered`, and a core built afresh reads the moves again once the store takes it
- **THEN** the claim is let go, the move is answered not done with the terminal's words, and the store's question holds no answer and still takes `answer`, `retry`, `hold` and `drop`

#### Scenario: A record goes with its answer

- **WHEN** a place records a move whose answer the store refuses, and a move the store does not hold, and the moves are read again, first while the store refuses each answer and then once it takes it
- **THEN** both records stay while the store holds no answer, and only the first goes once the store holds its answer

#### Scenario: A drop's record outlives its tidy

- **WHEN** flume host does a member's `drop` of a place whose code stage was read lost over the fakes while the store refuses each `MoveAnswered`
- **THEN** the place's tidy runs once, its worktree removed and its document moved to the one the tidy keeps, which records the move and stays at the next settle; once the store takes the answer and the moves are read again, the move is answered done and its record goes, and the kept document stands only for pending ends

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
