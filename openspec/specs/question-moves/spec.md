# question-moves Specification

## Purpose
The moves that each question of a place takes, and flume host doing each member's move once, through flume's own acts, and answering it once in flume's store.

## Requirements

### Requirement: A question names the moves it takes now

Each question SHALL name in `moves` the moves it takes now, in the order `answer`, `retry`, `hold`, `drop`: `answer` for a stop-short the place waits on with no answer, and for a decision standing with none given; `retry` for the move the place waits on where it is a retry; `hold` for the move the place waits on, but a stage or a submission on hold; and `drop` for each question that takes another. Every other question SHALL take none.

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
- **THEN** status gives the hold on the waiting move with those words, the place is not stalled five minutes on, and the move is answered done

#### Scenario: A member's drop

- **WHEN** a member's `drop` is made on the question of a lost code stage, and flume host does it over the fakes
- **THEN** the store holds the place ended `dropped`, and the move is answered done

#### Scenario: A drop flume drop refuses

- **WHEN** a member's `drop` is made on the question of a place whose agent is not quiet, and flume host does it over the fakes
- **THEN** the place stays live, and the move is answered not done with the words that `flume drop` unforced answers

### Requirement: A move is done only while its question takes it

Before it acts, flume host SHALL read again the moves that the move's question takes. A move of a question that the store does not hold, of a place whose work is over, that its question takes no longer, or whose words do not fit it, words for `answer` and `hold` and none for `retry` and `drop`, SHALL be answered not done, with the reason, and nothing done.

#### Scenario: A move its question takes no longer

- **WHEN** a member's `retry` is made on the question of a lost code stage after `flume retry` started the stage again, and flume host does it over the fakes
- **THEN** no agent is started, and the move is answered not done, its words naming `retry` and saying that the question takes no move now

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

flume host SHALL answer each move once, by its id, with `MoveAnswered`: the move's id, its place, the place's lease as the store holds it, whether it was done, the act's refusal or the reason where not, the host's id as `host.toml` names it or none, and the time. It SHALL commit the answer once the act has answered and the store is brought into line with what the act did.

#### Scenario: The question's moves before the answer

- **WHEN** a member's `retry` of a lost code stage is done by flume host over the fakes
- **THEN** the fake drive store's log holds the commit of the question's `QuestionAsked` with no move before the commit of the move's `MoveAnswered`

#### Scenario: A move read again

- **WHEN** flume host does a member's `retry` of a lost code stage over the fakes, and a core built afresh over the same held state and store reads the moves again
- **THEN** the store holds one `MoveAnswered` of the move, and the code stage has one run started since the move

### Requirement: A move of a place another host holds is left to it

flume host SHALL leave a move unanswered where the store holds its place with its work not over and this host holds no document of the place, for the host that holds it.

#### Scenario: A place this host does not hold

- **WHEN** a member's move names a place that the fake drive store holds launched and not ended, and the fake store holds no document of it, and flume host reads the moves over the fakes
- **THEN** it does nothing for the move, and commits no answer of it

### Requirement: flume host learns each move through its store's wait

flume host's lead SHALL read the moves with no answer, and do each one at a time in order of its id, at its start, at each wake of weir-resident's wait on those moves in its store, and at each other run of the lead. A move that the store brings SHALL wake the wait with no settle and no event in flume's state folder.

#### Scenario: A move the store brings

- **WHEN** the unit test `a_move_the_store_holds_wakes_the_lead` starts flume host's lead in weir-resident's kit over an open store holding a place whose code stage was read lost, and commits a `MoveMade` `drop` of its question to the open store as its sync would bring it, with no settle asked
- **THEN** the store holds the move answered done, and the place ended `dropped`

### Requirement: A move done is answered done after a restart

Each act that a move runs SHALL record the move's id in the place's held state, in the write by which it first changes the place once past each refusal it makes before acting. flume host SHALL answer a move that the held state records done, done, with no act run again. It SHALL let go of the record of a move whose act refused before it commits the move's answer, and of each move whose answer the store holds. The tidy SHALL keep a place's document while it records a move done.

#### Scenario: A restart before the answer

- **WHEN** flume host does a member's `retry` of a lost code stage over the fakes while the store refuses each `MoveAnswered`, and a core built afresh over the same held state and a store that takes it reads the moves again
- **THEN** the move is answered done, the code stage has one run started since the move, and the held state records the move no longer

#### Scenario: A drop's record outlives its tidy

- **WHEN** flume host does a member's `drop` of a place whose code stage was read lost over the fakes while the store refuses each `MoveAnswered`
- **THEN** the place's worktree is removed and its document stands, recording the move; and once the store takes the answer and the moves are read again, the move is answered done, and the settle after it removes the document

### Requirement: An answer the store refuses is answered again

Where the store refuses a move's answer, flume host SHALL say so in a line, and SHALL answer the move again at its next run.

#### Scenario: A refused answer

- **WHEN** the unit test `a_refused_answer_is_committed_again` has flume host's lead do a member's `retry` of a lost code stage while its store refuses each `MoveAnswered`, and then run again once the store takes it
- **THEN** the first run says the refusal in a line, the second commits the answer done, and the code stage has one run started since the move

### Requirement: A member's answer reaches a stop-short through flume host

A member's `answer` that flume's store holds SHALL reach the stop-short it answers through flume host alone, with no command of flume's asked.

#### Scenario: End to end

- **WHEN** the end-to-end test `a_members_answer_moves_a_stop_short_through_flume_host` launches a fix on a scratch host whose flume host the kit serves, its code stage stops short needing an answer, and a `MoveMade` `answer` of its question with words is committed through flume host's `commit` ask
- **THEN** `flume store --json` gives the move answered done, and the question answered with the move's words by the member and taking no move, and `flume status --json` gives the place no longer waiting on an answer
