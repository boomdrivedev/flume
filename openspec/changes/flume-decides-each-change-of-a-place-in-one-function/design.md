# Design

## New names

Each name is a word that developers already use, or one that Boom's rules already hold.

| name | what it is |
|---|---|
| **decide** | the one function that takes a place's state, one ask and the time, and gives the next state or keeps it |
| **ask** | one thing that is asked of a place: its type names it, and it holds what was read outside for it |
| **turn** | one ask, decided and written: the events that make the next state, and the act that starts after |
| **fold** | the function that applies events to a state. A place's state is the fold of its events. |
| **act** | one call to the outside, such as opening an agent. Weir's rules use the word so. |
| **unsaid** | the facts of a state that no event says. Each is read again from outside after a start. |
| **registered place** | a place that this computer's own store of the host registers: the places that this `flume host` acts for |
| **hook's message** | a file that a hook or a run's wrapper leaves in the place's folder for `flume host` |
| **cause** | the field of an event that holds the id of what it comes from |
| **material** | a file named by the SHA-256 of its content, written once and never changed. Boom's rule uses the word so. |
| **clean** | to replace host paths and secrets in words before they are recorded |
| **home** | where a fact of a place lives |
| **named work** | the work that an answer says must come first |

The events' names are in the two lists below. Each is a thing and what happened to it.

## Context

See proposal.md for why. The constraints:

- The branch of this work reaches main whole. No host runs a half of it.
- The published schemas come from Boomdrive Cloud, and the queue from weir.
- Flume holds no schema of its own, and knows each event of versions 1 to 10.
- A new version starts with no state of a place (`an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc`), so no code reads, converts or repairs a place of an older Flume.

## Goals / Non-Goals

**Goals:**

- One function decides each change of a place, each place has one queue, and the stores are the one record.
- A place's state is what its events give. Where no event says a change, the change is refused.
- Each act has an event before it and one after it, and a stop of `flume host` beside an act loses nothing and does nothing twice.
- `flume host` runs every command that builds a core. A command that no `flume host` answers changes nothing.
- A launch with an id is made once for that id.
- Work has no hold: no command, field, state or word of Flume keeps work back by one.
- A launch that names a head goes on from the branch that its kind and name give.

**Non-Goals, each put off until Flume is on main, so that the branch lands sooner:**

- An answer that names the work that comes first, its waits and its circles (decision 18).
- A launch that finds the branch of its own unit with no head named, and a kept branch that moves aside (decision 19).
- How sluice tells Flume what came of a merge. Flume asks the merge queue by one look, `MergeResult`.

**Non-Goals that have holders of their own:**

- Saving unfinished work: `flume-saves-unfinished-work-and-goes-on-from-it`.
- The promotion policy of a place: `a-flume-launch-names-its-promotion-policy`.
- The start of `flume host` by a command on a bare install: `a-command-starts-flumes-program-where-no-service-manager-does`.
- How the places that are open on a computer cross to the new version. No code here is for it.

## Decisions

### 1. `decide` is one plain Rust function in flume-core

`decide(held, ask, now)`, in `crates/flume-core/src/machine/decide.rs`, takes the state of a place, one ask and the time. It changes the state in its hand and answers `Write`, the state is the place's next, or `Keep`, nothing changes. Both tell the asker what it asked to know. One `match` sends an ask to its family: `requests`, `runs`, `merges` or `charts`, each a module of `machine/asks/`.

It makes no call and holds nothing, so it gives one answer for one state, ask and time. What needs a look at the outside is read before the ask, and the ask holds what was read (`a-call-that-can-wait-never-holds-a-queue@86cf773b3995`).

- Not taken: a state machine library. Flume's states come from several facts at once, and a library adds a second form of them.
- Not taken: a crate of its own. flume-core has no async runtime, no network client, no git and no database binding, and its checks would need its types in both.

### 2. A place's state is the fold of its events

`machine/state.rs` holds one fold, which gives each event its meaning on a state. A place is read by applying its events of the drive's store in the store's order, and its events of the store of the host. No document of a place stands. A file that an event names holds only what that event may not say, such as a secret or a whole prompt.

`machine/changes.rs` goes the other way. It takes the state that stands and the one that was decided, and writes the events that make the second of the first. The fold of those events must give the decided state. Where it does not, the write is refused, says that no event says the change, and names the place and the fact. So a fact that is missing from the events stops the change that needs it, at once and by name, and never reads back wrong later.

**The writer guesses no reason.** Who asked, why and for which act come from the decision. A difference with no reason has no event and is refused (`each-event-of-a-place-holds-its-own-facts@d1727949994d`).

- Not taken: a document that keeps what no event says. Two records of one place can differ.
- Not taken: an event "state changed" with the new state in it. It would say what is, and not what happened.

### 3. The facts that no event says are named in one list

`unsaid`, in `changes.rs`, lists them, and each entry says from where the fact is read after a start:

| fact | read again from |
|---|---|
| the spans of the waits | nothing: the trace alone reads them |
| the command that makes a place, and those that open an agent or hand it words | the host's processes and the open acts |
| whom a tidied place waits for, and whether an end's delivery is recorded | the deliveries of the drive's store |
| the words that an act refused with after it took a move | the answer that the same run writes next |
| what the merge queue's reading left: an entry not read, one passed over, whether an earlier one was replaced, the time of a request's last look | the merge queue, at the next look |
| the whole words of a wait on the caller, before they are cut | the stage, at each read |
| a forecast that could not be read, and the time of the last look | the merge queue |
| whether claimed words were sent | the agent's own record |
| an agent's word that it started or is stuck, before it is recorded, and what it shows now | the agent |
| the agent in the pane that a start waits beside, and when a session let go was seen to exit | the terminal |
| whether a start is past its limit | the start's times |
| a prompt before it is sent | composed again |

A fact outside this list that no event says refuses the change. The words that an act refused with are lost only where `flume host` stops between the refusal and the answer: the move is then answered done with no words.

The times of notices, the fractions of usage already told and the let-go of done controls stand in memory alone, since a second telling does no harm.

### 4. What an event says of its time

An event has the time of its write. What the decision read since the place's last event, such as when an agent was seen to end, stands at the time of the event that says it. The time never runs behind the place's last event.

The decision that begins a run sets its begun time. So a run that has one already and is told to have begun again has recovered, and `StageRecovered` says so.

### 5. The checks of an event

An event is checked where the store takes it (`crates/flume/src/profiles/drive/livestore.rs`), so no caller can pass it by. Weir's commit checks the event against its published version. Beside that:

- **Path.** No event of a drive's store holds a path of this computer. In the store of the host only a field of the type `host_path` does.
- **Secret.** Neither store takes the secret of a live start, or a text that is shaped as a credential (`shaped_as_credential`). The refusal names the event and the field, and never the value. A revision, an id and a fingerprint are checked by their own type.

An outcome must be recorded, so it must not meet a refusal. For that, words from outside are cleaned once before they are recorded (`machine/words.rs`): the place's folder becomes `<place>`, the clone's `<repository>`, the home folder `<home>`, each other absolute path `<path>` and each secret `<secret>`. Words over 8000 characters are cut and say so. The type `text` of version 10 holds the cleaned words, and the fingerprint of a material with the whole text where the two differ.

A request whose words hold a secret is refused before anything is written: a message, a launch's brief, a retry's words and an answer. The refusal says the line and the length, and does not repeat the value. The end of a stage is never refused for its words.

A message to an agent or a role goes to the store of the host with its exact words, a path included, since that store never leaves the computer (decision 12).

### 6. Materials

`materials/<sha256>` in the place's folder, mode 0600, is written before the event that names it. One that is missing or does not give its fingerprint makes the place unreadable with the reason, and is neither read as absent nor written over (`a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@a2c50bd779be`). A file that no event names does no harm, and goes with the folder. A file that holds a secret or environment values starts with a line of `random ` and 32 random bytes in hexadecimal, so its fingerprint tells nothing about a short value.

A place whose records do not read stands still by itself: its queue is set aside, the others open and go on, `flume host`'s log says it once, and `flume status` names it in `unread_places` with the reason. It goes on once it reads.

The start's file holds its program whole. The event holds the program's name, or its fingerprint where it is a path.

### 7. One queue for each place, from weir

`machine/queue.rs` gives weir `Decide`: the thing is a place, the request is an ask with its cause, and the job is an open act. `crates/flume/src/profiles/drive/queues.rs` opens weir's queues for each drive's store with the store of the host beside it. A place's queue takes one ask at a time. Two places never wait for each other (`flume-host-decides-each-places-events-in-turn@c057441ea2f6`).

`confirm` answers `OnCommit` for each place: one host alone serves a place, so its events stand once they are written there, and no act waits for the cloud.

`trait Turns` is where `flume host` gives its queues to an engine. An engine with none, as the tests build one, takes each turn itself, by the same code.

While a place stands, every event of it that Flume writes is decided in its queue. So nothing moves between a turn's read of the place and its write, and the queue checks no version. A look at an agent can come across a write, so what it asks for holds what it read: an end as never begun is not taken where the agent's open moved on since. A read takes the drive's events before the computer's own, since a write puts them the other way round. An engine with no queue checks the version instead, and decides again on the fresh state where the place moved. An ask that changes nothing writes nothing.

How a place goes is asked of its queue too, in `machine/going.rs`:

- **A launch that ends as refused.** The ask names the place by its id, so it never ends a later place at the same path. It ends each act of the launch that is open and writes `PlaceEnded`, once. After it the queue takes no other change of the place but its letting go.
- **The start of a removal.** The queue refuses it while another act of the place runs, and a later settle asks again. So a take, a submission or a setup that a caller asked for has its end recorded before anything of the place goes. An act that nobody does any more is ended in the same turn.
- **The end of a removal.** Once the worktree and the branch went, one turn ends the removal, before the place's folder goes. So no stop between the two stores and no refusal leaves a removal that nobody can end.
- **The letting go.** Once the place's own folder went, a turn writes `PlaceUnregistered`, in the computer's own store alone. The folder of its materials goes after that turn, since the place's events read by it. So a place whose letting go the store refused still reads, and the next settle lets go of it. Whoever lets go of a place holds its settle from the end of the removal to here, so no launch makes a new place at the path meanwhile.

A write beside the queue is allowed only where no place stands, which is before its first event and after its last:

A place whose events do not read is set aside, and whether it stands is not known. A base place is not submitted or dropped while a place on its branch does not read and its drive holds no end of it. A caller's forced drop of the place that does not read commits its `PlaceEnded` alone, from its drive's facts, beside its queue, and touches nothing else of it. No drop that flume makes itself does so. It waits for a fix of its that does not read, a fix that ended waits for its base place, and an act that names such a place is refused with why it does not read.

From `flume host`'s start each of its engines asks the queues. A place whose drive's queues are not open changes in no way: the asker hears that the store is not open.

| write | why it can be beside |
|---|---|
| a launch | The place has no turn before it. The launch holds the lock over its path to the end. It leaves what it made in memory before it commits, so the first turn finds that state, and it never replaces a later turn's. The queue then takes up the act `create_place`, so its limit counts. |
| the refusal of an offer after its take | One commit of `PlaceEnded` alone, `refused` with its reason: no place was launched or made, so no `PlaceLaunched` is written. The host's lock over the launch's id is held from the look at the take until that commit. The host registers the place and lets go of it in its own store first, since the host that registered a place answers its moves and live controls. Where the drive refuses the commit, the take is left, nobody is told that it was refused, and a later look decides it again. `flume host`'s log says each new reason once. A look that waited for the lock reads the lease's end again. |
| the clean-up of what a stop left between the two stores | It runs for a drive before the queues of its places open. It lets go of a launch that was cut off: the drive's store holds nothing of the place, and the computer's own store holds the events of one write alone since it last let go of the place. A place with more events there stands, since its drive's store can be one that another attachment opened. Before a launch it lets go only of such a launch at its path. |

- Not taken: a file lock over each place. The room for a start and each place's settle are locks in `flume host`'s memory (`crates/flume/src/host/locks.rs`), since `flume host` is the one process that acts.

### 8. Two stores in one turn

A turn can hold events of the store of the host and of the drive's store. They cannot be one transaction. The order is one rule for every turn:

1. The next state is decided and its events are checked. The materials are written.
2. The store of the host takes its events as one commit.
3. The drive's store takes its events as one commit, with the deliveries of the turn's ends. This one makes the turn count.
4. The act starts, and the asker gets its answer.

A turn that a stop cut before step 3, or that a store refused, does not count. A start that the store refuses leaves the stage as it stood, and the next settle asks again. A stop-short that the store refuses is refused to its agent, and `flume host`'s log says so with the store's words.

The host's store first is what two rules ask:

- **A place's drive.** `PlaceRegistered`, with the drive, is committed before `PlaceLaunched`. So a restart always knows each drive that a launch went to (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names@7b04cd192485`).
- **What a start's processes are.** `ProcessTrackingStarted` is committed before the terminal starts the program (`flume-holds-each-start-by-its-secret-and-the-hosts-scope@a3cece11dc00`).

