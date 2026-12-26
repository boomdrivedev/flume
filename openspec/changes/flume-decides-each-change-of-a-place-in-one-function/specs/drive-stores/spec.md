# Spec Delta

## ADDED Requirements

### Requirement: The key and the words of a wait

A wait's key SHALL be its reason as status writes it, its stage or `submission`, and when flume first read it, in seconds. A question's words SHALL be the stop-short's words, the decision's, or, for any other wait, the word that the place's line gives its reason, then `: ` and the wait's own words where it has any, cut at 8,000 characters.

#### Scenario: The words of a stage that its kind has wait

- **WHEN** a place whose kind has its code stage wait for its caller delivers the stage before it over the fakes
- **THEN** the store holds the question of code's wait with the words `waiting for a retry: its kind has code wait for its caller`

### Requirement: The write that ends a wait for room commits its end first

Where the store holds a stage's wait open, the write that leaves the stage waiting for room no more SHALL first commit `RoomWaitEnded`, with the stage and the write's time, whether the stage started, its place's work is over, or it left the wait otherwise. A stage that waits again SHALL begin a new wait with its own time.

#### Scenario: A wait that ends in a start

- **WHEN** over the fakes, on a host of one agent, a second fix's code stage waits for room, and the first fix lands
- **THEN** one write commits the second fix's `RoomWaitEnded` and `StageStarted`, in that order, and the store gives the stage's one wait ended

#### Scenario: A stage that waits again

- **WHEN** over the fakes, on a full host, a code stage waits for room and starts, another place takes the room, and a retry of the code stage waits again
- **THEN** the store gives the stage two waits, the first ended at the start's time, the second open, begun at the retry's time

#### Scenario: A wait that ends with its place

- **WHEN** over the fakes, on a full host, a caller drops a fix whose code stage waits for room
- **THEN** the store gives the place ended `dropped` and the stage's wait ended

### Requirement: A place is written only to a store that takes version 10

A launch, and each write of a place, SHALL be refused where the drive's store does not take version 10 of flume's events. The refusal SHALL name the drive and the version, and the places of other drives SHALL go on.

#### Scenario: A store that is behind

- **WHEN** a place is launched on a drive whose store takes versions 1 to 9 alone
- **THEN** the launch is refused saying that the store of that drive does not take version 10 of flume's events, and nothing is made

### Requirement: A place's drive is in the store of the host before its launch

