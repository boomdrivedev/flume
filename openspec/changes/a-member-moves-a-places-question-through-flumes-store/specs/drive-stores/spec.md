## MODIFIED Requirements

### Requirement: Each change is the events of what differs

For each place the store holds, flume host SHALL commit `QuestionAsked` once for each question the store lacks, and, by its id: `QuestionHeld` and `QuestionAnswered` of a hold and an answer it lacks; `QuestionHoldEnded` where a standing hold stands no more; and `QuestionWordsChanged` and `QuestionMovesChanged` where its words or its moves differ, with no move once its wait moved on. It SHALL commit no launch, end or run, nothing of a place the store lacks, and nothing where all agree.

#### Scenario: One stage's change

- **WHEN** a place's code stage moves from `starting` to `begun` and the core brings the store into line
- **THEN** it commits nothing

#### Scenario: A question asked

- **WHEN** a place's code stage stops short needing an answer, and the core brings the store into line
- **THEN** it commits one `QuestionAsked` for the stop-short, taking `answer`, `retry`, `hold` and `drop`, and nothing else

#### Scenario: A wait that moved on

- **WHEN** a place's code stage read lost is retried by `flume retry`, and the core brings the store into line
- **THEN** it commits one `QuestionMovesChanged` of the lost wait's question, by its id, with no move, and asks no question again

#### Scenario: A readiness that fails again

- **WHEN** a change's first stage waits on a readiness that failed at `install`, the core brings the store into line, a `flume retry` runs readiness again, which fails at `build`, and the core brings the store into line again
- **THEN** the second commits one `QuestionWordsChanged` of the readiness's question, by its id, its words naming `build`, and asks no question again; status and the store agree at each step

#### Scenario: Nothing differs

- **WHEN** the core brings the store into line twice with no write between
- **THEN** the second commits nothing

#### Scenario: A restart

- **WHEN** a core built afresh over the same held state and the same store brings it into line
- **THEN** it commits nothing

#### Scenario: A place the store does not hold

- **WHEN** the core's unit test `the_lead_makes_nothing_for_a_place_the_store_lacks` gives the lead a held place whose id the store holds no launch of
- **THEN** the lead makes no event for it

### Requirement: A place's questions and their answers are kept

Each move a live place waits on its caller for SHALL be one question in the store, a lost agent among them: a stop-short that needs an answer by its end's key, a decision by its id, and any other wait by `wait/<why>/<target>/<since>`. A stall SHALL ask none of its own. Each answer flume took SHALL be kept with its question, with who gave it (`a-persons-decision-is-kept-by-the-tool-that-asks`).

#### Scenario: A stop-short asked and answered

- **WHEN** a stage stops short needing an answer, and the caller answers it, over the fakes, the store brought into line after each
- **THEN** the store first holds the question with its words and no answer, and then holds it with the answer's words and who gave it

#### Scenario: A statechart decision

- **WHEN** a statechart place's decision waits on a person, and `flume answer` answers it
- **THEN** the store holds the decision as a question by its id, and then with its answer

#### Scenario: A lost agent and its stall

- **WHEN** a fix's code stage is read lost over the fakes, the core brings the store into line, and five minutes on the place stalls and the core brings it into line again
- **THEN** the store holds one question of the place, keyed `wait/lost/code/<since>` with the words `lost`, and no other once the place stalled

## ADDED Requirements

### Requirement: A wait's key and words

A wait's key SHALL be its reason as status writes it, its stage or `submission`, and when flume first read it, in seconds. A question's words SHALL be the stop-short's words, the decision's, or, for any other wait, the word that the place's line gives its reason, then `: ` and the wait's own words where it has any, cut at 8,000 characters.

#### Scenario: A hold's words

- **WHEN** a change launched with `--hold code=waiting on the schema card` has its construct deliver over the fakes, and the core brings the store into line
- **THEN** the store holds the question of code's hold with the words `held: waiting on the schema card`

### Requirement: A hold on a wait is its question's hold

A hold on the move a place waits on SHALL be its question's hold in the store, `QuestionHeld`, with its words and who held it: the member whose move held it, or the recipient `flume hold --waiting` acted as. A later hold SHALL replace it. Its lapse, or its end by an act, SHALL be `QuestionHoldEnded`, at the lapse. Status and the store SHALL agree on it. A hold on the waiting move whose words hold more than 8,000 characters SHALL be refused, naming the bound.