An event of the host whose drive's part never came does no harm, since each says only something about this computer. A launch that finds a registration with no place lets go of it. `PlaceUnregistered` is written only after the place's own folder went, and its materials go after it.

- Not taken: the drive's store first. A stop between the two would leave a launch in a store that no restart opens, and an agent's processes that nothing names.

### 9. Acts

Each act has one kind, `ActStarted` before it and `ActEnded` after it (`an-act-is-done-only-after-its-event-is-committed@7047238b8340`). The facts that an act gives are events of their own beside its end, so an opened agent gives `ActEnded` with `AgentOpened`.

| act kind | what it does | limit |
|---|---|---|
| `create_place` | makes the worktree and the branch | 10 min |
| `run_setup` | runs the repository's setup steps | 60 min |
| `open_agent` | opens a terminal and starts an agent or a command | 150 s |
| `hand_words` | hands an agent its prompt or an answer | 10 min |
| `close_agent` | ends an agent | 60 s |
| `submit` | gives the branch to the merge queue | 10 min |
| `take_base` | asks for the base's changes in a base place | 10 min |
| `remove_place` | runs the teardown, removes the worktree and the branch | 60 min |

The steps of one setup or one teardown run for at most 55 minutes together. Flume then ends the step's process group, by its id, and the act ends as failed with the step's name. So a step that hangs never holds its place's settle past the act.

Where a call has a shorter limit in its profile, that one ends the call. An act past its limit ends `timed_out`, but for an open, a close and a hand of words: whoever asked for one still makes its call, so at the limit nothing is written, and the asker writes the end once the call answers. Where the store refuses that write of an open, or the asker broke, the place's next settle writes the open as one with no answer. The published `act_kind` has more words, such as `end_processes` and `launch_place`. Flume writes the eight above alone.

The asker runs the act that its ask begins, since it waits for the answer. An agent, a command stage and a round run past their act: the act is the opening alone, and a run ends by its own events.

**The handing of a prompt is an act.** `hand_words` begins beside `PromptSent`, which says which sending it is, and ends done once the terminal took the text. The 60 seconds of the prompt's receipt begin then. A second sending ends the first as failed. After a restart it is ended as failed, and the receipt is read from when the sending was claimed.

**A submit says whose submission it is.** Its ask names the place's id in the stores, its launch, its lease's number and the submission's number, so sluice makes one submission of an ask that comes twice. The number is one more than the submissions whose answer is recorded, which `SubmissionQueued` then holds. A submit with no answer recorded is not counted, so it is asked again by the same number. A refusal is counted, and so is an entry that sluice gives back, so the submission after either has the next number. An entry given back is one submission under two numbers, and the `SubmissionEnded` of the later number ends both. A base place counts its submissions the same way. A take is no submission of the place: it has a count of its own, and its ask names none of this.

Sluice answers with the submission that it has by that number, which can be one of an earlier commit: a submit was cut off, and the branch got a commit since. Nothing of the new commit is then submitted. So Flume asks again under the next number, and `SubmissionQueued` holds the one that was taken. Nor is such an entry of an earlier commit, met in the records after a cut-off submit, taken for the place's own, landed or not. While the branch's head cannot be read, Flume does nothing with that entry, and the next settle reads both again. A branch that is gone is no such case: it has no later commit, and its landed entry ends the place.

Retry, stop and finish are recorded as requests, `RetryRequested`, `StopRequested` and `FinishRequested`, before the act that they ask for. So the agent's end that follows is read as asked for, and not as a loss.

**The close of an agent begins by its event.** Whoever closes an agent asks for `ActStarted` first, then asks the terminal, and then records how the close ended. Where the store does not take the start, or no such place stands, the terminal is not asked, the asker hears why, and `flume host`'s log says it. A refused close ends as failed with the terminal's words, which stand among the place's failures once however often they repeat. An agent or a command's run that already stopped has ended, whatever its terminal answers. A refused close is asked again at the next settle, and not in the same one. Where the store does not take a close's end, the next settle records that end as it was, under the act's own id, whichever start the stage has by then. An agent has also ended once its watch heard its exit, where its terminal holds no agents, as one that flume only prints a command for. The close for a hibernation is recorded with the hibernation that asks for it.

**A removal and a setup begin by their event.** The queue commits `ActStarted` in a turn of its own, and only then does the asker remove the worktree or run the steps. A removal ends with a turn of its own, before the place's folder goes. Where a tidied place still owes an outcome, it ends with `PlaceTidied`, and the place is let go of once nothing is owed. A removal that is refused ends as failed, naming its step and its words, and the next try is an act of its own.

### 10. What happens to an act that a stop cut off

An act with a start and no end belongs to a run of `flume host` that is gone. The queue looks at what the act changes before it ends it (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`):

| act | what the queue looks at | how the act ends |
|---|---|---|
| `open_agent` | whether the agent runs in its terminal | done where it runs, failed where it does not |
| `close_agent` | whether the agent runs in its terminal | done where it does not run, failed where it does |
| `create_place` | whether the worktree stands | done where it stands, failed where it does not |
| `remove_place` | whether the worktree stands | done where it is gone, failed where it stands |
| any other, and a look that cannot tell | | failed, with its words |

The next settle reads the rest of what is true. It reads the merge queue's records for a submission and a take. An act that gave a file of its own, as an open of an agent or words handed over does, is left to the place's settle, which knows how to look at it.

Who does it again depends on whether Flume can tell that it never ran:

| act | who does it again |
|---|---|
| a launch with an id, a hibernation's close, a submission | Flume, at the place's next settle |
| an agent's open, words handed over, a base's take | the asker. The act may have run, so the place says so and waits. |
| a setup, a removal | Flume, at the place's next settle, with no look first. A repeat of either changes nothing. |

**The setup and the removal are the exception.** A repeat of an act whose repeat changes nothing needs no look. The steps of a setup are made to be run again, and a removal of what is gone removes nothing. So a setup or a removal with no recorded end runs again, whole, also where it had run. One that is recorded as done never runs again. Neither does a setup whose failed step is recorded, or one that ran past its limit: its stage waits on a retry. A retry of any stage in a place whose setup failed sets the place up first, unless the kind starts unready: the retry and the start of its setup are one turn. Its stage waits meanwhile, and a stop that cuts the setup off has it run again before the stage starts. While a setup runs, the turn refuses another setup, a retry and the start of any stage. A setup whose end the store refused is refused to its asker, and the next settle runs it again. A removal that was refused is tried again as an act of its own.

Weir's `restart_cases` cannot hold these acts, since an act's end is recorded by an ask of its caller, which that harness cannot send. So one table, `crates/flume-conformance/src/engine/stops.rs`, runs the whole engine over the fakes and stops `flume host` before the act's event, before its run and before its end, for each of `create_place`, `run_setup`, `open_agent`, `hand_words`, `close_agent`, `submit`, `take_base` and `remove_place`. It counts the second run of a setup and of a removal, and expects it only where the stop came before their end. Weir's own tests hold the queue's part. An event that the cloud orders before a decision's own is held in `engine/cloud_order.rs`.

### 11. Which computer a place belongs to

A drive's store holds the places of every computer of a team. A place belongs to the computer whose own store of the host registers it: `PlaceRegistered` is there, and `PlaceUnregistered` is not. That store never leaves the computer, so no two hosts register one place. A place is found by its path in one read of that store.

`flume host` acts for the places that it registered, and gives room to their stages alone. Of any other place it reads the events and does nothing.

- Not taken: a host's name in each event of the drive's store. The lease names the host of a leased place, a launch with no lease has none, and the host's own store answers for both.

### 12. Deliveries

An end's delivery is an event of the drive's store, in the write that records the end (`an-ends-delivery-is-committed-with-the-write-that-records-the-end@4e22df5ac44f`). A drive's store holds the ends of places alone. A message to an agent or a role is a delivery in the store of the host.

A reader with no storage of its own reads the ends that this computer wrote from their commit, in the order written, and the cloud is not asked. So a caller gets its end with the cloud away.

A read of a store gives its events and the number up to which the cloud has settled the order. The cache keeps the settled part and reads the rest again each time. A reader's position is found by the key of its confirmation, so an end that the cloud's order gives another number is not handed over twice. `flume inbox --after <n>` reads the settled order alone. weir-delivery keeps one position for each writer (weir's commit `f107dcc803`).

A hibernated stop-short that has its answer is no end again while it waits for its resume.

### 13. A launch, its id and its end

`flume host` makes the place, so a launch goes on where its command ends. A launch names its place by an id of its caller's, `--id` or a lease's launch.

- **Asked again,** the same id answers with the place that stands, or with how it ended, and names each fact of the ask that differs from the first. Nothing is made or changed.
- **Its maker stopped:** `flume host` finishes the place after its start, or ends it refused with why. A launch with no id is undone and ended refused, a base place and a standing role among them: nobody can ask for it again by an id. A launch is refused before it is recorded where something stands at its location, or where its branch stands. So what stands there after a launch that was cut off is its own, and the undoing removes it, once the store holds that `create_place` made it. What stands where the make itself was refused stays, and the log names it. So does what somebody put at the location between the record and the make. A worktree whose make a stop cut off keeps git's lock `initializing` and refuses a plain removal, so flume leaves it. The next launch's refusal, and status where the place still stands, say so and name the two commands that clear it. The place's profile alone says this, and of no other worktree, nor of one that has an index: somebody repaired that one, and its lock stays.
- **Two asks at one moment** share one host lock over the id, held through the make, so one place is made.
- **Refused before its commit,** the id is free. After any end it is spent, since a caller reads how it ended by it.
- **On an attached drive** an id is refused, since another host can hold it. An id given before the drive was attached is still found.

A launch that names recipients without where they come from, or a base or a checkout without where it was read, is refused, since `PlaceLaunched` says each. A launch that is refused once it is recorded stands until its folder is removed, so that its reason can be read. An offer that Flume took and cannot launch is a refused `v10.PlaceEnded` alone, since nothing of a place was resolved. An offer's `head` is in no event, and of the offers only `v1.LaunchOffered` is read.

**A launch reads its branch's last submission first.** An earlier place of the name can have landed, and its submission is then none of the new place's. Where the merge queue cannot be read for it, the launch is refused before anything is made, and its caller asks again. So it is where the host's fetcher refuses the head of the base, which a launch asks for first, or the record of a default branch that the host's copy names none of. What Flume launches by itself waits instead, and the log says so once: an offer is left untaken, a settled take keeps its lease, a base place's fix stays live, and a launch for notes stays owed. Each is asked again at the next look or settle.

A drop's end holds the words "its caller dropped it", as the event does.

### 14. The commands ask `flume host`

A command that builds a core sends itself to `flume host`'s socket as one ask: an id, its arguments, its environment, its folder and the files that it reads. `flume host` runs it and answers with its output and its exit. The words are parsed in the command's own process first, so words that do not parse ask nothing. Where no `flume host` answers, the command refuses and changes nothing (`each-command-of-flume-asks-flume-host@8e86b6dc83af`).

An id runs once. The newest 256 answers are kept, so a command that got no answer asks again with its id and gets the first one. While the command runs, its client gets a line each ten seconds and shows it on its error stream, `flume wait` only the first. A client that leaves ends only its `flume wait`; anything else runs on. The hooks and `flume host` itself run in their own process.

`relay` and `open` do too: they are the person's screen and keys, and no act of Flume's on a place. They refuse where no `flume host` answers, before they do anything. They read the place through its socket and write no event. What they type or open is the person's own, asked for at that moment.

No line of the log and no refusal holds the command's environment or a secret of it.

The service manager starts `flume host` (`the-service-manager-starts-each-resident@ee06cbb8fdaa`). A read starts none, and a hook never does.

- Not taken: a request of its own for each command over the socket. The code of each command would stand twice, once to ask and once to answer.

### 15. What a hook leaves in the place's folder

A hook or the wrapper of a command's run writes one file, `messages/<id>.json` in the place's folder, mode 0600, whether or not `flume host` answers, and then tells it. The id is a UUID version 7 that the hook makes. It finds the folder by `FLUME_RECORD`, and only where the start's record is its own. The messages are both acks, a dialog's opening and end, a refused command, a failed turn, a session's end, the usage windows and an exit code.

`flume host` takes them in, in the order left: at its start, when it is told, before a client's settle, and before it answers a status. The file is removed once its turn is written. A message taken in again under its id changes nothing.

A message that the place refuses, such as one of a run that ended, is said in the log and removed. One that does not read stays, and `flume status` names it in the place's `cannot_read`, with one that waits. Those names stand in `flume host`'s memory and are made anew at each look.

A status ask waits until each message that stands when it arrives is taken in or refused, and for no act and no settle. Asks at one time share one read (`flume-host-answers-status-from-the-status-it-keeps@a96f80c21a4f`).

Each start gets `FLUME_RECIPIENT`, its own address, and no terminal call passes on the variables of another start. So a command that an agent runs is told as that agent's.

### 16. A member's move and a live control

A move is claimed, taken and answered by three events, since its act can fail after the claim (`flume-host-does-a-members-move-once-while-its-question-takes-it@0c6e7ecf40a8`):

- `MoveClaimed` is in the turn that decides the move, only while its question takes it.
- `MoveApplied` is in the first turn that changes the place for it.
- `v1.MoveAnswered` ends the claim. No other write lets go of one.

A live control changes the place or the stream, and is answered with it. A control whose change stands already is only answered (`flume-host-does-each-live-control-once-and-its-record-decides-the-answer@f7cf9217f4aa`).

A question is asked by one event, with its id, its key, its words, its moves and its addressee, and ended by one, whoever answered. Its words and moves are what it was asked with. `AnswerReceived` alone answers the question of a stop-short, in the place's facts too. `QuestionAnswered` answers each other question.

### 17. What the events mean where two readings are near

- **An agent left in its pane.** `AgentLeft` is the close of a session whose conversation was let go before. Else it is the stage's end, with the end that it owes.
- **A wait for room** is an event for a place that is being made as for a live one. A place whose work is over has none.
- **A retry that starts a waiting stage over** says `RoomWaitEnded` for each wait for room that it ends, before its `RetryRequested`.
- **An agent that hibernates because its kept-open time passed** counts as hibernated from when its agent ended.
- **A tidied place that waits for its readers** keeps the name that its first tidy gave it. A later tidy lets go of it only once no end is owed.
- **A stage that Flume ended for its idle agent.** `SessionIdled` says since when the agent was idle, and the end that is owed holds that time too.
- **A session that never started** is stopped by the `TransitionApplied` of the tick that ends its stage, so nothing of it starts later.
- **What named a terminal** is what named it at the first start that opened in it.
- **An earlier submission's end** is one event wherever a later submission takes its place, with the verdict that the place told.
- **Work sent back.** The place keeps the words for its next start until the next send-back, and an agent's start does not take them away. A send-back by a decision with no words lets go of the words that a statechart place holds: a command that passed took the conflict in.
- **A command stage's delivery** lets go of its stage's count, as an agent's does.
- **A base place** always follows its branch's takes.
- **A process or a terminal that Flume does not know** is null in `AgentLeft`, `AgentRegistered` and `ConversationProcessesRead`, and never a made-up name.

### 18. Work has no hold

Work that does not run says what it waits for, and nothing else keeps it back (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`). So there is no command `flume hold`, no option `--hold` or `--hold-submission`, no `hold` of the MCP tool, no move `hold` and no state of a stage on hold.