A launch SHALL commit `PlaceRegistered`, with the place's drive and folder, to the store of the host before it commits `PlaceLaunched` to the drive's store. A registration whose place the drive's store lacks SHALL be no place, and the next launch at that folder SHALL take it back. A tidied place's registration SHALL be taken back once its folder is gone (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`).

#### Scenario: A stop between the two commits

- **WHEN** flume host stops after a launch's commit to the store of the host and before the one to the drive's store
- **THEN** no place reads after the start, no worktree is made, and a launch of the same name makes its place

#### Scenario: A launch over what stands at its folder

- **WHEN** the engine scenario `a_launch_clears_what_stands_at_its_folder` launches a place whose folder holds files of an earlier one
- **THEN** the new place's folder holds nothing of the earlier one

### Requirement: A question is asked and answered once

The write that first has a place wait on its caller for a move SHALL commit `QuestionAsked`, with its id, its key, its words and its moves, once for its key, and the write that takes an answer SHALL commit one event by that id: `AnswerReceived` for a stop-short, and `QuestionAnswered` for any other question. A question SHALL keep the words that it was first asked with, whatever status says later.

#### Scenario: A readiness that fails again

- **WHEN** the engine scenario "drive store: a first stage whose readiness fails again at another step on a retry keeps its question and its id, status giving the new words and the store those first asked" retries a readiness
- **THEN** the store holds one question, with the words of the first failure

#### Scenario: A lost stage retried

- **WHEN** a lost code stage is retried by `flume retry`
- **THEN** its wait ends in the store before its run 2 starts, its question stays with no answer, and status asks it no more

### Requirement: A settle where nothing new happens commits nothing

A settle that reads nothing new of a place SHALL commit nothing of it, after a start of flume host too.

#### Scenario: Two settles and a restart

- **WHEN** the engine scenarios "drive store: a settle of a place where nothing new happens commits nothing" and "drive store: a settle after flume host restarts, of a place where nothing new happens, commits nothing" settle a place again
- **THEN** no store holds a new event

### Requirement: A tidied place stays one place of the store

A place SHALL be one place of the store, under its id, through its tidy and after it, with its end. The store SHALL keep it once the host lets go of it, and a later place at the same location SHALL be another place.

#### Scenario: Tidied with ends pending

- **WHEN** a place whose end waits on a recipient is tidied
- **THEN** the store holds the place once, under the same id, with its end

#### Scenario: A location launched again

- **WHEN** a place is tidied and removed, and a second place is launched at its location
- **THEN** the store gives the second place under a new id, and still gives the first with its end

### Requirement: A reading of every place gives those that this host registered

A reading of every place SHALL give each place that the store of the host registers, each folded from its events, and no other place that a store holds. A place that cannot be read SHALL hold back no other, and SHALL be named with why (`status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: A store that cannot be read

- **WHEN** two drives hold places of this host, and one of the stores gives no answer
- **THEN** the reading gives the places of the other, and names the drive that could not be read

### Requirement: A run's end is one StageEnded

The write that records an end of a run whose outcome is one of the five, or `failed`, SHALL commit one `v10.StageEnded`, naming the run's id and the end's number, one past the run's ends before it, and its words. An end that is stuck SHALL be no `StageEnded` (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: An end

- **WHEN** the engine scenario "drive store: a run's end is committed, StageEnded delivered as end 1 of run 1, in the write that records it" delivers a fix's code stage
- **THEN** the store holds one `StageEnded` `delivered`, end 1 of run 1

#### Scenario: A run that stops short twice

- **WHEN** a stage stops short needing an answer, is answered, and stops short again, over the fakes
- **THEN** the store holds the stage's run with two ends, each ended short, numbered 1 and 2

#### Scenario: A failed run

- **WHEN** update@1's move exits 2 over the fakes
- **THEN** the store holds `StageEnded` `failed`, end 1 of `main.move#1/1`'s run 1, and status gives the run's end `failed`

### Requirement: A run's start says whether it runs a command

A start of a stage's run SHALL commit `v10.StageStarted`, whose `runs_command` SHALL be true where the stage runs its kind's command and false otherwise.

#### Scenario: An agent's run

- **WHEN** the engine scenario "drive store: a run's start says it runs an agent" launches a fix over the fakes
- **THEN** the fake drive store's log holds one `v10.StageStarted` of the code stage, whose `runs_command` is false

#### Scenario: A command's run

- **WHEN** the engine scenario "command stages: a command's start says it runs a command" launches a place whose first stage runs a command and whose second runs an agent, and the command exits 0
- **THEN** the first stage's `v10.StageStarted` has `runs_command` true, and the second's false

### Requirement: A launch that makes no place is ended refused

A launch that committed its `PlaceLaunched` and then makes no place SHALL commit `PlaceEnded` `refused` before anything of the place is removed: where the place seam cannot make its worktree or a standing role's checkouts; where the merge queue will not open a base place's branch; and where a settle undoes a launch with no id whose maker is gone and whose first stage was not started, and which is no base place's fix. The place SHALL stand until its removal is recorded.

#### Scenario: A make that is refused

- **WHEN** the engine scenario "drive store: a launch whose worktree the place seam refuses ends refused in the store, and no place of it stands on the host" refuses the make of a launched place's worktree
- **THEN** the store holds the place ended `refused`, the launch is refused naming why, and no place of it stands on the host

#### Scenario: A launch whose maker is gone

- **WHEN** a settle over the fakes undoes a place, a base place and a standing role, each launched with no id and left making by a maker that is gone, in the engine's scenarios `a_launch_that_died`, `a_launch_that_died_while_making` and `the_waking_command_gone`
- **THEN** the fake drive store holds each place ended `refused`, and none stands on the host

### Requirement: A question's id is made of its time and its key

Each question SHALL hold an id, a UUID version 7 of the time flume first read it and ten bytes of a digest of the place's id and the question's key, and `asked_at`, that time. The id SHALL stay for as long as the question does (`a-rail-item-is-ordered-by-its-questions-time-ordered-id`).

#### Scenario: An id of its time

- **WHEN** the unit test `a_questions_id_is_a_uuid_version_7_of_its_time` reads a question's id
- **THEN** it is a UUID version 7 of the time of the question's first reading, and one place's one key gives one id

### Requirement: A store that closes by itself is opened again

Where the store of a drive closes though flume host did not shut it, flume host SHALL say the cause once, SHALL refuse each ask of that store with it, and SHALL open the store again after a wait of one second, which doubles at each further close or refusal of that store up to five minutes. Each wait on the store SHALL then be one on the store that is open. Where flume's store of the host closes so, flume host SHALL end with the cause, and its service starts it again.

#### Scenario: A store that closes by itself

- **WHEN** the unit test `a_store_that_closes_by_itself_opens_again` has the leader of `flume_local` fail to write an event, and lets it write again
- **THEN** the lead says the cause, holds the store closed for its wait, opens it, and the store takes events; a wait on the moves and one on the controls follow the store that is open now

#### Scenario: The store of the host closes by itself

- **WHEN** the unit test `the_store_of_the_host_that_closes_by_itself_ends_flume_host` has the leader of `flume_host` fail to write an event
- **THEN** flume host is told to end, with the cause

## MODIFIED Requirements

### Requirement: A launch commits its place before it makes anything

A launch SHALL commit `PlaceLaunched` before it makes the place's worktree. The event SHALL hold the place's id, its lease, name, kind identity, repository, branch, base and the launch's time. Where the store refuses the commit, flume SHALL refuse the launch with the store's words, and SHALL make nothing (`an-act-is-done-only-after-its-event-is-committed`, `a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: A launch

- **WHEN** a place is launched over the fakes
- **THEN** the fake drive store's log holds the commit of `PlaceLaunched` before the fake place's make

#### Scenario: A launch the store refuses

- **WHEN** a place is launched over the fakes while the fake drive store refuses every commit
- **THEN** the launch is refused with the store's words, no read gives the place, and the fake place made nothing

### Requirement: flume host serves each drive that an attachment or a held place names

flume host SHALL serve the drive `local`, each drive that an attachment of the host names, and each drive that its store of the host registers a place of, with one store for each (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`). It SHALL read no folder's name for a drive. Each store SHALL stay open until flume host stops, but where the attachments give it another sync, when flume host opens it again at once.

#### Scenario: The stores at the start

- **WHEN** the unit test `flume_host_opens_the_store_of_each_drive_it_serves` opens flume host's stores through its lead in weir-resident's kit, with a scratch accounts folder whose `host.toml` names one drive, and a registered place of a second drive that no attachment names
- **THEN** the lead serves `local`, the attached drive and the second drive, and the store of each is open, in order of their ids

### Requirement: A stage that stands not reached is read as it stands

While a live place's current stage stands not reached, flume SHALL read it as neither a run nor a wait, and SHALL take each act on the place as it takes it on a stage not started.

#### Scenario: Each reader of a stage that stands not reached

- **WHEN** a place's current stage stands not reached since the store refused its start and its wait
- **THEN** status and the line give the stage `not reached` and no wait on the caller, a settle of the places with something pending starts it, a retry starts it, a drop ends the place, a stop, a hibernate and a resume are refused, the place does not stall, and the room's count holds no agent and no wait of it

### Requirement: A start the store refuses waits for the next settle

Where the store refuses a start's `StageStarted`, flume SHALL write nothing and open nothing, SHALL answer the store's words, and SHALL leave the stage as it stood before the start, waiting to start with its words, whichever act started it. The next settle SHALL start the stage (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A start the store refuses

- **WHEN** a retry starts a fix's held code stage over the fakes while the fake drive store refuses each commit of `StageStarted`, and then a settle runs once the store takes commits again
- **THEN** the retry answers the store's words, the fake terminal opens nothing, and the code stage waits to start; after the settle the fake terminal has opened its agent and the store holds the code stage's run 1

#### Scenario: A start the store refuses, whichever act started it

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted`, a fix launches, a fix's failed submission starts its fix round, an end wakes a standing role, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal the stage waits to start, current, with nothing opened; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens a drive's store, through weir-resident. Every other process SHALL reach each store only through flume host's socket, by `place`, `places`, `commit` and `deliveries` asks that name the drive (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`). flume SHALL read each place from its drive's store and the store of the host alone.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, naming the socket, and no store's folder is made

### Requirement: A place's questions and their answers are kept

Each move a live place waits on its caller for SHALL be one question in the store, a lost agent among them: a stop-short that needs an answer by its end's key, a decision by its id, and any other wait by `wait/<why>/<target>/<since>`. A stall SHALL ask none of its own. Each answer flume took SHALL be kept with its question, with who gave it (`a-persons-decision-is-kept-by-the-tool-that-asks`).

#### Scenario: A stop-short asked and answered

- **WHEN** a stage stops short needing an answer, and the caller answers it over the fakes
- **THEN** the store first holds the question with its words and no answer, and then holds it with the answer's words and who gave it

#### Scenario: A statechart decision

- **WHEN** a statechart place's decision waits on a person, and `flume answer` answers it
- **THEN** the store holds the decision as a question by its id, and then with its answer

#### Scenario: A lost agent and its stall

- **WHEN** a fix's code stage is read lost over the fakes, and five minutes on the place stalls
- **THEN** the store holds one question of the place, keyed `wait/lost/code/<since>` with the words `lost`, and no other once the place stalled

### Requirement: Each end of a place is kept

Each end of a stage's run whose outcome is `delivered`, `ended_short`, `finished`, `lost` or `never_begun` SHALL be in the store once, as an end of its run by its number, committed by the write that records it. The ends of a submission, of a stall, and of a drop or a done SHALL be no end of a run: each SHALL be an event of its own, and its delivery SHALL name it by its key.

#### Scenario: A delivered stage and a landing

- **WHEN** a fix's code stage delivers and its submission lands over the fakes
- **THEN** the store holds the code stage's run 1 with one end, `delivered`, and the place ended `landed`, and holds no end of a run for the submission

### Requirement: Status and the store agree for every place

For every place that this host holds, status and the store SHALL give the same place by its id, with the same name, kind identity, repository, branch, base, why its work is over and its landed commit; the same stages by their names, each with its runs by their numbers and each run's ends by their numbers and outcomes; and the same answers of its questions. Status SHALL give no place that the store lacks.

#### Scenario: Through a place's life over the fakes

- **WHEN** a fix is launched, its code stage starts, stops short, is answered, delivers, and its submission lands, over the fakes
- **THEN** after each step, status's places read for the store equal the fake store's places

#### Scenario: Through a fix's life on a real host

- **WHEN** the walkthrough `a_fixs_store_agrees_with_status_as_it_lands` asks `flume store --json` and `flume status --json` after each step of a fix until it lands
- **THEN** after each step the two give the same places with the same facts

### Requirement: Status and the store agree on a place's stream, priority and waits

For every place that this host holds, status and the store SHALL give the same stream, the stream of its newest move that a host answered done, else the one its launch fixed, the same priority, and the same stages that wait for room now (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: Through a waiting place's life over the fakes

- **WHEN** over the fakes, on a host of one agent, a second fix waits for room, a caller raises its priority, and the first fix lands so the second's code stage starts
- **THEN** after each step, status's places read for the store equal the fake store's places, their streams, priorities and open waits among them

#### Scenario: Through a move over the fakes

- **WHEN** the engine scenario `through_a_move_over_the_fakes`, on a host declaring `work` and `personal`, launches a fix in `work`, and a live control moves it to `personal`
- **THEN** after each step, status's places read for the store equal the fake store's places; after the move both give the fix the stream `personal`, and the store's launch of it keeps `work`

### Requirement: A start commits its run before its agent opens

A start of a stage's run SHALL commit `StageStarted`, with a `run_id` it makes, in the write of the start and before flume opens the run's agent. A resume of a hibernated run goes on with that run, and SHALL commit no `StageStarted` (`an-act-is-done-only-after-its-event-is-committed`, `a-resume-goes-on-with-the-hibernating-stages-own-session`).

#### Scenario: A start

- **WHEN** a fix's code stage starts over the fakes
- **THEN** the fake drive store's log holds the commit of `StageStarted` of the code stage's run 1 before the fake terminal's open, and the store holds the code stage with that run

#### Scenario: A resume

- **WHEN** a hibernated stage of a place is resumed over the fakes
- **THEN** the store holds one run of the stage

### Requirement: A drive's store that does not open holds back no other

The store of a drive, `local`'s among them, that does not open SHALL stay closed with its words, and SHALL hold back no other store. flume host SHALL open it again at each run of the lead and at each ask that names its drive (`places-are-independent`, `flume-host-opens-its-store-before-it-binds-its-socket`).

#### Scenario: A store that does not open holds back no other

- **WHEN** the unit test `a_drives_store_that_does_not_open_holds_back_no_other` opens flume host's stores through its lead over a registered place of a drive, while the one `host.toml` does not read, and then removes the file
- **THEN** the store of `local` opens and the drive's store stays closed, the lead's words and the document of `flume store` name the drive's store and the file, a read of the drive's store is refused naming the drive, and the run after the file goes opens the drive's store

#### Scenario: The store of local held by another opening

- **WHEN** the unit test `the_store_of_local_that_does_not_open_holds_back_no_other` starts flume host in the kit while another opening holds the folder of `flume_local`, and asks a commit of a message's `v4.Delivery` naming `host` on its socket
- **THEN** flume host binds its socket, its `read` document names `flume_local` closed with words naming the folder, and the store of the host takes the event

### Requirement: A launch holds its place's stream and priority

A launch SHALL commit `v10.PlaceLaunched`, holding the place's stream and its priority as the launch fixes them, whoever launched it: planning's offer, a caller on the host or a role's run (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A caller's launch and a role's run

- **WHEN** over the fakes, a fix is launched in the stream `work` at priority 5, and a standing role's run is woken
- **THEN** the fake drive store's log holds the commit of `v10.PlaceLaunched` of each in its first write, and the store gives the fix the stream `work` and the priority 5, and the role's run the stream and priority that status gives it

### Requirement: A change of priority is committed before it is written

A caller's change of a live place's priority SHALL be one `PlacePriorityChanged`, with the new priority, its source and the time flume took it. Where the store refuses, flume SHALL change nothing and refuse the change with the store's words. A priority equal to the place's SHALL commit nothing (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A priority raised

- **WHEN** over the fakes, a caller raises a live fix's priority from 0 to 7, and then sets it to 7 again
- **THEN** the fake drive store's log holds one commit of `PlacePriorityChanged` 7, and the store and status give the place the priority 7

#### Scenario: A priority the store refuses

- **WHEN** over the fakes, the fake drive store refusing every commit, a caller raises a live fix's priority from 0 to 7
- **THEN** the change is refused with the store's words, and status gives the place the priority 0

### Requirement: A wait for room begins in the store with the write that makes it

A write that leaves a stage of a live or making place waiting for room, whose wait the store does not hold open, SHALL commit `RoomWaitBegan`, with the stage and the time the stage came to wait (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A stage that comes to wait

- **WHEN** over the fakes, on a host of one agent, a fix runs and a second fix is launched
- **THEN** the fake drive store's log holds the commit of `RoomWaitBegan` of the second fix's code stage in the write of its wait, its time is the `since` that status gives the stage, and the store gives the stage's wait open

### Requirement: A wait the store does not take is not written

Where the store refuses the commit of a wait's begin or end, flume SHALL write nothing of that write, and the next settle SHALL read the wait again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A begin the store refuses

- **WHEN** over the fakes, on a host of one agent whose fake drive store refuses each commit that holds `v10.RoomWaitBegan`, a fix runs and a second fix is launched, and then a settle runs once the store takes those commits again
- **THEN** after the launch the store holds no wait of the second fix's code stage, and after the settle the store gives its wait open and status gives the stage waiting for room

### Requirement: An end's delivery is committed with the write that records the end

Each write that records an end with recipients SHALL commit, in one batch with the end's event, a `v4.Delivery` of it. Where the store refuses, flume SHALL write nothing, and the next settle SHALL read the end again (`a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone`).

#### Scenario: A code end and its delivery

- **WHEN** a fix's code stage delivers over the fakes for `ops`
- **THEN** the fake drive store's log holds one commit of `v10.StageEnded` and then `v4.Delivery` under the end's delivery key

#### Scenario: A landing's delivery

- **WHEN** the merge queue gives a fix's submission landed over the fakes
- **THEN** the write that records the landing commits its `v4.Delivery`, and no end of the run

#### Scenario: A delivery the store refuses

- **WHEN** a fix's code stage delivers over the fakes while the fake drive store refuses every commit of version 4, and then a settle runs once it takes them again
- **THEN** after the first settle the place holds no end of the stage, and after the second the store holds the end and its `v4.Delivery`

### Requirement: A launch refused before its place holds its stream and priority

Where flume refuses a launch from an offer it took before the launch's place is committed, it SHALL commit the place's `v10.PlaceEnded` `refused` alone, with the lease, the launch and why, since the launch made no place, but where the merge queue could not be read or the host's fetcher refused the head of the base or the record of the default branch, which ends nothing. A later look at that take SHALL find that end and launch nothing and refuse nothing.

#### Scenario: A refused take of an offer that names a stream, and of one that names none

- **WHEN** the launch offers scenario `a_launch_refused_after_its_take_ends_refused` refuses the taken launch of an offer naming the stream `work`, and of an offer naming no stream, and looks at each take again, once more with its kind's source back
- **THEN** the store gives each place one event, its end `refused`, and no later look writes one or launches a place

### Requirement: flume host gives a reader each launch and end past a number

`flume launches --after <number>` SHALL give each `PlaceLaunched` and `PlaceEnded` that a drive's store holds past that number in its settled order, every writer's, in that order, each with its number, its place and its event's facts, and the number of the last event it read, or the number given where it read none. It SHALL record nothing: no event, no hand-over and no position (`a-reader-keeps-its-own-position`, `reads-go-through-the-resident`).

#### Scenario: Read twice

- **WHEN** over the fakes, a fix A is launched, its code delivers for `ops` and it is dropped, `flume launches` reads after 0, then a fix B is launched and `flume launches` reads after the first read's last number
- **THEN** the first read gives A's launch with its branch and base, then A's end `dropped` with no commit, each with the number that the fake store gave its event, the numbers rising, no run and no delivery among them, and the end's number as its last; the second gives B's launch alone, with its number as its last; and the fake store took no commit for either read

#### Scenario: Another writer's launch, and the host's own before it settles

- **WHEN** over the fakes, the store of `local` takes a place's launch as another host's copy, then holds its settling while a fix is launched, `flume launches` reads after 0, the store settles, and `flume launches` reads after 0 again
- **THEN** the first read gives the other host's launch alone; the second gives it and then the fix's launch, numbered after it

#### Scenario: Nothing past the number

- **WHEN** over the fakes, `flume launches` reads after the last number of a read that gave every launch and end of the store
- **THEN** it gives none, and its last number is the number given

### Requirement: flume host serves no drive named host

flume host SHALL serve no drive whose id is `host`, whether an attachment or a place's registration names it, and SHALL open no drive's store for it, since `flume_host` names the store of the host (`a-store-of-a-drive-is-named-by-its-store-and-its-drive`, `a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: A drive named host

- **WHEN** the unit test `flume_host_serves_no_drive_named_host` leads flume host's stores in the kit with an account's `host.toml` that names the drives `d1` and `host`, and a registered place of the drive `host`
- **THEN** the lead serves `local` and `d1` alone, the one store `flume_host` open is the store of the host with no backend, and an ask that names the drive `host` reaches the store of the host and opens no other store

### Requirement: A host that is not attached serves one drive, local

On a host that is not attached, every place SHALL go to one drive, the host's own, with the id `local`, whose store is `flume_local`, as sluice's is `sluice_local` (`a-host-that-is-not-attached-serves-one-drive-named-local`). A launch that names a drive there SHALL give its place `local` too. The store SHALL have no backend, and nothing of it SHALL leave the host.

#### Scenario: Every place in one store

- **WHEN** places of two repositories are launched over the fakes, one naming a drive, on a fake host whose attachments name no drive
- **THEN** both places are in the store `flume_local`, and no other fake store holds an event

### Requirement: flume host opens its store before it serves

flume host SHALL take its lock, open its store of the host and the store of each drive that it serves, and only then bind its socket, so no ask reaches it before its stores are open. Its store of the host that does not open SHALL refuse flume host's start, naming why, with no socket bound, and the host's service manager starts it again (`flume-host-opens-its-store-before-it-binds-its-socket`, `one-resident-per-tool`, `the-service-manager-starts-each-resident`).

#### Scenario: A commit at once

- **WHEN** the unit test `a_commit_asked_at_once_after_flume_host_serves` starts flume host in the kit and, as soon as it serves, asks a commit of a message's `v4.Delivery` naming `local` on its socket
- **THEN** the store takes the event, and a `deliveries` ask naming `local` gives it

#### Scenario: A store held by another opening

- **WHEN** the unit test `a_store_of_the_host_that_does_not_open_refuses_flume_hosts_start` starts flume host in the kit while another opening holds the folder of the store of the host, `flume_host`
- **THEN** flume host's start is refused, its words naming the folder, and no socket is bound

#### Scenario: Two drives end to end

- **WHEN** the binary test `two_drives_places_go_to_their_own_stores` writes one account's `host.toml` that names one drive, at an origin where nothing answers, on a scratch host whose flume host runs, and runs `flume launch --drive <the drive>` and a launch with no drive
- **THEN** `flume store --json` gives the drive's store holding the first place alone and `flume_local` holding the second alone, and `flume status --json` gives each place's drive

### Requirement: A repeated commit commits nothing

The store SHALL hold each launch of versions 1 and 3 and each end of version 1 against the places it holds before it commits it. A `PlaceLaunched` of a place it holds with the same facts, its time aside, or a `PlaceEnded` of a place ended with the same outcome and commit, SHALL commit nothing. An event of version 10 SHALL pass, since the turn of its place decides it (`every-act-of-flume-is-safe-to-repeat`, `each-leased-event-names-its-lease-and-each-act-runs-once`).

#### Scenario: A drop repeated

- **WHEN** a live place is dropped over the fakes and the drop is repeated
- **THEN** the fake drive store holds one `PlaceEnded` of the place

### Requirement: A commit that contradicts the store is refused

Of the launches of versions 1 and 3 and the ends of version 1, a `PlaceLaunched` that differs from the launch of a place the store holds, a `PlaceEnded` that differs from its end, and a `PlaceEnded` of a place the store does not hold SHALL be refused, naming the place, and the store SHALL commit nothing of that batch.

#### Scenario: A done after a drop

- **WHEN** the drive store scenario commits `PlaceEnded` `done` for a place that the store holds ended `dropped`
- **THEN** the commit is refused, naming the place, and the store still gives the place ended `dropped`

## REMOVED Requirements

### Requirement: A wait's key and words

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "The key and the words of a wait".

### Requirement: A hold on a wait is its question's hold

**Reason**: Work has no hold (`each-wait-names-whom-or-what-it-waits-on`). The tables still read `v1.QuestionHeld` and `v1.QuestionHoldEnded`.

**Migration**: None: flume writes neither event.

### Requirement: A wait for room ends in the store with the write that ends it

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "The write that ends a wait for room commits its end first".

### Requirement: Each change is the events of what differs

**Reason**: No pass of flume host compares the stores with a held state: the write that makes a change commits its events.

**Migration**: The requirements "A question is asked and answered once" and "A settle where nothing new happens commits nothing".

### Requirement: flume host brings the store into line at each change it learns of

**Reason**: No pass of flume host compares the stores with a held state: the write that makes a change commits its events.

**Migration**: The requirement "A write's events are committed together" of place-decisions.

### Requirement: One run reads each store once

**Reason**: flume host's lead opens the stores and does moves and controls, and reads no place's document.

**Migration**: None.

### Requirement: A tidied place keeps its id as its document moves

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A tidied place stays one place of the store".

### Requirement: A reading of every place asks each store for its documents' places alone

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A reading of every place gives those that this host registered".

### Requirement: A run's end is committed as StageEnded before the write that records it

**Reason**: The events of a write are the write.

**Migration**: The requirement "A run's end is one StageEnded".

### Requirement: A run's start says whether it runs an agent

**Reason**: The form of the start changed.

**Migration**: The requirement "A run's start says whether it runs a command".

### Requirement: A place whose launch and runs are of version 1 takes its next acts

**Reason**: No store holds a place of an older flume, so no reader meets one. flume writes a place in version 10 alone.

**Migration**: None.

### Requirement: A launch that makes no place ends refused

**Reason**: Its scenario of a kept document, or of a maker that is gone, is not so.

**Migration**: The requirement "A launch that makes no place is ended refused".

### Requirement: A question's id is made once and kept

**Reason**: Its scenario of a kept document, or of a maker that is gone, is not so.

**Migration**: The requirement "A question's id is made of its time and its key".
