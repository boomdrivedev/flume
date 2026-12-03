# drive-stores Specification

## Purpose
flume's store for each drive that its host serves: flume host leads it, brings it into line with the held state after each change it learns of, and keeps in it what status gives of each place, so status and the store agree for every place on the host.

## Requirements

### Requirement: A host that is not attached serves one drive, local

On a host that is not attached, every place SHALL go to one drive, the host's own, with the id `local`, whose store is `flume_local`, as sluice's is `sluice_local` (`a-host-that-is-not-attached-serves-one-drive-named-local`). The store SHALL have no backend, and nothing of it SHALL leave the host.

#### Scenario: Every place in one store

- **WHEN** places of two repositories are launched over the fakes and the core brings the fake drive store into line
- **THEN** both places are in the store `flume_local`

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens the store, through weir-resident's opening of a tool's store, and every other process SHALL reach it only through flume host's socket, by its `read` and `commit` asks (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`). flume SHALL read a place's launch, its end and its runs from the store, and the rest from its held state.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, naming the socket, and no store's folder is made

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

### Requirement: Each end of a place is kept

Each end of a stage's run whose outcome is `delivered`, `ended-short`, `finished`, `lost` or `never-begun` SHALL be in the store once, as an end of its run by its number, committed by the write that records it. The ends of a submission, of a stall, and of a drop or a done SHALL stay the held state's alone, since their deliveries name them by their keys.

#### Scenario: A delivered stage and a landing

- **WHEN** a fix's code stage delivers and its submission lands over the fakes
- **THEN** the store holds the code stage's run 1 with one end, `delivered`, and the place ended `landed`, and holds no end of the submission

### Requirement: A tidied place keeps its id as its document moves

A place whose document moves to `<location>@<at>` when it is tidied SHALL stay one place of the store, under its id, with its end. While two documents name one id, the lead SHALL follow the one whose phase is furthest on. The store SHALL keep a place after its document goes.

#### Scenario: Tidied with ends pending

- **WHEN** a place whose end waits on a recipient is tidied, and the core brings the store into line
- **THEN** the store holds the place once, under the same id, with its end

#### Scenario: A location launched again

- **WHEN** a place is tidied and removed, a second place is launched at its location, and the core brings the store into line
- **THEN** the store gives the second place under a new id, and still gives the first with its end

### Requirement: flume host brings the store into line at each change it learns of

flume host SHALL bring the store into line once its store is open at its start, after each watch's settle, at each event in flume's state folder and at each `read` ask, one at a time. Each commit refused SHALL be said in a line of its own of flume host's, naming its place, and tried again at the next run.

#### Scenario: A launch heard by flume host

- **WHEN** a place is launched on a scratch host whose flume host the kit serves, and `flume store` is asked
- **THEN** the store holds the place

#### Scenario: A refused commit

- **WHEN** the fake drive store refuses a commit, and the core brings it into line again once it takes commits
- **THEN** the first answer names the refusal, and the second commits what the first did not

### Requirement: Status and the store agree for every place

For every place whose document stands, status and the store SHALL give the same place by its id, with the same name, kind identity, repository, branch, base, why its work is over and its landed commit; the same stages by their names, each with its runs by their numbers and each run's ends by their numbers and outcomes; and the same questions with their answers. Status SHALL give no place that the store lacks.

#### Scenario: Through a place's life over the fakes

- **WHEN** a fix is launched, its code stage starts, stops short, is answered, delivers, and its submission lands, over the fakes, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places

#### Scenario: Through a fix's life on a real host

- **WHEN** the walkthrough `a_fixs_store_agrees_with_status_as_it_lands` asks `flume store --json` and `flume status --json` after each step of a fix until it lands
- **THEN** after each step the two give the same places with the same facts

### Requirement: One refused place holds back no other

A run SHALL commit the events of each place on their own. Where the store refuses a place's commit, the run SHALL go on to the next place, and SHALL answer each refusal, naming its place (`flume-host-brings-flumes-store-into-line-with-the-held-state`).

#### Scenario: A refused place before a good one

- **WHEN** two places are launched over the fakes, and the fake drive store refuses the commit of the first in order of their ids
- **THEN** the run answers the refusal, naming the first place, and commits the second, which the store then holds

### Requirement: A launch commits its place before it makes anything

A launch SHALL commit `PlaceLaunched` before it writes the place's first document and before it makes the place's worktree. The event SHALL hold the place's id, its lease, name, kind identity, repository, branch, base and the launch's time. Where the store refuses the commit, flume SHALL refuse the launch with the store's words, and SHALL write and make nothing (`an-act-is-done-only-after-its-event-is-committed`, `a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: A launch