| what a caller wants | what does it |
|---|---|
| other work must come first | the unit's `waits` in the plan |
| a person reads before the next stage | the kind's wait, below |
| a person wants it to rest | `flume stop`, and a retry starts it again |
| somebody has the question | the take on its answer |

A stage that its kind declares to wait is a question to the caller, which a retry of that stage answers. Its reason is `kind_waits`, its words name the stage, and it stalls after five minutes as each wait on the caller does.

`v1.QuestionHeld` and `v1.QuestionHoldEnded` are readable, and Flume writes neither. A `v1.MoveMade` of `hold` is answered not done, with the words that work has no hold. An offer whose `hold_submission` is true is refused.

What Flume does to know a start's processes is no hold of work. The published events call it tracking, and the code and the rule keep their word for it.

**An answer that names the work that comes first is put off** until Flume is on main, because no caller needs it to land this work. The published events hold its fields, `prerequisites` among them, so that no later version is needed: Flume writes `prerequisites` empty. Until then a base place waits on its caller, and asks for its submission only while no place on its branch is live.

### 19. Which branch a launch goes on from

The branch is always the one that the kind and the name give (`one-live-place-for-each-repository-kind-and-name@9fadf89634de`).

| the launch | the branch | what happens |
|---|---|---|
| names a head | stands at that head, whoever made it | it is taken up. Its record goes with it where Flume kept it. |
| names a head | stands at another head, or does not stand | refused, naming the branch and where it stands |
| names no head | stands | refused, naming the branch and its head |
| any | does not stand | the new place starts from the base |

A place starts at its first stage. Each refusal comes before anything is made.

**A launch that finds its own unit's branch with no head named, and a kept branch that moves aside, are put off** until Flume is on main. A refusal names the branch and its head, so its caller can take it up by them.

## The states of a place

Each request in each state, as the engine answers it. `crates/flume-conformance/src/engine/requests.rs` holds this table as cases and asks each of them.

| state | when |
|---|---|
| **creating** | the place is being made, or its setup has not begun its first stage |
| **waiting** | it waits on its caller: it was stopped, a decision stands, or a base place has no live place on its branch |
| **lost** | a conversation whose agent is gone |
| **on work** | a base place with a live place on its branch |
| **queued** | the current stage waits for room |
| **quiet**, **working** | the current stage's agent runs, and is quiet or works |
| **short** | the current stage stopped short needing an answer, and its agent is kept open |
| **short, hibernated** | the same, with its agent ended and its session kept for the answer |
| **hibernating** | the current stage's agent ended and its session is kept, with no question |
| **submitted** | the merge queue holds an entry of the place |
| **over** | its work is over, and something keeps the place |
| **tidied** | nothing of it stands on this host |

**T** is taken. **S** answers and changes nothing. **R** is refused, with the reason. A forced request is named with `!` where it differs.

| request | T | S | R |
|---|---|---|---|
| **launch** of the same name | tidied | | each other state: the place already stands |
| **drop** | waiting, lost, queued, quiet, short, hibernated, submitted; working with `!` | creating, over | working: not quiet. A base place on work: naming the live places. Tidied while an end of it waits for its reader: naming it |
| **done**, of a kind that lands nothing | as *drop* | creating, over, tidied | working: not quiet |
| **done**, of a kind that lands | | tidied | each other state: the kind lands |
| **finish** a conversation | lost, quiet, hibernating; working with `!` | | working: not quiet. Each other state, and each kind with no conversation: it runs none |
| **message** to an agent's place | each state but over and tidied | | over, tidied: the work is over |
| **message** to a base place | | | it runs no agent |
| **answer** by key, by a message or a retry | short, hibernated or not | | each other state: it waits on no such answer |
| **needs**, an agent's own | quiet, working | | short: it is not running. Each other state: no live agent |
| **priority** | each live state | the priority stands as asked | creating, over, tidied |
| **move** to a stream | each live state | | creating, over, tidied |
| **decide** a statechart's decision | a decision stands | | each other kind and state |
| **hibernate** | quiet, short; working with `!` | | working: not quiet. Else: no live agent |
| **resume** | hibernating | | short, hibernated: its answer resumes it. Else: nothing to resume |
| **take** the base | a base place that waits or is on work | | submitted: the submission is open. Each other kind: no base place |
| **retry** a stage, with words or not | waiting, lost, queued, short, hibernated, submitted | | quiet, working, forced or not: a retry ends no working session. Creating, over, tidied. A base place: it has no stage. A statechart's: naming its runs |
| **retry** the submission, of a kind that lands | as *retry* a stage; of a base place, waiting or submitted | | a base place on work: once no place on its branch is live. A kind that lands nothing: it has no submission |
| **stop** | quiet, short, hibernated; working with `!` | | working: not quiet. Else: no live agent |

A request that is asked while an act of the place runs:

| while this act runs | taken | changes nothing | refused |
|---|---|---|---|
| `run_setup` | message | drop | stop: no live agent. Retry, priority |
| `open_agent` | stop with `!`, message | drop | stop: not quiet. Retry |
| `close_agent` | drop, stop, message | | retry: the agent has begun |
| `hand_words` | drop, stop and retry with `!`, priority | | each of the three unforced: not quiet. A second answer: the first is being taken |
| `submit` | drop, retry a stage, message | | stop: no live agent |
| `take_base` | drop | take | retry the submission: the take is open |
| `remove_place` | | | retry and message, once the act ended: the work is over |

What each act that fails leaves:

| act | what is left |
|---|---|
| `run_setup` | the stage waits on readiness, and the place waits on its caller |
| `open_agent` | the stage never began, and the place waits on its caller |
| `close_agent` | the stage runs on, and the asker gets the words |
| `hand_words` | the stage waits on its answer still, and the asker gets the words |
| `submit` | the asker gets the words, and the place waits on its caller |
| `take_base` | the place waits on its caller |
| `remove_place` | the place is kept, with the words, and is tried again at the next settle |

## Where each fact goes

`HOMES`, in `crates/flume-seams/src/homes.rs`, has a row for each of the 320 facts of a place's state, and for 8 facts that events alone say: named work with its 6 fields, and who stopped a stage. It is a table to read by. No code strips or fills a state by it, since the state is the fold. The test `each_fact_of_a_place_has_one_home` holds it to the types of the state: each field has one row.

By home: 234 rows in events of the drive's store, 44 worked out at the read, 28 in events of the computer's own store, and 22 in a material. A material holds what the drive's store may not, since that store syncs: a repository's content, an agent's transcript, a screen, a log or environment values. A row whose home is worked out, or that `unsaid` lists, is read again from outside or from the other facts.

No row has a test of its own. That a state reads back is held by the fold's own check at each write (decision 2), which every test that changes a place runs, and by the tests `a_place_reads_back_from_its_events` and `a_place_reads_the_same_after_flume_host_starts_again`.

