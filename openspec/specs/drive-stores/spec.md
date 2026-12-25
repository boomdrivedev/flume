# drive-stores Specification

## Purpose
flume's store for each drive that its host serves: flume host leads it, brings it into line with the held state after each change it learns of, and keeps in it what status gives of each place, so status and the store agree for every place on the host.

## Requirements

### Requirement: A host that is not attached serves one drive, local

On a host that is not attached, every place SHALL go to one drive, the host's own, with the id `local`, whose store is `flume_local`, as sluice's is `sluice_local` (`a-host-that-is-not-attached-serves-one-drive-named-local`). A launch that names a drive there SHALL give its place `local` too. The store SHALL have no backend, and nothing of it SHALL leave the host.

#### Scenario: Every place in one store

- **WHEN** places of two repositories are launched over the fakes, one naming a drive, on a fake host whose attachments name no drive, and the core brings the fake stores into line
- **THEN** both places are in the store `flume_local`, and no other fake store holds an event

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens a drive's store, through weir-resident. Every other process SHALL reach each store only through flume host's socket, by `place`, `places`, `commit` and `deliveries` asks that name the drive (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`). flume SHALL read a place's launch, end and runs from its drive's store, and the rest from its held state.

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

flume host SHALL bring each store into line with the held places of its drive once its stores are open at its start, after each watch's settle, at each event in flume's state folder and at each `read` ask, one run at a time, each store in order of its drive's id. Each commit refused SHALL be said in a line of its own of flume host's, naming its store and its place, and tried again at the next run.

#### Scenario: A launch heard by flume host

- **WHEN** a place is launched on a scratch host whose flume host the kit serves, and `flume store` is asked
- **THEN** the store `flume_local` holds the place

#### Scenario: A refused commit

- **WHEN** the fake drive store refuses a commit, and the core brings it into line again once it takes commits
- **THEN** the first answer names the refusal, and the second commits what the first did not

#### Scenario: Each drive's places

- **WHEN** a place of an attached drive and a place of `local` each wait on an answer over the fakes, and the core brings each fake store into line
- **THEN** each question is in the fake store of its own place's drive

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

flume host SHALL take its lock, open its store of the host and the store of each drive that it serves, and only then bind its socket, so no ask reaches it before its stores are open. Its store of the host that does not open SHALL refuse flume host's start, naming why, with no socket bound, and the host's service manager starts it again (`flume-host-opens-its-store-before-it-binds-its-socket`, `one-resident-per-tool`, `the-service-manager-starts-each-resident`).

#### Scenario: A commit at once

- **WHEN** the unit test `a_commit_asked_at_once_after_flume_host_serves` starts flume host in the kit and, as soon as it serves, asks a commit of a place's `PlaceLaunched` naming `local` on its socket
- **THEN** the store takes the event, and a read of the place naming `local` gives it

#### Scenario: A store held by another opening

- **WHEN** the unit test `a_store_of_the_host_that_does_not_open_refuses_flume_hosts_start` starts flume host in the kit while another opening holds the folder of the store of the host, `flume_host`
- **THEN** flume host's start is refused, its words naming the folder, and no socket is bound

#### Scenario: Two drives end to end

- **WHEN** the binary test `two_drives_places_go_to_their_own_stores` writes one account's `host.toml` that names one drive, at an origin where nothing answers, on a scratch host whose flume host runs, and runs `flume launch --drive <the drive>` and a launch with no drive
- **THEN** `flume store --json` gives the drive's store holding the first place alone and `flume_local` holding the second alone, and `flume status --json` gives each place's drive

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

- **WHEN** a retry starts a fix's held code stage over the fakes while the fake drive store refuses each commit of `StageStarted`, and then a settle runs once the store takes commits again
- **THEN** the retry answers the store's words, the fake terminal opens nothing, and the code stage waits to start; after the settle the fake terminal has opened its agent and the store holds the code stage's run 1

#### Scenario: A start the store refuses, whichever act started it

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted`, a fix launches, a fix's failed submission starts its fix round, an end wakes a standing role, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal the stage waits to start, current, with nothing opened; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words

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

### Requirement: A place goes to the store of its drive

flume SHALL commit each event of a place in the store of the place's drive, `flume_<drive>`, and SHALL read the place from that store alone: its launch, its end, its runs, its questions and its members' moves (`a-places-drive-is-the-one-its-launch-names`, `a-store-of-a-drive-is-named-by-its-store-and-its-drive`).

#### Scenario: Two places of two drives

- **WHEN** a place is launched over the fakes naming a drive that the fake host's attachments name, a second is launched naming none, and each code stage starts
- **THEN** the fake store of the first drive holds the first place with its run and nothing of the second, and the fake store of `local` holds the second place with its run and nothing of the first

#### Scenario: An end goes to its place's drive

- **WHEN** the place of an attached drive is dropped over the fakes
- **THEN** its `PlaceEnded` is in the fake store of its drive, and the fake store of `local` holds no event of it

#### Scenario: Status joins each place with its own store

- **WHEN** status is asked over the fakes of a place of an attached drive and a place of `local`
- **THEN** each place is joined with its launch from the store of its own drive

### Requirement: flume host serves each drive that an attachment or a held place names

flume host SHALL serve the drive `local`, each drive that an attachment of the host names, and each drive that a held place's document names, with one store for each (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`). It SHALL learn its drives from the attachments and the places alone, and SHALL read no folder's name for a drive. Each store SHALL stay open until flume host stops, but where the attachments give it another sync, when flume host opens it again at once.

#### Scenario: The stores at the start

- **WHEN** the unit test `flume_host_opens_the_store_of_each_drive_it_serves` opens flume host's stores through its lead in weir-resident's kit, with a scratch accounts folder whose `host.toml` names one drive, and a held place of a second drive that no attachment names
- **THEN** the lead serves `local`, the attached drive and the second drive, and the store of each is open, in order of their ids

### Requirement: A drive attached after flume host starts opens at the ask that names it

An ask that names a drive whose store is not open SHALL make flume host read the attachments again, and open the drive's store where an attachment names the drive. Where none names it, flume host SHALL refuse the ask, naming the drive, and open no store.

#### Scenario: An attach while flume host runs

- **WHEN** the unit test `a_drive_attached_after_the_start_opens_at_the_ask_that_names_it` leads flume host's stores in the kit with no attachment, then writes a `host.toml` that names a drive, asks the lead to open that drive's store, as an ask that names the drive asks it, and commits a place's `PlaceLaunched` there
- **THEN** the lead opens the drive's store, the store takes the event, and a read of the place gives it

#### Scenario: A drive no attachment names

- **WHEN** the same unit test asks the lead to open the store of a drive that no attachment and no held place names
- **THEN** the answer is the words naming the drive, and no store's folder is made for it

### Requirement: The store of a drive syncs through its account's host.toml

flume host SHALL open the store of a drive other than `local` with the first `host.toml`, by the accounts' ids, that reads and names the drive. It syncs with the cloud at that file's origin where the file lists flume's store among the drive's stores, and else has no backend, as weir-resident gives it. The drive `local` SHALL read no file (`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: Two accounts

- **WHEN** the unit test `a_drives_store_takes_the_first_accounts_host_toml_that_names_it` gives two accounts' `host.toml` files, the second in order naming the drive, and a key store in memory
- **THEN** the drive's opening takes the second account's file, and the opening of `local` takes none

#### Scenario: A file that does not read

- **WHEN** the same unit test gives a `host.toml` that does not read beside one that reads and names another drive, and asks the opening of a drive that neither names
- **THEN** the opening is refused, its words naming the file that does not read

#### Scenario: A drive whose file lists not flume's store

- **WHEN** the unit test `a_drives_store_syncs_only_where_its_drive_lists_flumes_store` gives one account's `host.toml` naming a drive whose stores are `flume` and `timber`, one whose stores are `timber` alone, and one with none
- **THEN** the first drive's opening takes the file with the cloud at its origin as its backend, and each other drive's takes the file with no backend

### Requirement: A reading of every place asks each store for its documents' places alone

A reading of every place SHALL ask the store of each drive that a document names once, for the places of the traces that the drive's documents name, and for no other place that the store holds. The held states that it gives SHALL be those that a reading of each whole store gives. flume SHALL keep no such reading for a later ask (`status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: Five that stand among fifty that ended

- **WHEN** the unit test `a_reading_of_every_place_asks_for_the_documents_places_alone` reads every place over a fake store that holds 50 places that ended, with no document, and 5 that stand
- **THEN** the fake store logs one read, of the 5 places' ids, and the reading gives the 5

#### Scenario: The same held states

- **WHEN** the unit test `a_reading_by_ids_gives_what_a_reading_of_whole_stores_gives` reads places of each phase in two drives, beside one whose drive's store cannot be read, one whose store holds no launch of it and one whose document names no trace
- **THEN** the reading equals, version for version and field for field, the join of the documents with each whole store that can be read

### Requirement: A command asks flume host for the places of some ids alone

A command, which reads through flume host's socket, SHALL read the places of some ids by the socket's `places-of` ask and the moves with no answer by its `unanswered` ask, so an answer does not grow with the places that ended. Where flume host refuses the ask as one it does not know, the command SHALL ask `places` and take them from its answer. Any other refusal SHALL stand (`each-command-of-flume-asks-flume-host`).

#### Scenario: Through the socket

- **WHEN** the unit test `the_socket_drive_reads_the_places_of_some_ids` reads one of the two places of a store by its id through flume host's socket
- **THEN** it gets what the store itself gives for that id, and the store is asked for every place no time

#### Scenario: One place among many that ended

- **WHEN** the unit test `the_answer_for_one_place_does_not_grow_with_the_ended_ones` reads one place by its id through flume host's socket, over a store that holds no other and again once it holds 200 more that ended
- **THEN** flume host sends the same number of bytes both times

#### Scenario: A flume host that knows neither ask

- **WHEN** the unit test `a_host_that_knows_neither_ask_still_gets_the_client_its_answer` reads the places of some ids and the moves with no answer from a stand-in flume host that knows the `places` ask alone
- **THEN** each is refused, `places` is asked after it, and each answer is right

### Requirement: One run reads each store once

One run of flume host's SHALL read each store's places once, and every place's document once, and split the places by their drive.

#### Scenario: One run reads each store once

- **WHEN** a place of an attached drive and a place of `local` each wait on an answer over the fakes, and the core brings both fake stores into line in one run
- **THEN** the run commits each place's question, and reads each fake store's places once

### Requirement: A drive's store that does not open holds back no other

The store of a drive, `local`'s among them, that does not open SHALL stay closed with its words, and SHALL hold back no other store. flume host SHALL open it again at each run of the lead and at each ask that names its drive (`places-are-independent`, `flume-host-opens-its-store-before-it-binds-its-socket`).

#### Scenario: A store that does not open holds back no other

- **WHEN** the unit test `a_drives_store_that_does_not_open_holds_back_no_other` opens flume host's stores through its lead over a held place of a drive, while the one `host.toml` does not read, and then removes the file
- **THEN** the store of `local` opens and the drive's store stays closed, the lead's words and its document name the drive's store and the file, a read of the drive's store is refused naming the drive, and the run after the file goes opens the drive's store

#### Scenario: The store of local held by another opening

- **WHEN** the unit test `the_store_of_local_that_does_not_open_holds_back_no_other` starts flume host in the kit while another opening holds the folder of `flume_local`, and asks a commit of a message's `v4.Delivery` naming `host` on its socket
- **THEN** flume host binds its socket, its `read` document names `flume_local` closed with words naming the folder, and the store of the host takes the event

### Requirement: A drive's sync follows its host.toml with no restart

At each run of its lead, and at each ask that names a drive, flume host SHALL read the accounts' `host.toml` files again, and SHALL open a store again, with its events, where they give it another `host.toml` or another backend than it opened with. So a drive's sync stops once no `host.toml` names the drive, and starts once one does, with no restart. A store whose file and backend are unchanged SHALL stay as it is (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: A host.toml moved aside, then written again

- **WHEN** the unit test `a_drives_sync_follows_its_host_toml_with_no_restart` leads flume host's stores in weir-resident's kit with one `host.toml` that names a drive, commits a place's `PlaceLaunched` in the drive's store, moves the file aside and runs the lead, puts the file back and runs the lead, runs the lead again, then moves the file aside and asks the lead to open the drive's store, as an ask that names the drive asks it
- **THEN** the store syncs with the cloud at the file's origin at the start, has no backend after the first move, syncs at that origin again once the file is back, and has no backend after the ask, all under one lead; a read of the place gives it after each opening, and the run with nothing changed leaves the same store open

### Requirement: A run's end is committed as StageEnded before the write that records it

Where a write records an end of a run whose outcome is one of the five, or `failed`, flume SHALL first commit `StageEnded`, naming the run's id as the store holds it, and the end's number, one past the ends of the run that the held state records; a `failed` end SHALL be committed as `v2.StageEnded` and every other as `v1.StageEnded`. A stuck end SHALL commit nothing (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: An end

- **WHEN** a fix's code stage delivers over the fakes
- **THEN** the fake drive store's log holds the commit of `StageEnded` `delivered`, end 1 of the code stage's run 1, before the fake store's write that records the end

#### Scenario: A run that stops short twice

- **WHEN** a stage stops short needing an answer, is answered, and stops short again, over the fakes
- **THEN** the store holds the stage's run with two ends, each `ended-short`, numbered 1 and 2

#### Scenario: A failed run

- **WHEN** update@1's move exits 2 over the fakes
- **THEN** the fake drive store's log holds the commit of `v2.StageEnded` `failed`, end 1 of `main.move#1/1`'s run 1, before the fake store's write that records the end, and the store's facts and status both give the run's end `failed`

### Requirement: A run's end the store does not take is not written and is read again

Where the store refuses the commit of a run's end, or holds no run of that stage and number, flume SHALL write nothing, and the next settle SHALL read the end again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: An end the store refuses

- **WHEN** a fix's code stage delivers over the fakes while the fake drive store refuses every commit, and then a settle runs once it takes commits again
- **THEN** after the first settle the held state records no end of the stage, and after the second the store holds the end and the held state records it

### Requirement: A launch holds its place's stream and priority

A launch SHALL commit `v3.PlaceLaunched`, holding the place's stream and its priority as the launch fixes them, whoever launched it: planning's offer, a caller on the host or a role's run (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A caller's launch and a role's run

- **WHEN** over the fakes, a fix is launched in the stream `work` at priority 5, and a standing role's run is woken
- **THEN** the fake drive store's log holds the commit of `v3.PlaceLaunched` of each before the fake store's first write of its place, and the store gives the fix the stream `work` and the priority 5, and the role's run the stream and priority that status gives it

### Requirement: A change of priority is committed before it is written

A caller's change of a live place's priority SHALL commit `PlacePriorityChanged`, with the new priority and the time flume took it, before flume writes it. Where the store refuses, flume SHALL write nothing and refuse the change with the store's words. A priority equal to the place's SHALL commit nothing (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A priority raised

- **WHEN** over the fakes, a caller raises a live fix's priority from 0 to 7, and then sets it to 7 again
- **THEN** the fake drive store's log holds one commit of `PlacePriorityChanged` 7, before the fake store's write of the priority, and the store and status give the place the priority 7

#### Scenario: A priority the store refuses

- **WHEN** over the fakes, the fake drive store refusing every commit, a caller raises a live fix's priority from 0 to 7
- **THEN** the change is refused with the store's words, and status gives the place the priority 0

### Requirement: A wait for room begins in the store with the write that makes it

A write that leaves a stage of a live or making place waiting for room, whose wait the store does not hold open, SHALL first commit `RoomWaitBegan`, with the stage and the time the stage came to wait (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A stage that comes to wait

- **WHEN** over the fakes, on a host of one agent, a fix runs and a second fix is launched
- **THEN** the fake drive store's log holds the commit of `RoomWaitBegan` of the second fix's code stage before the fake store's write of its wait, its time is the `since` that status gives the stage, and the store gives the stage's wait open

### Requirement: A wait for room ends in the store with the write that ends it

Where the store holds a stage's wait open, the write that leaves the stage waiting for room no more SHALL first commit `RoomWaitEnded`, with the stage and the write's time, whether the stage started, was held, its place's work is over, or it left the wait otherwise. A stage that waits again SHALL begin a new wait with its own time.

#### Scenario: A wait that ends in a start

- **WHEN** over the fakes, on a host of one agent, a second fix's code stage waits for room, and the first fix lands
- **THEN** the fake drive store's log holds the commits of the second fix's `StageStarted` and of `RoomWaitEnded` of its code stage before the fake store's write of the start, and the store gives the stage's one wait ended

#### Scenario: A wait that ends in a hold, and a wait again

- **WHEN** over the fakes, on a full host, a caller holds a code stage that waits for room, and then retries it, so it waits again
- **THEN** the store gives the stage two waits, the first ended at the hold's time, the second open, begun at the retry's time

#### Scenario: A wait that ends with its place

- **WHEN** over the fakes, on a full host, a caller drops a fix whose code stage waits for room
- **THEN** the store gives the place ended `dropped` and the stage's wait ended

### Requirement: A wait the store does not take is not written

Where the store refuses the commit of a wait's begin or end, flume SHALL write nothing of that write, and the next settle SHALL read the wait again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A begin the store refuses

- **WHEN** over the fakes, on a host of one agent whose fake drive store refuses each commit that holds `v3.RoomWaitBegan`, a fix runs and a second fix is launched, and then a settle runs once the store takes those commits again
- **THEN** after the launch the store holds no wait of the second fix's code stage, and after the settle the store gives its wait open and status gives the stage waiting for room

### Requirement: A repeated wait or change of priority commits nothing

The store SHALL take `RoomWaitBegan` of a stage whose wait stands open, `RoomWaitEnded` of a stage with no wait open, and `PlacePriorityChanged` of the priority its place holds now as repeats, whatever their time, and SHALL commit nothing of them (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: Each committed twice

- **WHEN** the drive store scenario commits a place's `v3.PlaceLaunched` at priority 5, `RoomWaitBegan` of its code stage twice at two times, `RoomWaitEnded` of it twice, `PlacePriorityChanged` 5, and `PlacePriorityChanged` 7 twice
- **THEN** the store gives one wait of the code stage, begun at the first begin's time and ended at the first end's, and the place's priority 7, and its event log holds one `PlacePriorityChanged`

### Requirement: A wait or a change of priority out of turn is refused

A `RoomWaitBegan` of a place the store does not hold, or holds ended, and a `RoomWaitEnded` or `PlacePriorityChanged` of a place it does not hold, SHALL be refused, naming the place, and the store SHALL commit nothing of that batch.

#### Scenario: A wait of no place and of an ended place

- **WHEN** the drive store scenario commits `RoomWaitBegan` of a place the store does not hold, and then a batch of a launched place's `PlaceEnded` and `RoomWaitBegan`
- **THEN** each commit is refused, naming its place, and the store gives the launched place with no end and no wait

### Requirement: A place's end ends its open waits

A `PlaceEnded` SHALL end each wait of its place that the store holds open, at the end's time, so no wait outlives its place (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: Two waits and an end

- **WHEN** the drive store scenario commits a place's `v3.PlaceLaunched`, `RoomWaitBegan` of two stages, `RoomWaitEnded` of the first, and the place's `PlaceEnded`
- **THEN** the store gives the first wait ended at its own end's time and the second ended at the place's end's time

### Requirement: An end's delivery is committed with the write that records the end

Each write of a place's held state SHALL commit, in one batch with the run ends it records and before the write, a `v4.Delivery` for each end with recipients whose delivery the held state does not mark recorded, and the write SHALL mark it. Where the store refuses, flume SHALL write nothing, and the next settle SHALL read the end again (`a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone`).

#### Scenario: A code end and its delivery

- **WHEN** a fix's code stage delivers over the fakes for `ops`
- **THEN** the fake drive store's log holds one commit of `v1.StageEnded` and then `v4.Delivery` under the end's delivery key, before the fake store's write that records the end, and the end reads its delivery recorded

#### Scenario: A landing's delivery

- **WHEN** the merge queue gives a fix's submission landed over the fakes
- **THEN** the write that records the landing commits its `v4.Delivery` before it, and no event of the run

#### Scenario: A delivery the store refuses

- **WHEN** a fix's code stage delivers over the fakes while the fake drive store refuses every commit of version 4, and then a settle runs once it takes them again
- **THEN** after the first settle the held state records no end of the stage, and after the second the store holds the end's `v4.Delivery` and the held state records the end

### Requirement: A delivery under a key the store holds is not committed again

flume SHALL commit no `v4.Delivery` under a key whose delivery the store of its drive holds, as weir's record answers it; where two commits under one key both reach the store, the first in its order SHALL stand (`a-delivery-is-recorded-once-per-key-and-never-changes`).

#### Scenario: A write read again after a moved version

- **WHEN** a write that records a fix's code end commits its delivery, finds its version moved, and is made again
- **THEN** the fake drive store holds one `v4.Delivery` under the end's key

### Requirement: A live control's answer is held against the store

The store SHALL take one answer of a stream's control from each host, by the host's id or none, and one answer of a place's control, from any host. An answer the store holds SHALL commit nothing. The store SHALL refuse an answer of a control it does not hold, naming the control. A refusal SHALL take nothing of its batch.

#### Scenario: Answers of a stream's control and a place's

- **WHEN** the drive store scenario commits a `pause`, its answer done naming `hst-a`, its answer naming `hst-b`, and its answer not done naming `hst-a` again; then a `reprioritise`, its answer done naming `hst-a`, and its answer naming `hst-b`; then an answer of a control the store does not hold
- **THEN** the store gives the pause with the two first answers, and the reprioritise with its first answer alone; and the last commit is refused, naming the control, over the fake and over the LiveStore profile

### Requirement: Status and the store agree on a place's stream, priority and waits

For every place whose document stands and whose launch the store holds in version 3, status and the store SHALL give the same stream, the stream of its newest move that a host answered done, else the one its launch fixed, the same priority, and the same stages that wait for room now (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: Through a waiting place's life over the fakes

- **WHEN** over the fakes, on a host of one agent, a second fix waits for room, a caller raises its priority, and the first fix lands so the second's code stage starts, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places, their streams, priorities and open waits among them

#### Scenario: Through a move over the fakes

- **WHEN** the engine scenario `through_a_move_over_the_fakes`, on a host declaring `work` and `personal`, launches a fix in `work`, and a live control moves it to `personal`, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places; after the move both give the fix the stream `personal`, and the store's launch of it keeps `work`

### Requirement: The store gives the offers its sync brought from every writer

A drive's store SHALL give flume host the offers, takes and declines of every writer that its sync brought, planning's and each host's, as well as its own, so every host of the drive reads one order of takes (`a-launch-is-offered-only-to-hosts-that-can-take-it`, `a-reader-keeps-its-own-position`).

#### Scenario: Another host's take beside the host's own

- **WHEN** the engine scenario `the_store_gives_every_writers_takes` brings planning's offer and another host's take of its lease, and the host's own take of it settles after them
- **THEN** the store's offers give both takes of the lease in that order, the other host's first

### Requirement: flume host gives a reader each launch and end past a number

`flume launches --after <number>` SHALL give each `PlaceLaunched` and `PlaceEnded` that a drive's store holds past that number in its settled order, every writer's, in that order, each with its number, its place and its event's facts, and the number of the last event it read, or the number given where it read none. It SHALL record nothing: no event, no hand-over, no position and no document (`a-reader-keeps-its-own-position`, `reads-go-through-the-resident`).

#### Scenario: Read twice

- **WHEN** over the fakes, a fix A is launched, its code delivers for `ops` and it is dropped, `flume launches` reads after 0, then a fix B is launched and `flume launches` reads after the first read's last number
- **THEN** the first read gives A's launch with its branch and base, then A's end `dropped` with no commit, each with the number that the fake store gave its event, the numbers rising, no run and no delivery among them, and the end's number as its last; the second gives B's launch alone, with its number as its last; and the fake store took no commit for either read

#### Scenario: Another writer's launch, and the host's own before it settles

- **WHEN** over the fakes, the store of `local` takes a place's launch as another host's copy, then holds its settling while a fix is launched, `flume launches` reads after 0, the store settles, and `flume launches` reads after 0 again
- **THEN** the first read gives the other host's launch alone; the second gives it and then the fix's launch, numbered after it

#### Scenario: Nothing past the number

- **WHEN** over the fakes, `flume launches` reads after the last number of a read that gave every launch and end of the store
- **THEN** it gives none, and its last number is the number given

### Requirement: A read of launches and ends names its drive

`flume launches` SHALL read the store of the drive that `--drive` names, or of the host's one drive where it names none. It SHALL be refused naming `--drive` and each drive where it names none on a host that serves more than one, and refused saying why where the store cannot be read, writing nothing (`a-reader-keeps-its-own-position`).

#### Scenario: Two drives

- **WHEN** over the fakes, on a host that serves `local` and an attached drive whose store holds a fix's launch, `flume launches --after 0` runs naming no drive, then naming the attached drive
- **THEN** the first is refused naming `--drive`, `local` and the attached drive; the second gives the fix's launch, and names the attached drive as the drive it read

#### Scenario: A store that cannot be read

- **WHEN** over the fakes, the store of `local` holds a fix's launch and cannot be read, and `flume launches --after 0` runs
- **THEN** it is refused naming why the store cannot be read, and the store took no commit

### Requirement: flume's store of the host belongs to no drive

flume host SHALL keep one store of the host, `flume_host`, which belongs to no drive: opened with `host` in the place of a drive's id, it SHALL read no `host.toml`, have no backend and never sync, and SHALL stay open until flume host stops (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`, `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: The store of the host on an attached host

- **WHEN** the unit test `the_store_of_the_host_reads_no_host_toml` leads flume host's stores in weir-resident's kit with an account's `host.toml` that names the drive `d1`, beside a `host.toml` that does not read, and commits a message's `v4.Delivery` to the store of the host
- **THEN** the store of the host is open with no backend, its folder is `stores/flume_host/` of the data folder, it holds the delivery, the store of `d1` syncs with the cloud at the first file's origin, and `d1`'s store holds no event of the message

### Requirement: flume host serves no drive named host

flume host SHALL serve no drive whose id is `host`, whether an attachment or a held place's document names it, and SHALL open no drive's store for it, since `flume_host` names the store of the host (`a-store-of-a-drive-is-named-by-its-store-and-its-drive`, `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: A drive named host

- **WHEN** the unit test `flume_host_serves_no_drive_named_host` leads flume host's stores in the kit with an account's `host.toml` that names the drives `d1` and `host`, and a held place whose document names the drive `host`
- **THEN** the lead serves `local` and `d1` alone, the one store `flume_host` open is the store of the host with no backend, and an ask that names the drive `host` reaches the store of the host and opens no other store

### Requirement: The store of the host is listed as no drive

flume host's `drives` ask SHALL answer each drive whose store is open, and SHALL never answer `host`. An ask of flume host's socket that names `host` in the place of a drive SHALL reach the store of the host (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: Asks over the store of the host

- **WHEN** the unit test `the_store_of_the_host_is_listed_as_no_drive` serves flume host's socket in the test over the store of `local` and the store of the host, and commits a message's `v4.Delivery` by a `commit` ask naming `host`
- **THEN** the `drives` ask answers `local` alone, a `deliveries` ask naming `host` after 0 gives the delivery, and a `deliveries` ask naming `local` after 0 gives none

### Requirement: A store as the cloud speaks it is given each decline

flume host SHALL commit `v5.LaunchDeclined` for an open offer it cannot take to each store that speaks version 5, a store as the cloud speaks it among them, once for each lack of each lease (`a-host-declines-an-offer-once-for-each-lack-it-names`, `a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: A store of the versions the cloud speaks

- **WHEN** the engine scenario `a_store_as_the_cloud_speaks_it_is_given_a_decline` opens the fake drive store as it stands, brings an offer of a repository the fake host has no clone of, and flume host decides the store's offers twice
- **THEN** the store holds one decline of the offer's lease, naming the host and `repository`, and holds no take

### Requirement: A retry ends a wait before its fresh run

Where the store holds a stage's wait open, a retry of the stage SHALL commit `RoomWaitEnded` of that wait, at the retry's time, before its fresh run's `StageStarted` or `RoomWaitBegan` (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: A retry that ends a wait

- **WHEN** over the fakes, on a full host, a caller retries a code stage that waits for room with words, then again with other words, and the first fix lands
- **THEN** the store gives the stage three waits, the first ended at the first retry, the second begun then and ended at the second, the third begun at the second retry; each `RoomWaitEnded` is committed before the next `RoomWaitBegan`, the two retries' ends before the stage's `StageStarted`; and one agent opens, given the second retry's words and not the first's

### Requirement: No decline is committed to a store without version 5

flume SHALL commit no `v5.LaunchDeclined` to a store that does not speak version 5, and SHALL take and launch the offers of that store all the same (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store of every version but 5

- **WHEN** the engine scenario `a_store_of_no_version_five_is_given_no_decline` opens the fake drive store speaking every version but 5, brings an offer of a repository the fake host has no clone of and one of a repository it has a clone of, and flume host decides the store's offers
- **THEN** the store holds no decline, and holds the host's take of the second offer

### Requirement: No delivery is recorded in a store without version 4

flume SHALL commit an event of version 4 only to a store that speaks version 4, as the drive store seam says. For a store that does not, flume SHALL record no delivery, hand-over or confirm, and its ends SHALL read owed with no key (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).

#### Scenario: A store that speaks every version but 4

- **WHEN** over the fakes, a fix for `ops` whose fake drive store speaks every version but 4 delivers its code end, with `ops` waiting
- **THEN** the fake drive store's log holds the run's `StageEnded` and no event of version 4, the fake refused no commit, no notice goes to `ops`, and status gives the end owed to `ops` with no key

### Requirement: A run's start says whether it runs an agent

A start of a stage's run SHALL commit `v8.StageStarted`, whose `runs` SHALL be `command` where the stage runs its kind's command and `agent` otherwise. Every store that flume opens SHALL be given that one form.

#### Scenario: An agent's run

- **WHEN** the drive store scenario `a run's start says it runs an agent` launches a fix over the fakes
- **THEN** the fake drive store's log holds one `v8.StageStarted` of the code stage, whose `runs` is `agent`, and no `v1.StageStarted`

#### Scenario: A command's run

- **WHEN** the command stages scenario `a command's start says it runs a command` launches a place whose first stage runs a command and whose second runs an agent, and the command exits 0
- **THEN** the log holds the first stage's `v8.StageStarted` whose `runs` is `command`, and the second's whose `runs` is `agent`

### Requirement: A launch refused before its place holds its stream and priority

Where flume refuses a launch from an offer it took before the launch's place is committed, the `v3.PlaceLaunched` it commits with the place's end SHALL hold the offer's priority and the stream that the launch would have asked: the offer's, else the one the host's configuration gives its repository and kind, else the drive's own, else `default`.

#### Scenario: A refused take of an offer that names a stream, and of one that names none

- **WHEN** the launch offers scenario `a_launch_refused_after_its_take_ends_refused` refuses the taken launch of an offer naming the stream `work` at priority 4, and of an offer naming no stream in a drive whose stream is `atlas`
- **THEN** the store gives each place ended `refused`, the first launched in `work` at 4, the second in `atlas` at the offer's priority

### Requirement: A start whose wait the store refuses too starts at the next settle

Where the store refuses a start's `StageStarted` and then the begin of the stage's wait, flume SHALL write no wait and open nothing, and SHALL answer the store's words, whichever act started the stage. The next settle SHALL start the stage (`a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it`).

#### Scenario: A start whose wait the store refuses too

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted` and of `RoomWaitBegan`, a retry starts a fix's held code stage, a fix's failed submission starts its fix round, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal nothing opened, the stage stands not reached and the store holds no wait of it, and the retry answers the store's words; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words

### Requirement: A start the store refuses whole keeps what it was to carry

A stage whose start and whose wait the store both refuse SHALL keep what its start was to carry: the conversation of a lost, spent, unsettled or uncarried start, flume's words for the fresh agent, and the agent left in its pane that the start waits beside. The settle that starts the stage SHALL give the start all of it (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A lost conversation's retry the store refuses whole

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted` and of `RoomWaitBegan`, a caller retries a lost talk with words, then again with none, and then a settle runs once the store takes commits again
- **THEN** each retry answers the store's words and opens nothing; after the settle one agent has opened, which carries the lost start's conversation and is given the first retry's words

#### Scenario: A retry beside an agent left in its pane that the store refuses whole

- **WHEN** over the fakes, while the fake drive store refuses both, a caller retries a talk whose pane holds an agent the terminal brought back, closed never begun and lost alike, and a settle runs once the store takes commits again, and another once that agent exits
- **THEN** after the first settle no agent has opened or closed and the talk waits for room; after the second one agent has opened

#### Scenario: A start after an ended agent that the store refuses whole

- **WHEN** over the fakes, while the fake drive store refuses both, a settle ends an agent stopped at its account's usage limit, a carried start that did not begin, or a start that began without its settings, and then a settle runs once the store takes commits again
- **THEN** after the refusal nothing opened and the stage stands not reached; after the settle one agent has opened, which carries the spent start's conversation, or starts afresh with flume's words for its cause

### Requirement: A stage that stands not reached is read as it stands

While a live place's current stage stands not reached, flume SHALL read it as neither a run nor a wait, and SHALL take each act on the place as it takes it on a stage not started.

#### Scenario: Each reader of a stage that stands not reached

- **WHEN** a place's current stage stands not reached since the store refused its start and its wait
- **THEN** status and the line give the stage `not reached` and no wait on the caller, a settle of the places with something pending starts it, a retry starts it, a hold holds it from the next settle, a drop ends the place, a stop, a hibernate and a resume are refused, the place does not stall, and the room's count holds no agent and no wait of it

### Requirement: A place whose launch and runs are of version 1 takes its next acts

flume SHALL take a place whose launch the store holds as `v1.PlaceLaunched`, and whose runs as `v1.StageStarted`, through its later acts on the same store, each committed in the form flume makes now, its runs counting on.

#### Scenario: A place of the older forms through its next acts

- **WHEN** over the fakes, on a host of one agent, a fix whose launch and run 1 the store holds in version 1 loses its agent, has its priority set to 7, is retried while a second fix runs, starts once that one ends, and is dropped
- **THEN** the store gives the fix one wait, begun at the retry and ended, the priority 7, the runs 1 and 2 of its code stage, run 1 ended `lost`, and the end `dropped`