- **WHEN** a place is launched over the fakes
- **THEN** the fake drive store's log holds the commit of `PlaceLaunched` before the fake store's first write of the place and before the fake place's make

#### Scenario: A launch the store refuses

- **WHEN** a place is launched over the fakes while the fake drive store refuses every commit
- **THEN** the launch is refused with the store's words, the fake store holds no document of the place, and the fake place made nothing

### Requirement: A launch that makes no place ends refused

A launch that committed its `PlaceLaunched` and then makes no place SHALL commit `PlaceEnded` `refused` before it removes the place's document: where its first document finds the place standing; where the place seam cannot make its worktree or a standing role's checkouts; where the merge queue will not open a base place's branch; and where a settle undoes a launch whose command is gone, which SHALL remove nothing while the store refuses the end.

#### Scenario: A make that is refused

- **WHEN** the fake place refuses the make of a launched place's worktree
- **THEN** the store holds the place ended `refused`, the launch is refused naming why, and the fake store holds no document of the place

#### Scenario: A launch whose command is gone

- **WHEN** a settle over the fakes undoes a place, a base place and a standing role, each left making by a launching command that is gone, in the engine's scenarios `a_launch_that_died`, `a_launch_that_died_while_making` and `the_waking_command_gone`
- **THEN** the fake drive store holds each place ended `refused`, and the fake store holds no document of it

### Requirement: A drop or a done commits its end before it acts

A drop or a done of a live place SHALL commit `PlaceEnded` with its word before flume ends the place's agent. A drop or a done that flume refuses before it acts, as an agent not quiet and not forced, SHALL commit nothing. Where the store refuses the commit, flume SHALL end no agent and SHALL answer the store's words (`a-drop-or-a-done-makes-the-work-over`).

#### Scenario: A drop

- **WHEN** a live place is dropped over the fakes
- **THEN** the fake drive store's log holds the commit of `PlaceEnded` `dropped` before the fake agent's close, and the store holds the place ended `dropped`

#### Scenario: A drop of an agent that is not quiet

- **WHEN** a live place whose agent is not quiet is dropped, unforced, over the fakes
- **THEN** the drop is refused, and the fake drive store logs no commit of `PlaceEnded`

### Requirement: A landing and a role's run commit their end when flume reads it