| # | fact | home | where |
|---|---|---|---|
| 1 | `HeldState.phase` | the drive's store | WorktreeCreated.act_id; PlaceEnded.outcome; WorktreeRemoved.act_id; PlaceTidied |
| 2 | `HeldState.readiness` | the drive's store | ReadinessStepFinished.step, .passed; the output in .output_file |
| 3 | `HeldState.current` | worked out at the read | the stage of the newest StageStarted or open RoomWaitBegan |
| 4 | `HeldState.failures` | the drive's store | ActEnded.outcome, .external_message of a close |
| 5 | `HeldState.priority` | the drive's store | PlaceLaunched.priority; PlacePriorityChanged.priority |
| 6 | `HeldState.priority_from` | the drive's store | PlaceLaunched.priority_source, .priority_control; PlacePriorityChanged.source, .control |
| 7 | `HeldState.shown` | the computer's store | CluesShown.clues |
| 8 | `HeldState.role` | the drive's store | PlaceLaunched.role |
| 10 | `HeldState.waiting` | the drive's store | WaitBegan.wait_id, .waiting_on (person); WaitEnded.wait_id |
| 11 | `HeldState.stall_after` | the drive's store | PlaceLaunched.stall_after_seconds |
| 12 | `HeldState.unwoken` | the drive's store | RoleWakeFailed.role, .reason; RoleWakeFailureEnded.role |
| 13 | `HeldState.moves` | the drive's store | AccountChanged.stage |
| 14 | `HeldState.unsettled` | the drive's store | StartSettingsDiffered.run_id |
| 15 | `HeldState.uncarried` | the drive's store | ConversationCarryFailed.run_id |
| 16 | `HeldState.terminals` | the computer's store | TerminalUsed.terminal |
| 17 | `HeldState.forecast` | the drive's store | ForecastChanged.forecast |
| 18 | `HeldState.fixes` | the drive's store | FixLaunched.fix_number; FixEnded.fix_number |
| 19 | `HeldState.contested` | the drive's store | WaitBegan.contest; WaitEnded.wait_id |
| 20 | `HeldState.done_moves` | the drive's store | MoveClaimed.move_id |
| 21 | `HeldState.answered_controls` | the drive's store | v1.LiveControlAnswered.id, .done, .words, .host, .at |
| 22 | `PlaceRecord.id` | the computer's store | PlaceRegistered.path |
| 23 | `PlaceRecord.repository` | the computer's store | PlaceRegistered.repository_path |
| 24 | `PlaceRecord.location` | the computer's store | PlaceRegistered.location_path |
| 25 | `PlaceRecord.address` | the drive's store | PlaceLaunched.repository |
| 26 | `PlaceRecord.name` | the drive's store | PlaceLaunched.place_name |
| 27 | `PlaceRecord.branch` | the drive's store | PlaceLaunched.branch |
| 28 | `PlaceRecord.base` | the drive's store | PlaceLaunched.base_branch |
| 29 | `PlaceRecord.kind` | a material | PlaceLaunched.kind_file; its .stages and .uses_merge_queue in the event |
| 30 | `PlaceRecord.declared` | the drive's store | PlaceLaunched.declared_by |
| 31 | `PlaceRecord.kind_from` | the drive's store | PlaceLaunched.kind_source |
| 32 | `PlaceRecord.base_revision` | the drive's store | PlaceLaunched.base_revision; BaseRevisionChanged.revision |
| 33 | `PlaceRecord.base_from` | the drive's store | PlaceLaunched.base_source; BaseRevisionChanged.source |
| 34 | `PlaceRecord.binding` | the drive's store | PlaceLaunched.binding |
| 35 | `PlaceRecord.brief` | the drive's store | PlaceLaunched.brief |
| 36 | `PlaceRecord.mark` | the drive's store | PlaceLaunched.mark |
| 37 | `PlaceRecord.settings` | a material | PlaceLaunched.settings_file |
| 38 | `PlaceRecord.every_stage` | a material | PlaceLaunched.settings_file |
| 39 | `PlaceRecord.repository_settings` | a material | PlaceLaunched.settings_file |
| 40 | `PlaceRecord.repository_agents` | a material | PlaceLaunched.settings_file |
| 44 | `PlaceRecord.recipients` | the drive's store | PlaceLaunched.recipients |
| 45 | `PlaceRecord.recipients_from` | the drive's store | PlaceLaunched.recipients_source |
| 46 | `PlaceRecord.stream` | the drive's store | PlaceLaunched.stream, .stream_source, .stream_selector, .stream_control; PlaceStreamChanged.stream |
| 47 | `PlaceRecord.intent` | the drive's store | PlaceLaunched.intent, .launch_id |
| 48 | `PlaceRecord.fixes_as` | the drive's store | PlaceLaunched.fix_kind |
| 49 | `PlaceRecord.fix_of` | the drive's store | PlaceLaunched.fix_reference |
| 50 | `PlaceRecord.notes_of` | the drive's store | PlaceLaunched.notes_reference |
| 51 | `PlaceRecord.token` | the drive's store | PlaceLaunched.delivery_key_random_part |
| 52 | `PlaceRecord.drive` | worked out at the read | the drive whose store holds the PlaceLaunched |
| 53 | `PlaceRecord.params` | a material | PlaceLaunched.params_file |
| 54 | `PlaceRecord.claims_origin` | the drive's store | PlaceLaunched.claims_origin |
| 339 | `PlaceRecord.launch_id` | the drive's store | PlaceLaunched.launch_id |
| 340 | `PlaceRecord.take_up` | a material | PlaceLaunched.settings_file |
| 55 | `CheckoutHeld.repository` | the computer's store | CheckoutRegistered.repository_path |
| 56 | `CheckoutHeld.folder` | the computer's store | CheckoutRegistered.folder_path |
| 57 | `CheckoutHeld.address` | the drive's store | CheckoutAdded.repository |
| 58 | `CheckoutHeld.base` | the drive's store | CheckoutAdded.base_branch |
| 59 | `CheckoutHeld.binding` | the drive's store | CheckoutAdded.binding |
| 60 | `CheckoutHeld.revision` | the drive's store | CheckoutAdded.revision; CheckoutMoved.revision |
| 61 | `CheckoutHeld.base_from` | the drive's store | CheckoutAdded.source; CheckoutMoved.source |
| 62 | `CheckoutHeld.moved_at` | the drive's store | CheckoutMoved.at |
| 63 | `CheckoutHeld.unmoved` | the drive's store | CheckoutMoveFailed.target_revision, .reason |
| 64 | `StageHeld.name` | the drive's store | PlaceLaunched.stages |
| 65 | `StageHeld.state` | the drive's store | StageStarted.stage; AgentOpened.run_id; AgentStarted.run_id; StageRefused.stage; StageStuck.run_id; StageRecovered.run_id; StageStopped.run_id; StageEnded.outcome; StageHibernated.run_id; StageResumed.run_id; RoomWaitBegan.stage |
| 66 | `StageHeld.starts` | the drive's store | StageStarted.run_number |
| 67 | `StageHeld.refused_part` | the drive's store | StageRefused.unfilled_part |
| 68 | `StageHeld.refused_setting` | the drive's store | StageRefused.is_setting_missing, .reason |
| 69 | `StageHeld.since` | the drive's store | the .at of the event that gave the state: StageStarted.at and the others |
| 70 | `StageHeld.wait_recorded` | worked out at the read | the stage's open RoomWaitBegan |
| 71 | `StageHeld.made_from` | worked out at the read | none has one: a stage counts from its `counts` |
| 72 | `StageHeld.counts` | the drive's store | StageStarted.deliverable_baseline |
| 73 | `StageHeld.room` | the drive's store | RoomWaitBegan.stage; RoomWaitEnded.stage |
| 74 | `StageHeld.round` | the drive's store | WaitBegan.wait_id, .waiting_on (round); WaitEnded.wait_id |
| 75 | `StartHeld.n` | the drive's store | StageStarted.run_number |
| 76 | `StartHeld.started_at` | the drive's store | StageStarted.at; StageResumed.at of the newest resume |
| 77 | `StartHeld.command` | the drive's store | StageStarted.runs_command |
| 78 | `StartHeld.start_head` | the drive's store | StageStarted.branch_head |
| 79 | `StartHeld.made_from` | the drive's store | StageStarted.recorded_item_count |
| 80 | `StartHeld.words` | the drive's store | StageStarted.instructions |
| 81 | `StartHeld.identity` | the drive's store | StageStarted.stage, .run_number; AgentOpened.resume |
| 82 | `StartHeld.secret` | a material | AgentRegistered.secret_file |
| 83 | `StartHeld.program` | the drive's store | StageStarted.program |
| 84 | `StartHeld.settings` | a material | StageStarted.start_file |
| 85 | `StartHeld.start_record` | a material | StageStarted.start_file |
| 86 | `StartHeld.from` | the drive's store | StageStarted.setting_sources |
| 87 | `StartHeld.account` | the drive's store | StageStarted.pool, .account, .account_source |
| 88 | `StartHeld.record` | the computer's store | AgentRecordFound.record_path |
| 89 | `StartHeld.prompt` | the drive's store | PromptSent.prompt_file, .carried, .at; PromptReceived.at |
| 90 | `StartHeld.begun_at` | the drive's store | AgentStarted.at |
| 91 | `StartHeld.first_quiet` | the computer's store | AgentRead.quiet_since_at |
| 92 | `StartHeld.last_head` | the drive's store | BranchHeadMoved.branch_head |
| 93 | `StartHeld.last_head_move` | the drive's store | BranchHeadMoved.at |
| 94 | `StartHeld.past_limit` | worked out at the read | the start's times and its stage's limit, at each look |
| 95 | `StartHeld.printed` | the computer's store | AgentRegistered.printed_file |
| 96 | `StartHeld.opening` | worked out at the read | the open ActStarted that opens the agent |
| 97 | `StartHeld.group` | the drive's store | StageStarted.group |
| 98 | `StartHeld.may_name` | the drive's store | StageStarted.allowed_addressees |
| 99 | `StartHeld.dialog` | a material | AgentDialogOpened.dialog_file; AgentDialogClosed.run_id |
| 100 | `StartHeld.conversation` | the drive's store | StageStarted.earlier_conversation |
| 101 | `StartHeld.session` | the drive's store | StageStarted.session_name, .session_source |
| 102 | `StartHeld.label` | the drive's store | StageStarted.label, .label_source |
| 103 | `StartHeld.terminal` | the computer's store | AgentRegistered.terminal |
| 104 | `StartHeld.stream` | the drive's store | StageStarted.stream |
| 105 | `StartHeld.own` | the drive's store | StageStarted.program_settings_status |
| 106 | `StartHeld.answered` | the drive's store | AnswerReceived.run_id |
| 107 | `StartHeld.hibernated` | the drive's store | StageHibernated.reason, .at |
| 108 | `StartHeld.resumes` | the drive's store | StageResumed.resume, .resumed_by, .at |
| 109 | `StartHeld.handing` | worked out at the read | the open ActStarted that hands words |
| 111 | `StartHeld.counts` | the drive's store | StageStarted.deliverable_baseline |
| 112 | `StartHeld.boom` | the drive's store | StageStarted.boom_entry |
| 113 | `StartHeld.asked` | the drive's store | AnswerReceived.deliverable_baseline |
| 114 | `StartHeld.span` | worked out at the read | the span id made from the StageStarted of its run |
| 115 | `StartHeld.asking_since` | the computer's store | AgentRead.asking_since_at |
| 116 | `StartHeld.waiting_read` | the computer's store | AgentRead.waiting_since_at |
| 117 | `StartHeld.unread_since` | the computer's store | AgentRead.unread_since_at |
| 118 | `StartHeld.own_work_since` | the computer's store | AgentRead.own_work_since_at |
| 119 | `StartHeld.unanswered` | the computer's store | AgentRead.unanswered_since_at |
| 120 | `StartHeld.observed` | the computer's store | AgentRead.exited |
| 121 | `StartHeld.outlives_since` | the computer's store | AgentRead.outlives_since_at |
| 122 | `StartHeld.ended_quiet_at` | the computer's store | AgentRead.ended_quiet_at |
| 123 | `StartHeld.named` | the computer's store | SessionNamed.run_id |
| 124 | `RoomWait.order` | the computer's store | StageOrdered.order |
| 125 | `RoomWait.words` | the drive's store | RoomWaitBegan.instructions |
| 126 | `RoomWait.carry` | the drive's store | RoomWaitBegan.earlier_conversation |
| 127 | `RoomWait.live` | the computer's store | ConversationProcessesRead.processes |
| 128 | `RoomWait.live_unread` | the computer's store | ConversationProcessesRead.unread_words |
| 129 | `RoomWait.left` | worked out at the read | the terminal, at the next look |
| 130 | `CarryFrom.start` | the drive's store | RoomWaitBegan.earlier_conversation (its run_id) |
| 131 | `CarryFrom.cause` | the drive's store | RoomWaitBegan.earlier_conversation (its cause) |
| 132 | `CarryFrom.carry` | the drive's store | RoomWaitBegan.earlier_conversation (its carried) |
| 133 | `CarryFrom.why` | the drive's store | RoomWaitBegan.earlier_conversation (its words) |
| 134 | `CarryFrom.resumed_by` | the drive's store | RoomWaitBegan.earlier_conversation (its resumed_by) |
| 135 | `RoundHeld.began` | the drive's store | WaitBegan.round_start_boom_entry |
| 136 | `RoundHeld.since` | the drive's store | WaitBegan.waiting_since_at |
| 137 | `RoundHeld.waiting` | the drive's store | WaitChanged.unanswered_claims |
| 138 | `RoundHeld.unread` | the drive's store | WaitChanged.reason |
| 139 | `RoundHeld.taken` | the drive's store | WaitEnded.round_end_boom_entry |
| 140 | `StageEnd.head` | the drive's store | StageEnded.branch_head |
| 141 | `StageEnd.words` | the drive's store | StageEnded.closing_message |
| 142 | `StageEnd.needs` | the drive's store | StageEnded.stop_short_reason |
| 143 | `StageEnd.addressee` | the drive's store | StageEnded.addressee |
| 144 | `StageEnd.commits` | the drive's store | StageEnded.undelivered_commits |
| 145 | `StageEnd.group` | the drive's store | StageEnded.group |
| 146 | `StageEnd.report` | a material | StageEnded.report_file |
| 147 | `StageEnd.last_words` | a material | StageEnded.last_words_file |
| 148 | `StageEnd.made` | a material | StageEnded.recorded_items_file |
| 342 | `StageEnd.commit_count` | the drive's store | StageEnded.undelivered_commit_count |
| 149 | `StageEnd.ran` | a material | StageEnded.output_file; the exit code in .exit_code |
| 150 | `StageEnd.screen` | a material | ScreenRead.screen_file |
| 151 | `StageEnd.unsettled` | the drive's store | StageEnded.settings_difference |
| 152 | `StageEnd.left_in_pane` | the computer's store | AgentLeft.end |
| 153 | `StageEnd.open_until` | the drive's store | SessionKeptOpen.until_at |
| 154 | `StageEnd.closed` | the drive's store | SessionClosed.reason, .at |
| 155 | `StageEnd.idle_since` | the drive's store | SessionIdled.at |
| 156 | `StageEnd.no_round_on` | the drive's store | StageEnded.claims_origin_without_round |
| 157 | `SubmissionHeld.due` | the drive's store | SubmissionRequested.at |
| 158 | `SubmissionHeld.submits` | the drive's store | SubmissionQueued.submission_number |
| 159 | `SubmissionHeld.id` | the drive's store | SubmissionQueued.queue_entry |
| 160 | `SubmissionHeld.request` | the drive's store | SubmissionQueued.queue_request_id |
| 161 | `SubmissionHeld.before` | the drive's store | SubmissionQueued.previous_queue_entry |
| 162 | `SubmissionHeld.submitting` | worked out at the read | the open ActStarted that submits |
| 163 | `SubmissionHeld.cut_off` | worked out at the read | an open ActStarted that submits, of a run of flume host that ended |
| 164 | `SubmissionHeld.send_backs` | the drive's store | WorkSentBack.sent_back_count |
| 165 | `SubmissionHeld.verdict` | the drive's store | SubmissionEnded.outcome, .landed_revision, .merge_queue_message, .conflict_paths_file, .queue_entries, .worktree_removed, .branch_removed |
| 166 | `SubmissionHeld.onto` | the drive's store | SubmissionEnded.base_revision |
| 167 | `SubmissionHeld.waiting` | the drive's store | SubmissionBlocked.reason |
| 168 | `SubmissionHeld.waiting_since` | the drive's store | SubmissionBlocked.at |
| 169 | `SubmissionHeld.unread` | worked out at the read | the merge queue, at the next look |
| 170 | `SubmissionHeld.passed_over` | worked out at the read | the merge queue, at the next look |
| 171 | `SubmissionHeld.landing_refused` | the drive's store | LandingRefused.refused_operation |
| 172 | `TakeHeld.takes` | the drive's store | TakeRequested.take_number |
| 173 | `TakeHeld.revision` | the drive's store | TakeQueued.base_revision |
| 174 | `TakeHeld.asked` | the drive's store | TakeRequested.at |
| 175 | `TakeHeld.id` | the drive's store | TakeQueued.queue_entry |
| 176 | `TakeHeld.request` | the drive's store | TakeQueued.queue_request_id |
| 177 | `TakeHeld.before` | the drive's store | TakeQueued.previous_queue_entry |
| 178 | `TakeHeld.verdict` | the drive's store | TakeEnded.outcome, .landed_revision, .merge_queue_message, .conflict_paths_file, .queue_entries |
| 179 | `TakeHeld.held` | the drive's store | LandingRefused.reason |
| 180 | `TakeHeld.asking` | worked out at the read | the open ActStarted that takes |
| 181 | `TakeHeld.cut_off` | worked out at the read | an open ActStarted that takes, of a run of flume host that ended |
| 182 | `TakeHeld.follows` | the drive's store | PlaceLaunched.takes_base_after_landing |
| 183 | `TakeHeld.fix_waits` | the drive's store | WaitBegan.wait_id, .waiting_on (work) |
| 184 | `TakeHeld.head` | the drive's store | TakeEnded.branch_head |
| 185 | `ChartHeld.template` | a material | PlaceLaunched.template_file |
| 186 | `ChartHeld.words` | the drive's store | WorkSentBack.correction_needed |
| 187 | `ChartHeld.over` | worked out at the read | the statechart's state after the newest TransitionApplied |
| 188 | `ChartHeld.decisions` | worked out at the read | the statechart's state and its template |
| 189 | `ObjectHeld.regions` | the drive's store | TransitionApplied.regions |
| 190 | `ObjectHeld.entered_at` | the drive's store | TransitionApplied.at |
| 191 | `ObjectHeld.counters` | the drive's store | TransitionApplied.counters |
| 192 | `ObjectHeld.applied` | the drive's store | TransitionApplied.transition |
| 193 | `ObjectHeld.set_aside` | the drive's store | TransitionApplied.returnable_states |
| 194 | `AnswerGiven.id` | the drive's store | DecisionAnswered.answer_id |
| 195 | `AnswerGiven.region` | the drive's store | DecisionAnswered.region |
| 196 | `AnswerGiven.answer` | the drive's store | DecisionAnswered.answer |
| 197 | `AnswerGiven.by` | the drive's store | DecisionAnswered.answered_by |
| 198 | `AnswerGiven.at` | the drive's store | DecisionAnswered.at |
| 199 | `ChartStageHeld.entry` | the drive's store | StageEntered.entry |
| 200 | `ChartStageHeld.send_backs` | the drive's store | WorkSentBack.sent_back_count |
| 201 | `ChartSession.stage` | the drive's store | SessionAdded.stage_path |
| 202 | `ChartSession.entry` | the drive's store | SessionAdded.entry |
| 203 | `ChartSession.n` | the drive's store | SessionAdded.session |
| 204 | `ChartSession.file` | a material | SessionAdded.declaration_file |
| 205 | `ChartSession.declared` | a material | SessionAdded.declaration_file |
| 206 | `ChartSession.command` | a material | SessionAdded.declaration_file |
| 207 | `DecisionHeld.region` | worked out at the read | the statechart's state and its template |
| 208 | `DecisionHeld.state` | worked out at the read | the statechart's state and its template |
| 209 | `DecisionHeld.kind` | worked out at the read | the statechart's state and its template |
| 210 | `DecisionHeld.answers` | worked out at the read | the statechart's state and its template |
| 211 | `DecisionHeld.shows` | worked out at the read | the statechart's state and its template |
| 212 | `DecisionHeld.since` | worked out at the read | the statechart's state and its template |
| 213 | `TraceHeld.trace` | the drive's store | PlaceLaunched.place_id |
| 214 | `TraceHeld.from` | the drive's store | PlaceLaunched.at |
| 215 | `TraceHeld.span` | worked out at the read | the span id made from its PlaceLaunched |
| 216 | `TraceHeld.ended` | worked out at the read | the time of the place's PlaceEnded |
| 217 | `WaitHeld.span` | worked out at the read | the span id made from its WaitBegan or RoomWaitBegan |
| 218 | `WaitHeld.stage` | worked out at the read | WaitBegan.stage, RoomWaitBegan.stage |
| 219 | `WaitHeld.on` | worked out at the read | WaitBegan.waiting_on; the host for a RoomWaitBegan |
| 220 | `WaitHeld.for_move` | worked out at the read | WaitBegan.awaited_move |
| 221 | `WaitHeld.since` | worked out at the read | the time of its WaitBegan or RoomWaitBegan |
| 223 | `WaitHeld.stalled` | worked out at the read | a WaitStalled of its wait |
| 230 | `Waiting.on` | the drive's store | WaitBegan.awaited_move |
| 231 | `Waiting.stalled` | the drive's store | WaitStalled.at |
| 232 | `WaitingOn.act` | worked out at the read | the place's stages, submission and questions, once each is an event |
| 233 | `WaitingOn.stage` | worked out at the read | the place's stages, submission and questions, once each is an event |
| 234 | `WaitingOn.why` | worked out at the read | the place's stages, submission and questions, once each is an event |
| 235 | `WaitingOn.since` | worked out at the read | the place's stages, submission and questions, once each is an event |
| 236 | `WaitingOn.words` | worked out at the read | the place's stages, submission and questions, once each is an event |
| 237 | `WaitingOn.open_until` | worked out at the read | the place's stages, submission and questions, once each is an event |
| 238 | `WaitingOn.closed` | worked out at the read | the place's stages, submission and questions, once each is an event |
| 239 | `EndHeld.read_at` | the drive's store | the .at of the end's event: StageStuck.at, SubmissionEnded.at, TakeEnded.at, WaitLimitPassed.at, WaitStalled.at, PlaceEnded.at |
| 240 | `EndHeld.delivery_recorded` | worked out at the read | the end's key among v4.Delivery |
| 241 | `EndHeld.answer` | the drive's store | AnswerReceived.delivery_method, .end_key, .answer_text, .answered_by, .sent_at, .at |
| 242 | `EndHeld.claim` | worked out at the read | the open ActStarted that hands an answer |
| 243 | `EndOf.Stage.stage` | the drive's store | StageStarted.stage |
| 244 | `EndOf.Stage.start` | the drive's store | StageStarted.run_number |
| 245 | `EndOf.Stage.state` | the drive's store | StageEnded.outcome |
| 246 | `EndOf.Stage.quiet_from` | the drive's store | StageStuck.quiet_since_at |
| 247 | `EndOf.Stage.answered` | the drive's store | StageEnded.answer_count |
| 248 | `EndOf.Stage.end` | the drive's store | StageEnded.end_number and its other fields, as the rows of StageEnd give them |
| 249 | `EndOf.Submission.submit` | the drive's store | SubmissionEnded.submission_number |
| 250 | `EndOf.Submission.verdict` | the drive's store | SubmissionEnded.outcome |
| 251 | `EndOf.Take.take` | the drive's store | TakeEnded.take_number |
| 252 | `EndOf.Take.verdict` | the drive's store | TakeEnded.outcome |
| 253 | `EndOf.Stall.since` | the drive's store | WaitBegan.waiting_since_at |
| 254 | `EndOf.Stall.waiting` | the drive's store | WaitBegan.awaited_move |
| 255 | `EndOf.Stall.answerer` | the drive's store | WaitStalled.answerer |
| 256 | `EndOf.Stall.stop_short` | the drive's store | WaitStalled.question_id |
| 257 | `EndOf.Stall.answerer_read` | the drive's store | WaitStalled.answerer_unknown_reason |
| 259 | `EndOf.Unread.stage` | the drive's store | WaitBegan.stage |
| 260 | `EndOf.Unread.start` | the drive's store | WaitBegan.run_id |
| 261 | `EndOf.Unread.since` | the drive's store | WaitBegan.waiting_since_at |
| 262 | `EndOf.Unread.unread` | the drive's store | WaitBegan.reason |
| 263 | `EndOf.OwnWork.stage` | the drive's store | WaitBegan.stage |
| 264 | `EndOf.OwnWork.start` | the drive's store | WaitBegan.run_id |
| 265 | `EndOf.OwnWork.since` | the drive's store | WaitBegan.waiting_since_at |
| 266 | `EndOf.OwnWork.tasks` | the drive's store | WaitBegan.agent_tasks |
| 267 | `EndOf.Outlives.stage` | the drive's store | WaitBegan.stage |
| 268 | `EndOf.Outlives.start` | the drive's store | WaitBegan.run_id |
| 269 | `EndOf.Outlives.since` | the drive's store | WaitBegan.waiting_since_at |
| 270 | `EndOf.Over.over` | the drive's store | PlaceEnded.outcome, .landed_revision |
| 271 | `EndOf.Over.words` | the drive's store | PlaceEnded.reason |
| 341 | `EndOf.Over.head` | the drive's store | PlaceEnded.branch_head |
| 272 | `EndOf.Nothing.words` | the drive's store | PlaceEnded.reason |
| 273 | `EndOf.Nothing.head` | the drive's store | PlaceEnded.branch_head |
| 274 | `Phase.Over.over` | the drive's store | PlaceEnded.outcome, .landed_revision |
| 275 | `Phase.Gone.over` | the drive's store | PlaceEnded.outcome, .landed_revision |
| 276 | `Phase.Tidied.over` | the drive's store | PlaceEnded.outcome, .landed_revision |
| 277 | `Phase.Making.by` | worked out at the read | the open ActStarted that makes the place |
| 278 | `Phase.Over.kept` | worked out at the read | the newest ActEnded of the tidy, and a fresh look at the place |
| 279 | `Phase.Gone.at` | the drive's store | WorktreeRemoved.at |
| 280 | `Phase.Tidied.at` | the drive's store | PlaceTidied.at |
| 281 | `Phase.Tidied.pending_for` | worked out at the read | each v4.Delivery with no v4.Confirmation |
| 282 | `HoldHeld.identity` | the computer's store | ProcessTrackingStarted.run_id, .resume |
| 283 | `HoldHeld.scope` | the computer's store | ProcessTrackingStarted.scope |
| 284 | `HoldHeld.unscoped` | the computer's store | ProcessTrackingStarted.unscoped_words |
| 285 | `HoldHeld.ended_at` | the computer's store | ProcessTrackingEnded.at |
| 286 | `HoldHeld.secret` | a material | ProcessTrackingStarted.secret_file |
| 287 | `ForecastHeld.at` | the drive's store | ForecastChanged.at |
| 288 | `ForecastHeld.forecast` | the drive's store | ForecastChanged.branch_head, .base_revision, .forecast, .conflict_paths_file, .queue_entries, .merge_queue_message |
| 289 | `BaseFix.number` | the drive's store | FixLaunched.fix_number |
| 290 | `BaseFix.name` | the drive's store | FixLaunched.place_name |
| 291 | `BaseFix.place` | the drive's store | FixLaunched.fix_place |
| 292 | `BaseFix.cause` | the drive's store | FixLaunched.fix_cause |
| 293 | `BaseFix.launched` | the drive's store | FixLaunched.at |
| 294 | `BaseFix.onto` | the drive's store | FixLaunched.base_revision |
| 295 | `BaseFix.ended` | the drive's store | FixEnded.outcome, .landed_revision, .reason |
| 296 | `ContestedHeld.cause` | the drive's store | WaitBegan.contest (its cause) |
| 297 | `ContestedHeld.queue` | the drive's store | WaitBegan.contest (its queue) |
| 298 | `ContestedHeld.with` | the drive's store | WaitBegan.queue_entries |
| 299 | `ContestedHeld.onto` | the drive's store | WaitBegan.contest (its onto) |
| 300 | `ContestedHeld.files` | a material | WaitBegan.contest (its files_file) |
| 301 | `ContestedHeld.words` | the drive's store | WaitBegan.reason |
| 302 | `ContestedHeld.since` | the drive's store | WaitBegan.waiting_since_at |
| 303 | `AccountMove.on` | the drive's store | AccountChanged.changed_for |
| 304 | `AccountMove.from` | the drive's store | AccountChanged.from_account |
| 305 | `AccountMove.to` | the drive's store | AccountChanged.to_account |
| 306 | `AccountMove.why` | the drive's store | AccountChanged.reason |
| 307 | `AccountMove.at` | the drive's store | AccountChanged.at |
| 308 | `AccountMove.carried` | the drive's store | AccountChanged.conversation_carried |
| 309 | `AccountMove.window` | the drive's store | AccountChanged.usage_window |
| 310 | `AccountMove.until` | the drive's store | AccountChanged.account_full_until_at |
| 311 | `UnsettledStart.stage` | the drive's store | StageStarted.stage of the run |
| 312 | `UnsettledStart.start` | the drive's store | StartSettingsDiffered.run_id |
| 313 | `UnsettledStart.at` | the drive's store | StartSettingsDiffered.at |
| 314 | `UnsettledStart.unsettled` | the drive's store | StartSettingsDiffered.settings_difference |
| 315 | `UncarriedStart.stage` | the drive's store | StageStarted.stage of the run |
| 316 | `UncarriedStart.start` | the drive's store | ConversationCarryFailed.run_id |
| 317 | `UncarriedStart.at` | the drive's store | ConversationCarryFailed.at |
| 318 | `UncarriedStart.words` | the drive's store | ConversationCarryFailed.reason |
| 319 | `MoveDone.id` | the drive's store | MoveClaimed.move_id |
| 320 | `MoveDone.taken` | the drive's store | MoveClaimed.is_applied; MoveApplied.move_id |
| 321 | `MoveDone.words` | the drive's store | v1.MoveAnswered.words |
| 322 | `HeldState.named_work` | the drive's store | WaitBegan.wait_id, .waiting_on (work); WaitEnded.wait_id |
| 323 | `NamedWork.work` | the drive's store | WaitBegan.prerequisite |
| 324 | `NamedWork.question` | the drive's store | WaitBegan.question_id |
| 325 | `NamedWork.since` | the drive's store | WaitBegan.waiting_since_at |
| 326 | `NamedWork.unread` | the drive's store | WaitChanged.reason |
| 327 | `NamedWork.end` | the drive's store | WaitEnded.prerequisite_end |
| 328 | `NamedWork.answer` | the drive's store | QuestionAnswered.answer_text, .prerequisites, .answered_by; for a retry RetryRequested.target, .stage |
| 329 | `StageHeld.stopped_by` | the drive's store | StopRequested.requested_by |
| 330 | `StageHeld.sent_back` | the drive's store | WorkSentBack.correction_needed |
| 331 | `StageHeld.untaken` | the drive's store | RetryRequested.instructions; QuestionAsked.question_text; AgentStarted.run_id |
| 332 | `SubmissionHeld.earlier` | the drive's store | SubmissionQueued.submission_number, .queue_entry; SubmissionEnded.submission_number |
| 333 | `SubmissionHeld.request_read` | worked out at the read | SubmissionQueued.at, and the time of the last look, which flume host keeps while it runs |
| 334 | `EndOf.Submission.earlier` | worked out at the read | a SubmissionQueued after the one that ended |
| 335 | `EndOf.BranchHeld.branch` | the drive's store | WaitBegan.blocked_branch (its branch) |
| 336 | `EndOf.BranchHeld.check` | the drive's store | WaitBegan.blocked_branch (its check) |
| 337 | `EndOf.BranchHeld.file` | the drive's store | WaitBegan.blocked_branch (its path) |
| 338 | `EndOf.BranchHeld.since` | the drive's store | WaitBegan.waiting_since_at |