#### Scenario: A hold flume hold puts on a wait

- **WHEN** the drive store scenario holds a fix's lost code stage's wait by `flume hold --waiting` with words as `east/ops`, the core brings the store into line, and the hold's bound then passes
- **THEN** the lead commits `QuestionHeld` and `QuestionMovesChanged`, the store's question holds the hold's words and `east/ops`, keeps its own words `lost`, and takes `retry` and `drop`; once the hold lapsed the lead commits `QuestionHoldEnded` and `QuestionMovesChanged`, and the question takes `retry`, `hold` and `drop` again and keeps the hold's words, ended at the lapse; and status and the store agree at each step

#### Scenario: A hold on a stage on hold lapses

- **WHEN** a change launched with code held delivers its construct over the fakes, `flume hold --waiting` holds code's wait for an hour, the core brings the store into line, and the hold lapses
- **THEN** the lead commits `QuestionHeld`, and then `QuestionHoldEnded` alone, and the store's question keeps the hold's words, ended at the lapse, and takes `retry` and `drop` throughout

#### Scenario: A hold's words over the bound

- **WHEN** `flume hold --waiting` holds a fix's lost code stage's wait with words of 8,001 characters, and then with words of 8,000
- **THEN** the first is refused, naming the bound, and puts no hold; the second is taken, and the store's question holds its words whole

### Requirement: A question's id is made once and kept

Each question SHALL hold an id, a UUID version 7 of the time flume first read it and ten bytes of a digest of the place's id and the question's key, and `asked_at`, that time. The lead SHALL take the id and time that the store holds for a question's key, and SHALL make them only for a key that the store lacks (`a-rail-item-is-ordered-by-its-questions-time-ordered-id`).

#### Scenario: Kept as its moves change

- **WHEN** the core's unit test `a_questions_id_is_kept_as_its_moves_change` has the lead commit a stop-short's question, answers the stop-short, has the lead commit again, and then brings the store into line from a core built afresh
- **THEN** the one `QuestionAsked` holds an id, a UUID version 7 whose time is the end's reading; the second run commits `QuestionAnswered` and `QuestionMovesChanged` by that id and asks no question again; and the core built afresh commits nothing

### Requirement: A move's answer and a question's later acts are held against the store

The store SHALL take one answer of each move, and refuse one of a move it does not hold, and a `MoveMade` whose id is another place's move. It SHALL take a question once by its key: a `QuestionAsked` of a key held under its id SHALL commit nothing, and one under another id, or whose id is another question's of any place, SHALL be refused. It SHALL refuse a `QuestionAnswered`, `QuestionHeld` or `QuestionMovesChanged` of a question it does not hold. A refusal SHALL take nothing of its batch.

#### Scenario: A move answered twice and an answer of no move

- **WHEN** the drive store scenario commits a place's launch, a `MoveMade` and its `MoveAnswered` done, then its `MoveAnswered` not done, and then a `MoveAnswered` of a move the store does not hold
- **THEN** the store gives the move answered done, and the last commit is refused, naming the move

#### Scenario: A question asked under two ids

- **WHEN** the drive store scenario commits a place's launch and a `QuestionAsked` of a key, then a `QuestionAsked` of that key under another id, and then one of another key under the first id
- **THEN** each of the last two commits is refused, naming the question, and the store gives the one question under its first id

#### Scenario: Another place's ids

- **WHEN** the drive store scenario commits two places' launches, and a `QuestionAsked` and a `MoveMade` of the first, then a `QuestionAsked` of the second place under the first's question's id, and then a `MoveMade` of the second place under the first's move's id
- **THEN** each of the last two commits is refused, naming the id, over the fake and over the LiveStore profile, and the store gives the second place with no question and no move

#### Scenario: A question's later acts

- **WHEN** the test `each_later_act_on_a_question_is_its_own_event` holds a hold, an answer and a change of moves of a question asked, then the same again, a later hold, and each of the three of a question not asked, against the guard
- **THEN** the first three are taken, the same again commit nothing, the later hold replaces the first, and each of a question not asked is refused, naming the question