Where flume reads that a live place's submission landed, it SHALL commit `PlaceEnded` `landed` with the landed commit before it writes the place over. Where flume reads that a role's run is done, it SHALL commit `PlaceEnded` `done` before it writes the run over. Where the store refuses the commit, the place SHALL stay live, and the next settle SHALL read it again (`a-landed-submission-makes-the-work-over-and-flume-tidies-the-place-itself`, `flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A landing

- **WHEN** a fix's submission lands over the fakes
- **THEN** the store holds the place ended `landed` with the commit that landed, and status reads the place landed with that commit

#### Scenario: A landing the store refuses

- **WHEN** a fix's submission lands over the fakes while the fake drive store refuses every commit, and then a settle runs once the store takes commits again
- **THEN** after the first settle the place is still live, and after the second the store holds it ended `landed`

### Requirement: A repeated commit commits nothing

The store SHALL hold each event of a place's launch or end against the places it holds before it commits it. A `PlaceLaunched` of a place it holds with the same facts, its time aside, or a `PlaceEnded` of a place ended with the same outcome and commit, SHALL commit nothing (`every-act-of-flume-is-safe-to-repeat`, `each-leased-event-names-its-lease-and-each-act-runs-once`).

#### Scenario: A drop repeated

- **WHEN** a live place is dropped over the fakes and the drop is repeated
- **THEN** the fake drive store holds one `PlaceEnded` of the place

### Requirement: A commit that contradicts the store is refused

A `PlaceLaunched` that differs from the launch of a place the store holds, a `PlaceEnded` that differs from its end, and a `PlaceEnded` of a place the store does not hold SHALL be refused, naming the place, and the store SHALL commit nothing of that batch.

#### Scenario: A done after a drop

- **WHEN** the drive store scenario commits `PlaceEnded` `done` for a place that the store holds ended `dropped`
- **THEN** the commit is refused, naming the place, and the store still gives the place ended `dropped`

### Requirement: flume host opens its store before it serves

flume host SHALL take its lock, open flume's store, and only then bind its socket, so no ask reaches it before its store is open. A store that does not open SHALL refuse flume host's start, naming why, with no socket bound, and the host's service manager starts it again (`one-resident-per-tool`, `the-service-manager-starts-each-resident`, `reads-go-through-the-resident`).

#### Scenario: A commit at once

- **WHEN** the unit test `a_commit_asked_at_once_after_flume_host_serves` starts flume host in the kit and, as soon as it serves, asks a commit of a place's `PlaceLaunched` on its socket
- **THEN** the store takes the event, and a read of the place gives it

#### Scenario: A store held by another opening

- **WHEN** the unit test `a_store_that_does_not_open_refuses_flume_hosts_start` starts flume host in the kit while another opening holds its store's folder
- **THEN** flume host's start is refused, its words naming the folder, and no socket is bound

### Requirement: A start commits its run before its agent opens

A start of a stage's run SHALL commit `StageStarted`, with a `run_id` it makes, before it writes the start and before flume opens the run's agent. A resume of a hibernated run goes on with that run, and SHALL commit no `StageStarted` (`an-act-is-done-only-after-its-event-is-committed`, `a-resume-goes-on-with-the-hibernating-stages-own-session`).

#### Scenario: A start

- **WHEN** a fix's code stage starts over the fakes
- **THEN** the fake drive store's log holds the commit of `StageStarted` of the code stage's run 1 before the fake store's write of the start and before the fake terminal's open, and the store holds the code stage with that run

#### Scenario: A resume

- **WHEN** a hibernated stage of a place is resumed over the fakes
- **THEN** the store holds one run of the stage

### Requirement: A start the store refuses waits for the next settle

Where the store refuses a start's `StageStarted`, flume SHALL write no start and open nothing, SHALL answer the store's words, and SHALL write the stage waiting to start with its words kept, whichever act started it. The next settle SHALL start the stage (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A start the store refuses

- **WHEN** a retry starts a fix's held code stage over the fakes while the fake drive store refuses every commit, and then a settle runs once the store takes commits again
- **THEN** the retry answers the store's words, the fake terminal opens nothing, and the code stage waits to start; after the settle the fake terminal has opened its agent and the store holds the code stage's run 1

#### Scenario: A start the store refuses, whichever act started it

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted`, a fix launches, a fix's failed submission starts its fix round, an end wakes a standing role, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal the stage waits to start, current, with nothing opened; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words

### Requirement: A run's end is committed before the write that records it

Where a write records an end of a run whose outcome is one of the five, flume SHALL first commit `StageEnded`, naming the run's id as the store holds it, and the end's number, one past the ends of the run that the held state records. Where the store refuses, or holds no run of that stage and number, flume SHALL write nothing, and the next settle SHALL read the end again. A stuck end SHALL commit nothing (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: An end

- **WHEN** a fix's code stage delivers over the fakes
- **THEN** the fake drive store's log holds the commit of `StageEnded` `delivered`, end 1 of the code stage's run 1, before the fake store's write that records the end

#### Scenario: A run that stops short twice

- **WHEN** a stage stops short needing an answer, is answered, and stops short again, over the fakes
- **THEN** the store holds the stage's run with two ends, each `ended-short`, numbered 1 and 2

#### Scenario: An end the store refuses

- **WHEN** a fix's code stage delivers over the fakes while the fake drive store refuses every commit, and then a settle runs once it takes commits again
- **THEN** after the first settle the held state records no end of the stage, and after the second the store holds the end and the held state records it

### Requirement: A repeated run or end commits nothing

A `StageStarted` whose place, stage and run the store holds SHALL commit nothing, whatever its `run_id`. A `StageEnded` whose `run_id` and `end` the store holds SHALL commit nothing, whatever its outcome. So two processes that read one end at once commit it once (`every-act-of-flume-is-safe-to-repeat`, `each-leased-event-names-its-lease-and-each-act-runs-once`).

#### Scenario: A run and an end committed twice

- **WHEN** the drive store scenario commits a run's `StageStarted` twice under two ids, and its `StageEnded` twice
- **THEN** the store holds the run once, under the first id, with one end

#### Scenario: Two settles of one end

- **WHEN** two engines over one fake store and one fake drive store settle a place whose code stage delivered, the second settling in full before the first's write
- **THEN** the store holds one end of the run, and the held state records the end once

### Requirement: A run or an end out of turn is refused

A `StageStarted` of a place the store does not hold, or whose run is not one past the stage's last, SHALL be refused, naming the place, the stage and the run. A `StageEnded` whose `run_id` the store does not hold, or whose end is not one past the run's last, SHALL be refused, naming the run. The store SHALL commit nothing of that batch.

#### Scenario: A run skipped and an end of no run

- **WHEN** the drive store scenario commits run 3 of a stage whose last run is 1, and then an end of a run the store does not hold
- **THEN** each commit is refused, naming the run, and the store still gives the stage with its one run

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