What only this computer needs and no place holds is in events of the store of the host too, for the reason that one record is read after a restart: the accounts, the watch, the notes, the live controls, the kept branches, the repositories and the terminals' records.

## The new events

The forms are the cloud's, in the published set. Where a published form differs from these lists, the published one stands. The first list is version 10 of the schema `flume`, 70 events. The second is version 1 of a schema of its own, `flume-host-store`, 31 events, since its events never leave the computer and one of its types is a path. In the published set, `flume-host` is another thing: the messages of `flume host`'s socket.

Every event is a closed object. Each event of the first list also holds, required:

- `place_id: place_id`
- `lease: lease?`
- `cause: cause_id`, the id of what it comes from
- `at: time`, as decision 4 says

Each event of the second list holds `at: time` and `cause: cause_id`, and `place: place_id` where the list says so.

`?` marks a value that may be null. Each field is required all the same. `[x]` is a list of at most 500.

Each event of a place, of every version, is kept whole in one table, `place_events`, and the fold reads it there. The launches, the ends, the runs and the questions have no tables of their own. A move, a live control, an offer and a lease have one each. Weir's read-only tables and its log are how Flume reads a store, and weir's commit alone checks and writes an event.

### Older forms

Flume writes the newest form of an event that it holds a place by. A place's state is built from `v10.PlaceLaunched` alone, so a place that only an older form launched has no state here. A drive's log is never rewritten, so its older events stay, and the reads of launches and ends list them. `v1.MoveAnswered` and `v5.LaunchDeclined` are the newest forms of their names. The events of versions 6, 7 and 9 are known and change nothing.

A drive whose store does not take version 10 can hold no launch: the launch is refused, naming the drive and the version.

### Version 10 of Flume's store

| event | fields | skippable | what a reader gets wrong that passes over it |
|---|---|---|---|
| `ActStarted` | `act_id: act_id`, `kind: act_kind`, `stage: stage?`, `run_id: run_id?`, `limit_seconds: int`, `input_file: file?` | no | It takes the act as not begun, and starts it a second time. |
| `ActEnded` | `act_id: act_id`, `outcome: act_result`, `external_message: text?`, `result_file: file?` | no | It holds the act open for ever, and looks at the outside again at each start. |
| `PlaceProblemFound` | `error_text: text?` | no | Its status does not say what went wrong. |
| `ReadinessStepFinished` | `act_id: act_id`, `step: name`, `passed: bool`, `output_file: file?` | no | It shows a place whose setup failed as ready, and starts a stage in it. |
| `WorktreeCreated` | `act_id: act_id`, `revision: revision` | no | It shows the place as still being made, and refuses each request of it. |
| `RetryRequested` | `target: retry_target`, `stage: stage?`, `instructions: text?`, `prerequisites: [work]`, `requested_by: address?`, `forced: bool` | no | It cannot say why an agent was ended and a fresh run began. |
| `StopRequested` | `run_id: run_id?`, `requested_by: address?`, `forced: bool` | no | It reads the agent's end as a loss, and reports the stage lost. |
| `FinishRequested` | `run_id: run_id`, `instructions: text?`, `requested_by: address?`, `forced: bool` | no | It reads the conversation's end as a loss, and does not move the place on. |
| `MoveClaimed` | `move_id: move_id`, `is_applied: bool` | no | It does a member's move a second time. |
| `MoveApplied` | `move_id: move_id` | no | It answers a move that changed the place as not done. |
| `PlaceEnded` | `launch_id: launch_id?`, `outcome: ended`, `landed_revision: revision?`, `branch_head: revision?`, `is_branch_kept: bool`, `had_nothing_to_land: bool`, `reason: text?` | no | It shows finished work as live, and starts more of it. |
| `WorktreeRemoved` | `act_id: act_id` | no | It shows a worktree that is gone, and removes it again. |
| `PlaceTidied` | none of its own | no | It keeps the place in the list of what stands on a host. |
| `PlaceLaunched` | `launch_id: launch_id?`, `planned_work: planned_work?`, `intent: intent?`, `place_name: name`, `kind: name`, `repository: repository?`, `branch: place_branch`, `base_branch: branch`, `base_revision: revision`, `base_source: base_source`, `declared_by: declared_by`, `kind_source: kind_source`, `kind_file: file`, `template_file: file?`, `settings_file: file`, `params_file: file?`, `stages: [stage]`, `uses_merge_queue: bool`, `promotion_policy: promotion_policy`, `binding: binding`, `brief: text?`, `mark: name?`, `recipients: [address]`, `recipients_source: recipients_source`, `role: address?`, `stream: name`, `stream_source: stream_source`, `stream_selector: selector?`, `stream_control: control_id?`, `priority: priority`, `priority_source: priority_source`, `priority_control: control_id?`, `stall_after_seconds: int`, `fix_kind: name?`, `fix_reference: fix_ref?`, `notes_reference: notes_ref?`, `claims_origin: name?`, `takes_base_after_landing: bool`, `delivery_key_random_part: token` | no | It does not know the place at all, and refuses each later event of it. |
| `PlacePriorityChanged` | `priority: priority`, `source: priority_source`, `control: control_id?` | no | It orders the queue by an old priority. |
| `PlaceStreamChanged` | `stream: name`, `source: stream_source`, `selector: selector?`, `control: control_id?` | no | It counts the place's next agent against the wrong stream. |
| `BaseRevisionChanged` | `revision: revision`, `source: base_source` | no | It counts a stage's commits from the wrong commit. |
| `CheckoutAdded` | `checkout_number: int`, `repository: repository?`, `base_branch: branch`, `binding: binding`, `revision: revision`, `source: base_source` | no | It shows a standing role's place without one of its repositories. |
| `CheckoutMoved` | `checkout_number: int`, `revision: revision`, `source: base_source` | no | It shows an old revision for a repository that the role reads. |
| `CheckoutMoveFailed` | `checkout_number: int`, `target_revision: revision?`, `reason: text` | yes | It does not say why a checkout is behind. Nothing is decided from it. |
| `StageEntered` | `stage_path: stage`, `entry: int` | no | It gives a stage's second entry the runs of its first. |
| `SessionAdded` | `stage_path: stage`, `entry: int`, `session: int`, `declaration_file: file` | no | It misses one of the agents that a stage's entry runs. |
| `TransitionApplied` | `transition: transition_id`, `regions: [region_state]`, `counters: [counter]`, `returnable_states: [set_aside]` | no | It holds the statechart in an old state, and offers a decision that no longer stands. |
| `DecisionAnswered` | `answer_id: transition_id`, `region: stage`, `answer: name`, `prerequisites: [work]`, `answered_by: address?` | no | It asks a person again for a decision that they made. |
| `WorkSentBack` | `stage: stage?`, `sent_back_by: sent_back_source`, `sent_back_count: int`, `correction_needed: text?` | no | It counts too few rounds of fixes, and goes past the limit. |
| `RoomWaitBegan` | `stage: stage`, `instructions: text?`, `earlier_conversation: carry?`, `deliverable_baseline: counted?` | no | It shows a stage that waits for room as one that does nothing, and drops the conversation that it carries. |
| `RoomWaitEnded` | `stage: stage` | no | It keeps the stage in the line for room, and gives it room twice. |
| `WaitBegan` | `wait_id: wait_id`, `waiting_on: wait_on`, `prerequisite: work?`, `question_id: question_id?`, `stage: stage?`, `run_id: run_id?`, `awaited_move: move?`, `waiting_since_at: time`, `reason: text?`, `agent_tasks: [own_task]`, `queue_entries: [entry]`, `contest: contest?`, `blocked_branch: blocked_branch?`, `round_start_boom_entry: int?`, `claims_origin: name?` | no | It shows a place that waits as one that does nothing, and cannot say on what it waits. |
| `WaitChanged` | `wait_id: wait_id`, `reason: text?`, `unanswered_claim_count: int?`, `unanswered_claims: [string]`, `queue_entries: [entry]` | no | It names the wrong work as what the place waits on. |
| `WaitEnded` | `wait_id: wait_id`, `prerequisite_end: work_end?`, `round_end_boom_entry: int?` | no | It shows a wait that is over, and does not move the place on. |
| `StageRefused` | `stage: stage`, `unfilled_part: name?`, `is_setting_missing: bool`, `reason: text` | no | It tries a start again and again that cannot begin. |
| `StageStarted` | `run_id: run_id`, `stage: stage`, `run_number: count`, `runs_command: bool`, `program: name`, `setting_sources: [setting_source]`, `start_file: file`, `pool: name?`, `account: name?`, `account_source: account_source?`, `branch_head: revision?`, `recorded_item_count: int`, `deliverable_baseline: counted?`, `boom_entry: int?`, `boom_entry_unread_reason: text?`, `instructions: text?`, `group: group?`, `allowed_addressees: [address]`, `earlier_conversation: conversation?`, `session_name: name?`, `session_source: session_source?`, `label: name?`, `label_source: label_source?`, `stream: name`, `program_settings_status: own_settings` | no | It does not know the run, and starts a second agent for the stage. |
| `AgentOpened` | `act_id: act_id`, `run_id: run_id`, `resume: int` | no | It shows a start whose agent never opened. |
| `PromptSent` | `run_id: run_id`, `resume: int`, `attempt: int`, `prompt_file: file`, `carried: bool` | no | It sends the prompt again. |
| `PromptReceived` | `run_id: run_id`, `resume: int` | no | It reads the agent as one that never began. |
| `AgentStarted` | `run_id: run_id`, `resume: int` | no | It ends the stage as never begun. |
| `BranchHeadMoved` | `run_id: run_id`, `branch_head: revision` | yes | It shows an old time for the agent's last commit. The next one puts it right. |
| `AgentDialogOpened` | `run_id: run_id`, `dialog_file: file` | no | It does not say that the agent waits in a dialog. |
| `AgentDialogClosed` | `run_id: run_id` | no | It says that the agent still waits in a dialog. |
| `StageLimitPassed` | `run_id: run_id`, `limit_seconds: int` | yes | It does not mark a long run as long. Nothing is ended for it. |
| `StageStuck` | `run_id: run_id`, `quiet_since_at: time`, `last_words_file: file?` | no | It shows a stage that needs its caller as one that works. |
| `StageRecovered` | `run_id: run_id` | no | It shows a stage that works again as stuck. |
| `StageStopped` | `run_id: run_id` | no | It shows a stopped stage as one that works. |
| `StageEnded` | `run_id: run_id`, `stage: stage`, `end_number: count`, `outcome: outcome`, `branch_head: revision?`, `report_file: file?`, `closing_message: text?`, `stop_short_reason: needs?`, `addressee: address?`, `last_words_file: file?`, `undelivered_commits: [revision]`, `undelivered_commit_count: int`, `recorded_items_file: file?`, `group: group?`, `exit_code: int?`, `output_file: file?`, `settings_difference: settings_difference?`, `answer_count: int`, `claims_origin_without_round: name?`, `runs_again: bool` | no | It shows a finished run as working, and never starts the next stage. |
| `StartSettingsDiffered` | `run_id: run_id`, `settings_difference: settings_difference` | no | It retries a start for ever that begins without its settings. |
| `ConversationCarryFailed` | `run_id: run_id`, `reason: text` | no | It carries a conversation again that cannot be carried. |
| `AccountChanged` | `changed_for: account_on`, `stage: stage?`, `pool: name`, `from_account: name`, `to_account: name`, `reason: account_why`, `conversation_carried: bool?`, `usage_window: name?`, `account_full_until_at: time?` | yes | It does not say why an agent runs under another account. The start names the account. |
| `SessionKeptOpen` | `run_id: run_id`, `until_at: time` | no | It refuses an answer that the open agent can take. |
| `SessionIdled` | `run_id: run_id`, `quiet_since_at: time` | no | It counts the time to hibernate from the wrong moment. |
| `SessionClosed` | `run_id: run_id`, `reason: closed_by`, `hibernation_reason: hibernated_by?` | no | It sends an answer to an agent that is gone. |
| `StageHibernated` | `run_id: run_id`, `reason: hibernated_by` | no | It shows a kept conversation as lost. |
| `StageResumed` | `run_id: run_id`, `resume: int`, `resumed_by: resumed_by`, `start_file: file` | no | It shows a conversation that works as one that sleeps, and resumes it twice. |
| `AnswerReceived` | `question_id: question_id`, `run_id: run_id`, `delivery_method: answer_act`, `end_key: end_key?`, `answer_text: text`, `prerequisites: [work]`, `answered_by: address?`, `sent_at: time?`, `deliverable_baseline: counted?` | no | It holds the stage as waiting on an answer that the agent has. |
| `SubmissionRequested` | none of its own | no | It never hands the work to the merge queue. |
| `SubmissionQueued` | `act_id: act_id`, `submission_number: int`, `queue_entry: entry_id?`, `queue_request_id: name?`, `previous_queue_entry: entry_id?` | no | It submits the same work again. |
| `SubmissionBlocked` | `reason: text` | no | It does not say why finished work is not in the queue. |
| `LandingRefused` | `refused_operation: landing_of`, `reason: text` | no | It waits on a queue that waits on a person. |
| `SubmissionEnded` | `submission_number: int`, `outcome: verdict`, `base_revision: revision?`, `landed_revision: revision?`, `merge_queue_message: text?`, `conflict_paths_file: file?`, `queue_entries: [entry]`, `worktree_removed: bool`, `branch_removed: bool` | no | It shows landed work as still in the queue. |
| `TakeRequested` | `take_number: int` | no | It takes the base in twice. |
| `TakeQueued` | `act_id: act_id`, `take_number: int`, `queue_entry: entry_id?`, `queue_request_id: name?`, `previous_queue_entry: entry_id?`, `base_revision: revision?` | no | It asks the queue for the same take again. |
| `TakeEnded` | `take_number: int`, `outcome: verdict`, `base_revision: revision?`, `landed_revision: revision?`, `merge_queue_message: text?`, `conflict_paths_file: file?`, `queue_entries: [entry]`, `branch_head: revision?` | no | It submits a branch whose base it did not take in. |
| `ForecastChanged` | `branch_head: revision`, `base_revision: revision`, `forecast: forecast`, `conflict_paths_file: file?`, `queue_entries: [entry]`, `merge_queue_message: text?` | no | It launches no fix for a conflict that comes. |
| `FixLaunched` | `fix_number: int`, `place_name: name`, `fix_place: place_id`, `fix_cause: fix_cause`, `base_revision: revision?` | no | It launches a second fix for one conflict. |
| `FixEnded` | `fix_number: int`, `outcome: fix_outcome`, `landed_revision: revision?`, `reason: text?` | no | It waits for ever on a fix that ended, and launches no other. |
| `WaitLimitPassed` | `wait_id: wait_id` | no | It reports one long wait again and again. |
| `RoleWakeFailed` | `role: address`, `reason: text` | yes | It does not say why a role was not started. The delivery still waits for the role. |
| `RoleWakeFailureEnded` | `role: address` | yes | It shows a wake as failed that is over. |
| `QuestionAsked` | `question_id: question_id`, `question_key: question_key`, `stage: stage?`, `region_state: region_state?`, `question_text: text?`, `answerer_kind: answered_by?`, `addressee: address?`, `allowed_moves: [move]` | no | It does not show that anybody must act. |
| `QuestionAnswered` | `question_id: question_id`, `answer_text: text`, `prerequisites: [work]`, `answered_by: address?` | no | It shows a question that was answered as open, and asks again. |
| `WaitStalled` | `wait_id: wait_id`, `question_id: question_id?`, `answerer: address?`, `answerer_unknown_reason: text?` | no | It reports one stalled move again and again. |

### Version 1 of the store of the host

`AccountRead` holds only what a session that Flume started reported. The host's own reading of an account is a file that Flume reads and never writes to a store. `RepositoriesChanged` with an empty list says that the drive has none any more. Flume takes no points and no pace today, so no event holds a charge; the work that builds them adds its event to this schema.

| event | fields | skippable | what a reader gets wrong that passes over it |
|---|---|---|---|
| `PlaceRegistered` | `place: place_id`, `drive_id: name`, `path: host_path`, `repository_path: host_path`, `location_path: host_path` | no | No command on this computer finds the place, and after a restart the store of its drive may stay closed. |
| `PlaceUnregistered` | `place: place_id` | no | It lists a folder that is gone. |
| `CheckoutRegistered` | `place: place_id`, `checkout: int`, `repository_path: host_path`, `folder_path: host_path` | no | A tidy leaves the folder behind. |
| `CluesShown` | `place: place_id`, `clues: words` | yes | It shows the same line once more. |
| `TerminalUsed` | `place: place_id`, `terminal: name` | no | A tidy leaves a tab open. |
| `AgentRegistered` | `place: place_id`, `run_id: run_id`, `resume: int`, `secret_file: file`, `terminal: name?`, `printed_file: file?` | no | It refuses the agent's own words, since it cannot check the secret. |
| `AgentRecordFound` | `place: place_id`, `run_id: run_id`, `resume: int`, `record_path: host_path` | no | It cannot read whether the agent received its prompt. |
| `SessionNamed` | `place: place_id`, `run_id: run_id`, `resume: int` | yes | It names the session once more. |
| `ProcessTrackingStarted` | `place: place_id`, `run_id: run_id`, `resume: int`, `secret_file: file`, `scope: name?`, `unscoped_words: words?` | no | Processes of the agent run on after it ended. |
| `ProcessTrackingEnded` | `place: place_id`, `run_id: run_id`, `resume: int` | no | It looks for processes that are gone. |
| `AgentRead` | `place: place_id`, `run_id: run_id`, `resume: int`, `exited: exit?`, `quiet_since_at: time?`, `asking_since_at: time?`, `waiting_since_at: time?`, `unread_since_at: time?`, `own_work_since_at: time?`, `unanswered_since_at: time?`, `outlives_since_at: time?`, `ended_quiet_at: time?` | no | After a restart it counts an agent's quiet time from nothing. |
| `StageOrdered` | `place: place_id`, `stage: stage`, `order: int` | no | It starts what came last before what came first. |
| `ConversationProcessesRead` | `place: place_id`, `stage: stage`, `processes: [process]`, `unread_words: words?` | no | It carries a conversation that a person still uses. |
| `ScreenRead` | `place: place_id`, `run_id: run_id`, `screen_file: file`, `end: count?` | yes | Status cannot show the last screen of an agent that never began. |
| `AgentLeft` | `place: place_id`, `run_id: run_id`, `end: count?` | no | It leaves an agent alone in its pane, which nobody ends. |
| `AccountRead` | `pool: name`, `account: name`, `program: name`, `session: name?`, `windows: [usage_window]`, `taken_at: time` | no | It picks an account by an old reading. |
| `AccountSpent` | `pool: name`, `account: name`, `until_at: time`, `words: words?`, `window: name?`, `reset_source: reset_source`, `again: bool` | no | It starts an agent on an account that has no room. |
| `BranchKept` | `repository_path: host_path`, `branch: branch`, `kind: kind`, `name: name`, `head: revision` | no | A new launch of the name makes a second branch beside the kept one. |
| `BranchReleased` | `repository_path: host_path`, `branch: branch` | no | It takes up a branch that is gone. |
| `WatchStarted` | `limit_seconds: int`, `by: process?` | no | It says that nobody watches the host. |
| `WatchFinished` | none of its own | no | It waits out the limit of a watch that ended. |
| `StreamPaused` | `drive_id: name`, `stream: name`, `control: control_id` | no | It starts agents on a paused stream. |
| `StreamDrained` | `drive_id: name`, `stream: name`, `control: control_id` | no | It starts agents on a stream that is to run empty. |
| `StreamResumed` | `drive_id: name`, `stream: name`, `control: control_id` | no | It starts nothing on a stream that was let go. |
| `OriginAdded` | `drive_id: name`, `profile: name`, `origin: name`, `address: repository?`, `repository_path: host_path`, `place_path: host_path`, `kind: kind`, `source: name`, `declaration_file: file?`, `launched_name: name`, `stem: name`, `base: branch`, `priority: priority`, `recipients: [address]`, `intent: name?` | no | A person's notes on the work launch nothing. |
| `NotesRead` | `drive_id: name`, `profile: name`, `position: int?`, `unread_words: words?` | no | It reads notes again that it acted on. |
| `NotesLaunchOwed` | `drive_id: name`, `entry: int`, `origin: name`, `name: name`, `person: address`, `notes_file: file` | no | A person's notes are lost at a restart. |
| `NotesLaunchEnded` | `drive_id: name`, `entry: int`, `name: name`, `refused_words: words?`, `origin: name` | no | It launches the same notes again. |
| `RepositoriesChanged` | `drive_id: name`, `repositories: [repository]` | no | It offers a drive's work no repository. |
| `TerminalRecordChanged` | `terminal: name`, `key: name`, `record_file: file` | no | A tidy leaves tabs and panes that Flume made. |
| `TerminalRecordRemoved` | `terminal: name`, `key: name` | no | It closes a tab that is gone. |

### The spans of a trace

An event is for what Flume decides from, and only the telemetry reads a span. So neither store holds one. A span's id is the first 16 hexadecimal digits of the SHA-256 of the id of what it spans, a place's trace or a run's id among them, so one thing always gives the same id. A dropped or done place's span goes at its end, and a landed one's once the place is gone. After a restart the telemetry goes on with the same ids, and no trace has a gap (`each-place-is-one-trace-and-no-telemetry-carries-words-or-paths`).

### The types of the fields

| type | form | in |
|---|---|---|
| `account_on` | one of `stage`, `launch` | drive |
| `account_source` | one of `affinity`, `strategy`, `conversation` | drive |
| `account_why` | one of `spent`, `threshold`, `full` | drive |
| `act_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | drive |
| `act_kind` | one of `create_place`, `run_setup`, `open_agent`, `close_agent`, `hand_words`, `end_processes`, `submit`, `withdraw`, `take_base`, `open_branch`, `close_branch`, `move_checkout`, `launch_place`, `wake_role`, `remove_place`, `save_work`, `remove_saved_work` | drive |
| `act_result` | one of `done`, `failed`, `timed_out`, `not_started` | drive |
| `address` | string, 1 to 200, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `answer_act` | one of `message`, `retry` | drive |
| `answered_by` | one of `person`, `agent` | drive |
| `base_source` | one of `merge_queue`, `origin`, `no_origin`, `origin_lacks` | drive |
| `binding` | object: `place: name?`, `change: name?`, `merge_queue: name?`, `claims: name?` | drive |
| `blocked_branch` | object: `branch: branch`, `check: string`, `path: text` | drive |
| `bool` | true or false | both |
| `branch` | string, 1 to 300, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `carry` | object: `run_id: run_id`, `resume: int`, `reason: carry_cause`, `conversation_carried: bool`, `carry_failure_reason: text?`, `resumed_by: resumed_by?` | drive |
| `carry_cause` | one of `spent`, `lost`, `hibernated` | drive |
| `cause_id` | string, 1 to 64, `^[A-Za-z0-9_-]+$` | both |
| `closed_by` | one of `time`, `stopped`, `agent_ended`, `account_spent`, `hibernated` | drive |
| `contest` | object: `cause: fix_cause`, `queue_branch: branch`, `base_revision: revision?`, `conflict_paths_file: file?` | drive |
| `control_id` | string, 1 to 64, `^[A-Za-z0-9_-]+$` | both |
| `conversation` | object: `run_number: count`, `reason: carry_cause`, `conversation_carried: bool`, `carry_failure_reason: text?` | drive |
| `count` | integer, 1 to 9007199254740991 | drive |
| `counted` | object: `run_number: count`, `started_at: time`, `branch_head: revision?`, `recorded_item_count: int`, `boom_entry: int?`, `boom_entry_unread_reason: text?` | drive |
| `counter` | object: `name: name`, `value: int` | drive |
| `declared_by` | one of `launch`, `repository`, `flume`, `host` | drive |
| `end_key` | string, 1 to 400, `^[^/\r\n][^\r\n]*$` | drive |
| `ended` | one of `landed`, `dropped`, `done`, `refused` | drive |
| `entry` | object: `id: entry_id`, `branch: branch?` | drive |
| `entry_id` | string, 1 to 64, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `exit_kind` | one of `code`, `signal`, `ended`, `gone`, `lapsed`, `never_opened`, `never_renewed`, `rebooted` | computer |
| `exit` | object: `code: int?`, `signal: int?`, `kind: exit_kind`, `at: time` | computer |
| `file` | string, `^[0-9a-f]{64}$` | both |
| `fix_cause` | object: `kind: fix_cause_kind`, `branch_head: revision?`, `base_revision: revision?`, `queue_entry: entry_id?` | drive |
| `fix_cause_kind` | one of `forecast`, `submission_failed`, `submission_conflicted`, `take_conflicted`, `take_failed` | drive |
| `fix_outcome` | one of `landed`, `dropped`, `refused` | drive |
| `fix_ref` | object: `place_id: place_id`, `fix_number: int`, `cause: fix_cause` | drive |
| `forecast` | one of `clear`, `conflict` | drive |
| `group` | object: `index: int`, `written_number: name?`, `task_count: int` | drive |
| `hibernated_by` | one of `idle`, `caller`, `kept_open`, `round` | drive |
| `host_path` | string, 1 to 4096, `^/` | computer |
| `int` | integer, 0 to 9007199254740991 | both |
| `intent` | object: `name: name`, `digest: file?` | drive |
| `kind` | string, 1 to 300, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `kind_source` | object: `identity: kind`, `source: name`, `revision: revision?`, `hash: file?` | drive |
| `label_source` | one of `host_repository_kind`, `host_kind`, `host_repository`, `kind` | drive |
| `landing_of` | one of `submission`, `take` | drive |
| `launch_id` | string, 1 to 64, `^[A-Za-z0-9_-]+$` | drive |
| `lease` | object: `launch_id: launch_id`, `lease_number: count` | drive |
| `move` | one of `answer`, `retry`, `drop` | drive |
| `move_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | drive |
| `name` | string, 1 to 200, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `needs` | one of `needs_answer`, `found_work` | drive |
| `notes_ref` | object: `place_id: place_id`, `claims_origin: name`, `entry: int`, `note_count: int`, `place_name_stem: name` | drive |
| `outcome` | one of `delivered`, `ended_short`, `finished`, `lost`, `never_begun`, `failed` | drive |
| `own_settings` | one of `none`, `passed`, `refused` | drive |
| `own_task` | object: `id: name`, `running_since_at: time?` | drive |
| `place_branch` | string, 0 to 300, `^([^/\r\n][^\r\n]*)?$` | drive |
| `planned_work` | object: `work_type: planned_work_type`, `work_id: planned_work_id` | drive |
| `planned_work_id` | string, `^[0-9a-f]{32}$` | drive |
| `planned_work_type` | one of `unit`, `bolt` | drive |
| `place_id` | string, `^[0-9a-f]{32}$` | both |
| `priority` | integer, -9007199254740991 to 9007199254740991 | both |
| `priority_source` | one of `launch`, `offer`, `origin`, `role`, `caller`, `control` | drive |
| `process` | object: `pid: int`, `started_at: time` | computer |
| `promotion_policy` | one of `auto`, `manual` | drive |
| `question_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | drive |
| `question_key` | string, 1 to 400, `^[^/\r\n][^\r\n]*$` | drive |
| `recipients_from` | one of `launch`, `environment`, `session`, `answerer`, `standing`, `base_place`, `role_run`, `place_agent` | drive |
| `recipients_source` | object: `source_kind: recipients_from`, `standing_agent: name?`, `address_source: name?` | drive |
| `region_state` | object: `region: stage`, `state: stage`, `entered_at: time` | drive |
| `repository` | string, 1 to 200, `^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$` | both |
| `reset_source` | one of `program`, `usage_reading`, `guess` | computer |
| `resumed_by` | one of `caller`, `message`, `answer`, `delivery`, `round` | drive |
| `retry_target` | one of `current`, `stage`, `submission` | drive |
| `revision` | string, `^([0-9a-f]{40}\|[0-9a-f]{64})$` | both |
| `run_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | both |
| `selector` | object: `repository: name?`, `kind: kind?` | drive |
| `sent_back_source` | one of `submission`, `found_work`, `decision` | drive |
| `session_source` | one of `launch`, `stream_stage`, `stream_kind`, `stream`, `stream_name`, `own`, `role` | drive |
| `set_aside` | object: `region: stage`, `inner: stage`, `state: stage` | drive |
| `setting_source` | object: `setting: name`, `source: name` | drive |
| `settings_difference` | object: `missing_variables: [name]`, `differing_variables: [name]`, `program_differs: bool`, `session_differs: bool`, `process_differs: bool`, `actual_mode: name?` | drive |
| `soak_time` | string, 2 to 20, `^[1-9][0-9]*[smhdw]$` | drive |
| `stage` | string, 1 to 400, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `stream_source` | one of `launch`, `intent`, `host_repository_kind`, `host_repository`, `host_kind`, `drive`, `default`, `move` | drive |
| `text` | object: `text: words`, `full_text_file: file?` | drive |
| `time` | RFC 3339 date-time (`format: date-time`) | both |
| `token` | string, 1 to 64, `^[^/\r\n][^\r\n]*$` | drive |
| `transition_id` | string, 1 to 400, `^[^/\r\n][^\r\n]*$` | drive |
| `usage_window` | object: `name: name`, `used_percent: int`, `resets_at: time?` | computer |
| `verdict` | one of `landed`, `failed`, `conflict`, `withdrawn`, `refused`, `no_record` | drive |
| `wait_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | drive |
| `wait_on` | one of `person`, `agent`, `work`, `agent_tasks`, `places_on_branch`, `merge_queue`, `round`, `stop` | drive |
| `words` | string, 0 to 8000 | both |
| `work` | object: `place_id: place_id?`, `repository: repository?`, `name: name`, `channel: name?`, `installation: name?`, `soak_time: soak_time?` | drive |
| `work_end` | object: `outcome: work_result`, `landed_revision: revision?`, `version: name?` | drive |
| `work_result` | one of `merged`, `runs`, `dropped`, `sent_back`, `circle`, `replaced` | drive |

`x?` is `x` or null. "Drive" is version 10 of `flume`, "computer" is `flume-host-store`. What the forms do not say:

- `blocked_branch` says which branch the merge queue holds, and on which check and which file, by its path in its repository. It is null for each wait that is not `on` `merge_queue`. Rows 335 to 337 hold it.
- `file` is a material's fingerprint. A material that an event of no place names is in `materials/` of the state folder, and goes once no event that stands names it.
- `text` holds cleaned words, and `file` where the whole text differs. `words` alone is cleaned too.
- `token` is the random part of the place's delivery keys. It opens nothing.
- `group`: the title and the tasks are in the start's file. `own_task`: its description is in the start's folder. `kind_source`: the names of its files are in the kind's file.

## Claims

| rule | how it holds here |
|---|---|
| `each-place-is-a-state-machine-built-from-its-events@e63886092771` | The state is the fold of the events; each act's start and end is an event. |
| `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131` | `decide` decides, and makes no call. |
| `weir-resident-gives-each-tool-its-queues-and-runs-its-acts@3b29720a7352` | The queue is weir's. The asker runs its act, and the queue hands back what has no end. |
| `flume-host-decides-each-places-events-in-turn@c057441ea2f6` | One queue for each place. The socket's `commit` ask takes no event of a place but a member's move, which no queue decides. |
| `flume-keeps-its-held-state-on-its-host-outside-every-repository@a45c99134ab0` | No document of a place's state stands outside the stores. |
| `each-event-of-a-place-holds-its-own-facts@d1727949994d` | A change that no event says is refused, and no reason is guessed. |
| `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@a2c50bd779be` | A material or a hook's message that does not read stays and is named. |
| `a-place-is-named-in-flumes-store-by-its-trace@26933cefca55` | `place_id` is the launch's trace. |
| `a-places-launch-and-end-are-facts-of-flumes-store-alone@067f30522e82` | `PlaceLaunched` is written before the worktree is made. |
| `a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone@83e611dcdf8f` | `StageStarted` is written before the agent opens. |
| `flumes-store-keeps-each-place-after-its-document-goes@4459d43ef162` | A tidied place's events stay, and the lists read them. |
| `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it@a63e78f8c9fe` | Materials and messages are in the folder. |
| `each-command-of-flume-asks-flume-host@8e86b6dc83af` | Decisions 14 and 15. |
| `flume-host-serves-each-drive-an-attachment-or-a-held-place-names@7b04cd192485` | A place's drive is registered first. |
| `flume-holds-each-start-by-its-secret-and-the-hosts-scope@a3cece11dc00` | `ProcessTrackingStarted` is committed before the program starts, with the secret in a material. |
| `flume-host-answers-status-from-the-status-it-keeps@a96f80c21a4f`, `a-read-holds-each-change-before-its-ask-and-waits-for-no-pass@b7c3cb7bd2aa` | A status ask waits for the messages that stand, and for no act and no settle. |
| `an-ends-delivery-is-committed-with-the-write-that-records-the-end@4e22df5ac44f` | The delivery is in the turn that records the end. |
| `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@448ee95713a2`, `a-reader-keeps-its-own-position@a8917cf2f18c`, `a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed@c13eabdf007f` | Decision 12. |
| `a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it@206e5543abb5` | `RoomWaitBegan` and `RoomWaitEnded` are in the turn. |
| `flume-host-does-a-members-move-once-while-its-question-takes-it@0c6e7ecf40a8`, `flume-host-does-each-live-control-once-and-its-record-decides-the-answer@f7cf9217f4aa` | Decision 16. |
| `flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition@b3cb33b546ac` | The engine decides, and its answer is `TransitionApplied`. |
| `a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another@9766197beb12`, `an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started@ec66f33458f5` | `AccountSpent` and `AccountRead` in the store of the host. |
| `a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89` | The store of the host never leaves the computer. |
| `a-tools-store-holds-no-repository-content@de94d3729f08` | Content is in a material. |
| `each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f` | The column "skippable". |
| `an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc` | No code converts the state of an older Flume. |
| `each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`, `each-wait-of-a-place-on-its-caller-is-one-question@bb0370cac439` | No hold, and each wait names what ends it. |
| `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@c60a184034b2` | The retry of the submission is refused while a place on its branch is live. |
| `one-live-place-for-each-repository-kind-and-name@9fadf89634de` | Decision 19. |
| `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2` | A change heard brings a settle, which looks. |

Not yet met, since the parts are put off:

- `a-members-move-on-a-places-question-is-an-event-in-flumes-store@940de5c98634` and `a-unit-can-wait-for-where-another-units-work-runs@c53c924d0ac1` have an answer name the work that comes first (decision 18).
- `a-launch-granted-again-starts-from-its-base@0e4bb55cafd6` has a launch go on from its own unit's branch (decision 19).

## Risks / Trade-offs

- [A change needs a fact that no event says] → It is refused with the place and the fact named, in every test that makes the change, and never reads back wrong.
- [A caller asks for `flume hold`] → The command is refused as unknown.
- [The published schemas differ from these lists] → `events:schema-generated` fails on a difference.
- [A path hides in words in a form that the pattern does not know] → The seams' types mark which fields are paths, so those never become words. The pattern is the second guard.
- [Two commits in one turn] → Only the drive's commit counts, and an event of the host with no drive's part does no harm.
- [An act's end is lost at a stop] → The table of stops holds each kind of act at three points.
- [More events for each start] → A look at an agent writes only when what it saw changed.

## Migration Plan

1. The cloud publishes the two schemas, and the pin in `devenv.yaml` names them.
2. Weir's version with the queue and one position for each writer is pinned.
3. The whole gate and the slow walkthroughs run once, at the end, on the finished branch (`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify@ec5e1ce4277d`).
4. The branch reaches main whole. The version that holds it starts with no state of a place, as its notes say.
5. Going back means installing the version before. It cannot read what this one wrote.
