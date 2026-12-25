# Design

## New names

Each name is a word that developers already use, or one that Boom's rules already hold.

| name | what it is |
|---|---|
| **decide** | the one function that takes a place's state and one message, and answers events with acts, or a refusal |
| **message** | one thing that a place's queue takes: a request, an act's end, an act with no recorded end, an event that another writer's store sent, or news |
| **request** | what a person, an agent or a command asks of a place, with an id that the asker makes |
| **act** | one call to the outside, such as opening an agent. Weir's rules use the word so. |
| **news** | word that something changed outside. It has no content: it wakes the queue, which then looks. |
| **look** | an act that only reads. It needs no event before it. Weir calls it a read. |
| **registered place** | a place that this computer's own store of the host registers: the places that this `flume host` acts for |
| **old writer** | code that still changes a place by a closure of its own, and not through `decide` |
| **folder message** | a file that a hook or a run's wrapper leaves in the place's folder for `flume host` |
| **readings** | what Flume read of the outside for one message, given to `decide` beside it |
| **event writer** | the one function that every event passes on its way to a store |
| **cause** | the field of an event that holds the id of the request, act, look or folder message that it comes from |
| **material** | a file named by the SHA-256 of its content, written once and never changed. Boom's rule uses the word so. |
| **clean** | to replace host paths and secrets in words before they are decided on |
| **home** | where a fact of a place lives |
| **named work** | the work that an answer says must come first, or a live place on a base place's branch |
| **move aside** | to rename a kept branch, with every commit, so that its name is free |
| **turn** | what one message gives: its events, written together, and the acts that start after |

The events' names are in the two lists below. Each is a thing and what happened to it.

## Context

See proposal.md for why. Today:

- `Engine::update` reads a place's document, runs a closure on it, and writes it at the version it read, up to 32 times. About 124 sites in 34 modules call it. Each closure holds its own checks.
- The document is joined with the store at each read. `HeldDocument::of` takes the store's facts out, and `joined` puts them back.
- Each command builds a core in its own process and acts there. Only its commits go through `flume host`.
- 15 of a place's 321 facts are events that Flume reads back.
- A caller can put a stage, a submission or a waiting move on hold. 12 of the 321 facts are such a hold's.

Constraints:

- The changes of this group merge into one branch, and the branch reaches main whole. No host runs a half of it.
- The published schemas come from Boomdrive Cloud, and the queue from weir. Both are planned at the same time as this change.
- `flume-builds-its-schemas-from-the-pinned-stable-set` lands before this change. From then on Flume holds no schema of its own, knows each event of versions 1 to 9, and writes `v3.PlaceLaunched` and `v8.StageStarted`. "Today's form" of an event is the form after that change.
- An earlier try built all of it in one change of 45,000 lines, checked at its end. Its reviews kept finding the same fault at one more site: a path in an event, a request taken twice, an outcome that nobody recorded.

## Goals / Non-Goals

**Goals:**

- `decide`, the event writer, the queue of each place and the acts beside it stand, and the four stops are proved on them.
- `decide` decides the making of a place, its drop, its done, its tidy, the claim and the answer of a member's move, and each act's end.
- Every event goes through the event writer, and every write of a place through the place's queue.
- Work has no hold: no command, field, state or word of Flume keeps work back by one.
- An answer can name the work that comes first, and `decide` has its states and rows.
- A launch goes on from the branch of its own unit, or from the branch at the head that its caller names.
- The facts of a place's life live in events. The other facts have a named home and a named change that moves them.
- Flume works after each task group, with some facts moved and others not.

**Non-Goals:**

- Deciding every other request and change in `decide`. That is `each-change-of-flume-goes-through-the-one-function`, the second change of this bolt, which follows after a review. "The second change" below holds its text.
- Moving the facts that the table gives to another change.
- How sluice tells Flume what came of a merge. The place where it goes is named below.
- How weir builds its queue.
- Saving unfinished work. The lists have room for it, and decision 17 names its holder.
- The promotion policy of a place, which is how a caller keeps a merge back for a person. Its holder is `a-flume-launch-names-its-promotion-policy`.
- How the places that are open on this computer cross to the new version. No code here is for it.

## Decisions

### 1. `decide` is one plain Rust function in flume-core

```rust
pub fn decide(state: &PlaceState, message: &Message<Places>, now: Seconds)
    -> Result<Decided, Refused>;

pub struct Decided {
    pub decision: Decision<Places>,
    pub files: Vec<Material>,
}
```

`Message` and `Decision` are the types of `weir-decide`, a crate with no dependency. Flume's queue implements weir's `Decide` over this function (decision 5). A message is a request, an act's end, an unfinished act, an event that another writer stored, or news. `Places` says what they hold for Flume: a request has its id and its readings, an event is one of the drive's store or of the host's, and an act's job is one of the act kinds below. A decision writes an event to the drive's store or to the host's, begins an act with its event, retries an act, or asks for a look, which weir calls `read`.

It lives in `crates/flume-core/src/machine/`, with one module for each family of messages and one `match` that sends a message to its module. It makes no call, reads no clock and holds no state. `PlaceState` is today's `HeldState`, so each check that a closure holds today moves over as it is.

flume-core takes no async runtime, no network client, no git and no database binding today, and gains none (`cargo tree` in task 1.4 shows it). The queue, the acts and the stores stay in `crates/flume`, behind the seams.

- Not taken: a state machine library. Flume's states come from several facts at once, and a library adds a second form of them.
- Not taken: a crate of its own. flume-core already meets the rule for a deciding crate, and its checks would need its types in both.

### 2. Reads come before the turn

A request that needs a look at the outside, such as whether the agent is quiet, gets it before its turn. `flume host` runs the read in a task with a time limit, and hands the queue the request with its `Readings`. A reading names what it was read of: the run and its resume, or the revision. Where the state has moved past that by the turn, `decide` answers `ReadAgain`, and the read is made again, at most 5 times. Then the request is refused with the reason.

What `decide` needs of other places comes from the tables in the same turn, such as the live places on a base place's branch. No call that waits runs in a turn (`a-call-that-can-wait-never-holds-a-queue@86cf773b3995`).

### 3. The event writer

One function, `writer::admit(turn)`, in `crates/flume-core/src/machine/writer.rs`, takes each turn and gives an `Admitted` one or a refusal. Only `admit` can make an `Admitted`, and only an `Admitted` can be committed, so no event reaches a store past it. Weir's queue commits a place's turn. An event of the host that is no place's goes through `writer::write`, which admits and commits it. `root:fence` gains an ast-grep rule that fails on any other caller of a store's commit. The rule starts with today's callers in its `ignores` list, and each task that moves a caller takes it off.

It checks a turn in this order, and writes all of it or nothing:

1. **Repeat.** The store that the turn writes last holds the turn's `cause` already: the asker gets the first turn's events, and nothing is written or started. A launch, an act's end, a run and a question have an id of their own too, which today's guard `Places::admit` holds.
2. **Store.** Each event belongs to the store that it goes to.
3. **Path.** No string of a drive's event is or holds an absolute path, a path from `~` or a `file:` address. In an event of the host's store only a field of the type `host_path` may.
4. **Secret.** No string holds a live start's secret, or is shaped as a credential by the check that own settings use today (`shaped_as_credential`). A revision, an id and a fingerprint are checked by their own type and pass over this one, since a long id can look like a token.
5. **Shape.** The event fits its generated type.

A turn that records an end holds the end's delivery event too, as today's write does, in the newest form that Flume writes by then.

An outcome must be recorded, so it must not meet a refusal. For that, all words from outside go through `clean` before `decide` sees them. It replaces the place's folder with `<place>`, the clone's with `<repository>`, the home folder with `<home>`, each other absolute path with `<path>`, and each secret with `<secret>`. `clean` and the writer's check use one pattern, and a property test holds that cleaned words always pass.

The words of a person or an agent may be needed as written, for instance in a prompt. The type `text` of version 10 holds the cleaned words, and the fingerprint of a material with the whole text where the two differ. An event that is still written in today's form, such as `v1.QuestionAsked`, holds the cleaned words alone, and the document keeps the whole text until that fact moves.

A request whose words hold a secret is refused before it reaches the queue, so that the secret reaches no file either.

### 4. Materials

`materials/<sha256>` in the place's folder, mode 0600, written to a temporary name and renamed, before the turn that names it. One that stands and does not give its fingerprint is refused by its path, and is neither read as absent nor written over (`a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@a2c50bd779be`). A file with no event that names it does no harm, and goes with the folder. A file that holds a secret or environment values starts with a line of `random ` and 32 random bytes in hexadecimal, so its fingerprint tells nothing about a short value. The reader of a material leaves that line out.

On another computer the material is not there. `flume status` then says that the text is on the host that runs the place.

### 5. One queue for each place, from weir

The queue's key is the drive and the place's id in the store. `crates/flume/src/queues.rs` opens one of weir's `Queues` for each drive's store, with the store of the host beside it, and gives weir its three parts:

- **`Decide`**: reads the clock, calls `decide`, then `writer::admit`, and writes the turn's materials. `unfinished` gives each `ActStarted` of the place with no `ActEnded`.
- **`Records`**: reads the tables.
  - `things` gives the places of the drive that this host registered, and no other (decision 8).
  - `state` gives a place's state, with the document's part until the last fact has moved, and the causes that the stores hold of the place.
  - `stored` names the place of an event that another host or the cloud wrote, such as a member's move or a live control. It names none for a place that this host did not register.
  - `confirm` answers `OnCommit` for each place: one host alone serves a place, so its events stand once they are written there, and no act waits for the cloud.
  - `applied` says whether the tables hold a turn's events.
- **`Acts`**: runs and checks each kind of act through its seam.

A repeat is a decision with no event. `queues.rs` then gives the asker the events that the store holds under the cause.

What Flume needs of weir's queue, held against weir's change `weir-resident-gives-each-tool-its-queues` at its commit `ade10a99a`:

| need | weir's requirement |
|---|---|
| one message of a place at a time, places side by side | "Each thing has one queue that takes one message at a time" |
| the events for the host's own store are written first, the drive's last, and only the last counts | "Events for the host's own store are written first" |
| an act waits for its event on the host alone, never for the cloud | "A tool says for each thing when its events stand": `Records::confirm(thing)` answers `OnCommit` |
| each act beside the queue, with a limit in time, and each end brought back until it is recorded | "An act runs beside its queue", "Each act ends at its timeout", "Each end of an act comes back to its queue", "An end is tried until it is recorded" |
| an act with no end is handed back at a start, for registered places alone | "An act with no recorded end is handed back", over `Records::things` |
| a check before a repeat, with the answers happened, not done and unknown | "A retry checks first whether the act happened" |
| looks with no event, and a look at each place at a start | "A read changes nothing and needs no event", "News wakes a queue and carries no fact" |
| an event of the cloud or another host wakes the place's queue | "Another writer's event wakes its thing's queue", over `Records::stored` |
| Flume's own readers hear of each change once it stands | "A tool has one feed of the events that stood": `Queues::feed()` |
| status says what waits and why | "Queues say what waits and why" |
| the four stops, on the tool's own function | the capability `restart-cases` |

Weir's requirements on events that stand on sync are for other tools. No place of Flume uses `OnSync`, so no turn of a place is decided a second time because of the cloud's order.

Of weir's change only the types of a decision and the wait for settled events are built at that commit. Where weir's queue lands without one of these needs, the task that uses it stops, and the need goes back to weir's change. Flume builds no queue of its own beside it.

### 6. Two stores in one turn

A turn can hold events of the store of the host and of the drive's store. They cannot be one transaction. The order is one rule for every turn:

1. `writer::admit` checks the whole turn, and the materials are written.
2. The store of the host takes its events as one commit.
3. The drive's store takes its events as one commit. This one makes the turn count.
4. The document is written with the facts of the new state that have not moved.
5. The acts start, and the asker gets its answer.

A turn that a stop cut before step 3, or that a store refused, changes no fact that has moved, and its document is never written. Its asker got no yes, an act's end is brought back to the queue, and a look is made again at the start. A turn that writes no event has step 4 alone.

The document counts for the facts that have not moved, and holds nothing of the turn itself. A stop between steps 3 and 4 leaves those facts as they were before the turn, though the turn counts. No host runs this mix, since the branch reaches main only once no fact is in the document. So the four stops are tested on the facts that have moved, which the stores hold.

Weir goes from step 3 to step 5 with nothing between. So `queues.rs` keeps the document of the place's last turn in memory, and writes it first thing in whatever comes next: the answer to the asker, the start of an act, or the next read of the place, status's among them. It writes it only where `Records::applied` says that the tables hold the turn's events, and else drops it.

A launch cut between steps 3 and 4 has no document, so nothing on the branch says what its stages are. The start's news ends such a place as refused, and its asker had no answer. Once change 2 has moved the launch's facts, the place goes on.

The host's store first is what two rules ask:

- **A place's drive.** `PlaceRegistered`, with the drive, is committed before `PlaceLaunched`. So a restart always knows each drive that a launch went to (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names@7b04cd192485`).
- **What a start's processes are.** `ProcessTrackingStarted` is committed before the drive's store takes the start, and so before the terminal starts the program (`flume-holds-each-start-by-its-secret-and-the-hosts-scope@a3cece11dc00`). The second change builds this one, with the start.

An event of the host whose drive's part never came must do no harm. Each one says only something about this computer, and is put right at the next look:

| left over | what happens |
|---|---|
| `PlaceRegistered` with no launch | the drive is opened and holds no such place; the start's news writes `PlaceUnregistered` |
| `ProcessTrackingStarted` with no start | no process has the secret; the next settle writes `ProcessTrackingEnded` |
| a terminal, a record or a read of an agent | the next look writes it again or writes what it is by then |

`PlaceUnregistered` would do harm if it came first, since the drive could stay closed with the tidy unwritten. So it is a turn of its own, after the one that wrote `PlaceTidied`.

- Not taken: the drive's store first. A stop between the two would leave a launch in a store that no restart opens, and an agent's processes that nothing names.

Once no fact lives in the document, step 4 goes.

### 7. Acts

Each act has one kind, one event before it and one after it. The event before it is written in the turn that decided it. The facts that an act gives are events of their own, in the same turn as its `ActEnded`. So an opened agent gives `ActEnded` with `AgentOpened`.

| act kind | what it does | limit | how Flume looks whether it happened |
|---|---|---|---|
| `create_place` | moves a kept branch aside where decision 17 says so, and makes the worktree and the branch | 10 min | the place seam reads the folder, the branch and the name that a branch moves aside to |
| `run_setup` | runs the repository's setup steps | 60 min | says not done: the steps run again, which each step must stand |
| `open_agent` | opens a terminal and starts an agent or a command | 150 s | the terminal seam reads the tab by the start's name and secret |
| `close_agent` | ends an agent | 60 s | the agent seam reads whether it lives |
| `hand_words` | gives an agent words | the asker's limit, else 10 min | the agent's own record says whether it received them |
| `end_processes` | ends what a start left running | 60 s | the host reads the processes of the start's scope |
| `submit` | gives the branch to the merge queue | 10 min | the merge queue's entries for the branch, by request |
| `withdraw` | takes the submission back | 60 s | the merge queue's entry |
| `take_base` | asks for the base's changes in a base place | 10 min | the merge queue's takes, by request |
| `open_branch`, `close_branch` | makes or closes a base place's branch | 60 s | the merge queue's branches |
| `move_checkout` | moves a standing role's checkout | 10 min | the revision that the checkout stands on |
| `launch_place` | launches a fix, or the kind again for notes | 60 s | the launch's id in the store |
| `wake_role` | starts a role that a delivery waits for | 60 s | the role's live place |
| `remove_place` | runs the teardown, removes the worktree and the branch | 60 min | the place seam reads whether the folder stands |
| `save_work`, `remove_saved_work` | saves a commit on the repository's remote, or removes it there | set by their holder | set by their holder |

Where a call has a shorter limit in its profile today, that one still ends the call. The table's limit is the timeout that weir gives the act: its run is told to halt and has 7 more seconds. What it answers in those seconds is decided as its outcome, and else `ActEnded` says `timed_out`. No act names one of weir's limits.

This change runs and checks every kind but the last row's two, which `flume-saves-unfinished-work-and-goes-on-from-it` begins. `decide` begins `create_place`, `run_setup`, `close_agent`, `end_processes`, `withdraw` and `remove_place` here, and the others from the second change on. It decides the end of every kind here. An agent, a command stage and a round run past their act: the act is the opening alone, and a run ends by its own events.

`remove_place` that failed is tried again at the next settle, and its words say why the place still stands.

**Each try of an act has an id of its own.** Where `decide` tries an act again after its end was recorded, it begins an act with a new id, and never the id of the try before. The first try's `ActEnded` stays as it was. Weir refuses to begin an id whose begin or end still waits for the store's order, so an id used twice could be refused wrongly. The new id comes with the message whose turn begins the try, so `decide` still gives one answer for one state and message. An act that a restart finds with a begin and no end is no new try. It keeps its id: Flume looks at what the act changes, and runs it where it did not happen.

### 8. Which computer a place belongs to

A drive's store holds the places of every computer of a team, and each host has a copy of all of them. The computer that a place belongs to is the one whose own store of the host registers it: `PlaceRegistered` is there, and `PlaceUnregistered` is not. The store of the host never leaves the computer, so no two hosts register one place.

`flume host` acts only for the places that it registered:

- It opens a queue for a registered place alone. The one exception is a launch, whose first turn registers its place, also where that turn refuses an offer that this host took.
- What it gives weir as its things, as its unfinished acts and as the events that others stored names registered places alone. So a start of `flume host` takes up no act of another computer.
- It gives room to the stages of registered places alone, and counts their runs alone.
- A request, a member's move or a live control for a place of another host starts nothing here. Which host answers each stays as it is today.

Of any other place it reads the state, as status and a base place's look at its branch do, and does nothing.

- Not taken: a host's name in each event of the drive's store. The lease names the host of a leased place, a launch with no lease has none, and the host's own store answers for both.

### 9. The commands that ask

A command sends `{"ask":"request","id":<uuid>,"place":…,"request":{…}}` to `flume host`'s socket. The answer is `taken` with the events, or `refused` with the words. `{"ask":"follow","id":<uuid>}` then sends each act of the request that still runs, and one last line when all have ended. The command prints what it prints today.

A command that gets no answer asks again with the same id, and gets the first answer.

In this change `flume launch`, `flume drop`, `flume done` and `flume tidy` ask so, since `decide` decides what they ask for. `flume launch` still resolves the launch in its own process, since the caller's environment is there, and sends it whole. `flume host` then makes the place, so a launch goes on where its command ends, and no settle undoes it. The other commands follow in the second change, and until then act as decision 10 says.

A test runs each command through `commands::run`, in its own process, with a socket served over fakes (`each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`).

### 10. How Flume works between the two changes

After this change some modules still decide in the old way, by a closure under `Engine::update`. Their decisions are not yet in `decide`, but each of their writes is a message of the place's queue, in `flume host`. Nothing writes a place beside its queue.

| still in the old way | modules |
|---|---|
| the other requests: retry, stop, finish, priority, take, a move to a stream, message, answer, needs, a decision's answer, hibernate, resume | `acts.rs`, `room.rs`, `take.rs`, `live_controls.rs`, `agent_acts.rs`, `answer_takes.rs`, `open_sessions.rs`, `question_moves.rs`, `hibernate.rs`, `deliver.rs` |
| a launch's resolving, a stage's start, the reading of an agent, a stage's end | `launch.rs`, `start.rs`, `start_record.rs`, `reading.rs`, `end.rs`, `ends.rs`, `observe.rs`, `unsettled.rs`, `uncarried.rs`, `holds.rs`, `spent.rs`, `live.rs`, `status.rs`, `held.rs` |
| statecharts, rounds, batches, standing roles | `chart.rs`, `round.rs`, `batch.rs`, `standing_role.rs`, `wake.rs` |
| submissions, takes, forecasts, fixes | `submit.rs`, `take.rs`, `base.rs`, `fixes.rs` |
| the settle, the deliveries, telemetry, and what of the tidy is no request | `settle.rs`, `tidy.rs`, `deliveries.rs`, `telemetry.rs` |
| the change profile's own writes | `crates/flume/src/profiles/change/openspec/mod.rs` |

An old writer sends the queue two kinds of message, from `flume host` or over its socket from a command:

- **a commit** of a place's events, which the turn passes through `writer::admit`. The `commit` ask exists today; a place's events in it now go to the place's queue.
- **a write** of a place's document, with the version that the writer read. Each turn of the place raises the version. The turn takes the write only where the version is the one that stands. Else it answers `moved`, and the closure runs again on a fresh read, as today.

So the queue decides nothing for an old writer but whether its read still holds. `Engine::update` and its loop stay for these writers alone, and `root:fence` lists the modules that may call it.

An old writer still makes its calls to the outside itself, between its writes, with today's marks in the document and today's recovery of a call that was cut off. It writes no `ActStarted`, so weir hands none of its calls back. The lock of the place's settle stays for them. An act of `decide` that touches the agent or the worktree takes that lock in its run, so it waits beside the queue until the old call has ended.

`room.lock` and the order of starts stay as they are until the second change.

### 11. What a hook leaves in the place's folder

Today only the two acks reach the folder with no `flume host`: they find it by the file that `FLUME_RECORD` names. The marks of a dialog, a failed turn, a session's end and a refused command, the usage windows and a command's exit code build the core first, and are lost where no `flume host` answers.

Each of them becomes a **folder message**: one file, `messages/<id>.json` in the place's folder, mode 0600, written to a temporary name and renamed. Its id is a UUID version 7 that the hook makes. It holds the agent's identity and what happened. The hook finds the folder by `FLUME_RECORD`, and takes it only where the file's digest is that of its own identity and secret, as the acks do. It writes first and then tells `flume host`. Where none answers, it says so on its error stream and exits 0. What a hook needs the core for, such as the check at a stop, is not done then.

`flume host` hears the file, or finds it at its start, and the place's queue looks. The turn has the message's id as its cause, so a message read twice changes nothing. The file is removed once its turn is written. A message that `decide` refuses, such as one of a run that ended, is said in the log and removed. One that does not read stays as it is, is named with its path in the log and in status, and is counted as refused.

`flume needs` and each other command is no folder message. It asks `flume host` and is refused where none answers (`each-command-of-flume-asks-flume-host@8e86b6dc83af`). A report, the notes and the list of what a stage made are read when the stage ends.

### 12. What a status ask waits for

At each ask `flume host` lists the folder messages that stand, of the place that the ask names or of all. It gives each place's queue its news, waits until each listed message is committed or refused, and answers from a read that began after that. A message written after the ask is not waited for. The ask waits for no act and no settle, since neither holds a queue. Asks at one time share one read, and a read that no change followed is given again (`flume-host-answers-status-from-the-status-it-keeps@a96f80c21a4f`).

The stamp of the state folder stays beside this until change 7, since the document is a file until then. For the facts in the stores, status is read again when weir's feed gives an event that stood.

### 13. A member's move and a live control

A move is claimed, taken and answered by three events, since its act can fail after the claim (`flume-host-does-a-members-move-once-while-its-question-takes-it@0c6e7ecf40a8`):

- `MoveClaimed` is in the turn that decides the move, only while its question takes it. `taken` says whether this turn changes the place already, as a drop does.
- `MoveTaken` is in the first later turn that changes the place, such as the end of the close that a retry waited for.
- `MoveAnswered` is in the turn that ends the last act of the move. It says done only where the move was taken, with the act's words where it then failed.

A claim that was not taken when `flume host` stopped is decided again with its open act: the act goes on where the question still takes the move, and else the move is answered not done.

A member's move is `v1.MoveMade`, one message to `decide`. It names no work: a list of work comes from Flume's own command and its MCP tool alone.

A live control changes the place or the stream in one commit, so its answer is in that commit too. A priority that stands already as asked writes `LiveControlAnswered` alone. A pause, a drain or a resume writes the stream's mark in the store of the host first and the answer after, and a control whose mark stands is only answered (`flume-host-does-each-live-control-once-and-its-record-decides-the-answer@f7cf9217f4aa`).

### 14. Who starts `flume host`

The family's rule stands: the service manager starts each resident, and on a bare install the first command that changes something starts it (`the-service-manager-starts-each-resident@ee06cbb8fdaa`). A read starts none, and a hook never starts it. Today a command of Flume refuses where no `flume host` answers, on a bare install too, and this group leaves that refusal as it is. The start on a bare install is a small piece of work after the group, `a-command-starts-flumes-program-where-no-service-manager-does`.

### 15. Work has no hold

Work that does not run says what it waits for, and nothing else keeps it back (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`). So this change takes out the command `flume hold`, the options `--hold` and `--hold-submission` of a launch, the MCP tool's `hold` and `hold_submission`, the move `hold`, the state of a stage on hold, and the 12 facts behind them. It does so before the table of homes is written, so no row and no check of `decide` names one.

| what a hold was used for | what does it here |
|---|---|
| other work must come first | an answer that names it (decision 16), or the unit's `waits` in the plan |
| a person reads before the merge | the promotion policy `manual` (`each-submission-carries-the-promotion-policy-that-its-caller-names@709da84a62d3`) |
| a person reads before the next stage | the policy `manual` of the stage (`a-stages-end-takes-the-policy-auto-or-manual@bab5f81d1e6c`) |
| a person wants it to rest | `flume stop`, and a retry starts it again |
| somebody has the question | the take on its answer, as today |

A stage that its kind declares to wait keeps doing so. It is a question to the caller, which a retry of that stage answers. Its reason is `kind_waits`, its question's words name the stage, and it stalls after five minutes as each wait on the caller does.

`v1.QuestionHeld` and `v1.QuestionHoldEnded` stay readable, and Flume writes neither. A `v1.MoveMade` of `hold` is answered not done, with the words that work has no hold. An offer's `hold_submission`, a field of `v1.LaunchOffered` and `v7.LaunchOffered` that the cloud always sets to false, is refused where it is true.

What Flume does to know a start's processes is no hold of work. The published events call it tracking, and the code and the rule keep their word for it (`flume-holds-each-start-by-its-secret-and-the-hosts-scope@a3cece11dc00`).

- Not taken: leave the command until the document goes. Its 12 facts would need homes, events and rows for things that the last change removes.

### 16. An answer can name the work that comes first

The rule is `a-members-move-on-a-places-question-is-an-event-in-flumes-store@940de5c98634`. An answer, a retry and a statechart's decision each take a list `waits`. Each entry names one piece of work, and may name the channel or the installation where it must run, and there a soak time. The event writer refuses an entry with both a channel and an installation, and a soak time with no installation.

The turn that takes such an answer writes `QuestionAnswered` with the words and the list, and one `WaitBegan` for each entry, `on` `work`, with the question's id. The answer's own act waits: nothing is handed to the agent, no run starts and the statechart's engine gets nothing. Once every one of these waits ended as `merged` or `runs`, `decide` goes on as it would have gone on with the same answer and an empty list. An agent that is kept open for its answer is closed at its time as today, and a start then carries the answer.

A settle is news to the place's queue, and the look reads each open wait:

| what the look finds | events, in one turn | what follows |
|---|---|---|
| the work is not done | none | the place waits |
| the work merged, and no place to run was named | `WaitEnded` `merged`, with the commit | with the last one, the place goes on with the answer's words |
| a version with the work runs where the answer says, for its soak time | `WaitEnded` `runs`, with the commit and the version | the same |
| timber cannot say | `WaitChanged` with the words, once | the place waits, and status gives the words |
| the work was dropped or came back | `WaitEnded` `dropped` or `sent_back`, `QuestionAsked` with a new id and a new key, `WaitBegan` for that question | the place waits on its answer; the first answer's other waits stay open until the new answer ends them as `replaced` |
| a circle that two computers closed while out of touch | for the wait that is later in the store's order: `WaitEnded` `circle`, `QuestionAsked`, `WaitBegan` | the same |

Flume knows a piece of work by its places in the drive's store: by `place` where the answer has it, and else by the newest launch of that repository and name. A landing, and an end `done`, is `merged`. An end `dropped` is `dropped`, and an end `refused` is `sent_back`. An end of a place whose lease was replaced ends no wait, since the launch goes on elsewhere (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@f3cef3380786`). An answer names only work that Flume knows by a place in the drive's store, live or ended. Any other name is refused, and the refusal names it and says that no place of it stands in the store. So no place waits for work that nobody began.

**A circle is refused.** `decide` follows the open waits of the drive's places from the named work. Where they lead back to this place, the answer is refused, naming the places on the way. The question stays open, and no `MoveClaimed`, `QuestionAnswered` or `WaitBegan` is written. The command and the MCP tool print those words.

**A base place waits on its units.** For each live place on its branch, a base place has one `WaitBegan` `on` `work` that names it, with no question, no stage and no move. A place launched on the branch later begins one more. It ends as `merged`, `dropped` or `sent_back`, and asks nothing, since what follows is the plan's. Such a base place is never stalled. Units that are still queued stand in Rollway's store, which Flume does not read. So with no live place on its branch, a base place that the drive launched, one with a lease, waits for the ask of its merge and is not stalled either. Two things are that ask, and each ends the wait: `v9.MergeRequested`, and a retry of the submission, which crew's runner makes for a bolt that it launched with a lease. One that a caller launched by hand waits on that caller to retry its submission, as today.

**A stop.** `flume stop` leaves a wait `on` `stop`, with who stopped it in `StopRequested.by`. Only a retry of the stage or a drop ends it, and it is never stalled.

`WaitStalled` is written only for a wait on a person or an agent.

What is built where:

| part | change |
|---|---|
| the state, the rows, what a look's result gives, the refusal of a circle, a base place's waits, all in `decide`, with their unit tests | 1 |
| the answer, the retry and the decision are taken by `decide`, with `waits` | 1b |
| the option `--waits` and the MCP tool's `waits`, the events in the stores, the look at each settle, timber's answer, status and the line `waits for <work>` | 6 |

Flume asks timber nothing today. Change 6 adds a read seam that answers whether a version with a commit runs on a channel or an installation, and since when, and its profile asks timber.

- Not taken: one wait for the whole list. Three works end at three times.
- Not taken: the wait as a state of the question. Two answers in turn would share it, and none could say which work ended.

### 17. Which branch a launch goes on from

The rules are `one-live-place-for-each-repository-kind-and-name@9fadf89634de` and `a-launch-granted-again-starts-from-its-base@0e4bb55cafd6`. The branch is always the one that the kind and the name give.

| the launch | the branch | what happens |
|---|---|---|
| names a head | stands at that head, whoever made it | it is taken up. Its record goes with it where Flume kept it. |
| names a head | stands at another head, or does not stand | refused, naming the branch and where it stands |
| names no head | Flume kept it for this launch, or for an earlier launch of this unit | it is taken up at the head where it stands |
| of the drive, names no head | Flume kept it for another unit, or for another bolt | it moves aside, and the new place starts from the base |
| names no head | any other branch that stands | refused, naming the branch and its head |
| any | does not stand | the new place starts from the base |

Two units of a repository never share a name while either is in work (`an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository@8942e39c9aa8`). So a kept branch of another unit is one of a unit that merged or was dropped, and Flume needs no look at the plan.

**Moved aside** is a rename to `<branch>--<launch>-<lease number>` of the old launch, with every commit. Its record moves with it, and the new launch's answer names the moved branch and its head. The place seam gains the operation, and it is a part of `create_place`, whose look reads both names, so a restart moves nothing twice. A bolt's branch is the merge queue's (`a-base-places-branch-is-the-merge-queues-to-make-and-close@5278a2c74a22`), so for a base place the rename is asked of the merge queue's seam. Where its tool cannot do it, the launch is refused as today, with the branch and its head.

The record of a kept branch gives the launch and the lease's number, by the `lease` of its event, and the unit, from the place that kept it. A kept branch of a launch by hand has none of the three. It is taken up at a named head alone.

A launch learns its unit from the offer's `planned_work`. Where an offer names none, only the branch of the same launch counts as its own, and a kept branch of any other launch refuses.

A place starts at its first stage here. An offer's `saved`, its stage and the fetch of the saved commit are read by `flume-saves-unfinished-work-and-goes-on-from-it`. So is a branch of the same unit that lacks the saved commit, which moves aside by the same operation.

- Not taken: move aside each branch that is in the way. Work that a unit is to go on from would be set aside with one line in an answer.

## The states of a place

`decide` works out which state a place is in from its facts, in this order. The first that fits is the state.

| state | when |
|---|---|
| **tidied** | `PlaceTidied` is written |
| **removed** | `PlaceRemoved` is written |
| **over** | `PlaceEnded` is written. A tidy runs, or something keeps the place. |
| **creating** | no `PlaceCreated` yet |
| **submitted** | the merge queue holds an entry of the place, or `submit` runs |
| **waiting on work** | an answer named work that has not ended, or places on a base place's branch are live |
| **stopped short** | the current stage ended and waits on an answer. Its agent is kept open, or its session is kept. |
| **hibernating** | the current stage's agent ended and its session is kept, with no question |
| **running** | the current stage has an agent or a command that runs, a stuck one among them |
| **queued** | the current stage waits for room or for the setup |
| **waiting** | none of these: the place waits on its caller, a round, an entry of the merge queue or the person who stopped it |

What each request does in each state. **T** is taken, with the events and acts that follow. **R** is refused, with the reason. **S** answers as the first time and writes nothing. A dash means that the state cannot take the request, since the request names something that is not there; it is refused.

| request | creating | waiting | waiting on work | queued | running | stopped short | hibernating | submitted | over | removed, tidied |
|---|---|---|---|---|---|---|---|---|---|---|
| **launch** of the same name | R: names the place | R | R | R | R | R | R | R | R: its tidy is not done | T: a new place, `PlaceLaunched`, `create_place` |
| **retry** a stage | R | T: `RetryRequested`, then room. With `waits`: `QuestionAnswered`, a `WaitBegan` for each, and no room yet | T: a new answer. The open waits end as `replaced`, then as *waiting* | T: keeps its place in line; a failed setup runs again | R once its agent said that it started or has begun, forced or not: a retry ends no working session, and names the stop that does. One not begun: T if quiet or forced, `RetryRequested`, `close_agent`, then room | T: with words or `waits` it is the answer. Without either: `RetryRequested`, `close_agent` where the agent is kept open, then room | T: the hibernation is over and its session is let go, then a fresh run, with the words where there are any | T: as *waiting*, and the open entry stays until the next submit | R: the work is over | R |
| **retry** the submission | R | T if the kind lands, and for a base place if no place on its branch is live and no take is open: `RetryRequested`, `submit`. Else R. R with words, which no agent would read | R for a base place, naming the live places. Else as *retry* a stage | T, the same | R once its agent has begun, as *retry* a stage | T: `close_agent` where the agent is kept open, then `submit` | T: the session is let go, then `submit` | T: `RetryRequested`, `submit`, and the open entry stays among the earlier ones until its end is known | R | R |
| **stop** | R | R: no live agent. An agent left in a pane is ended. | T for an agent kept open: `StopRequested`, `close_agent`, and the waits stand. Else R: no live agent | R: no live agent | T if quiet or forced: `StopRequested`, `close_agent`. Else R | T: the same, for the agent kept open; a kept session is let go | T: `StopRequested`, `StageStopped`, no act | R: no live agent | R | R |
| **drop** | T: `PlaceEnded`, and the tidy waits for `create_place` to end | T: `PlaceEnded`, then the tidy | T: `PlaceEnded`, which ends each wait, then the tidy. R for a base place, naming the live places | T | T if quiet or forced: `PlaceEnded`, `close_agent`, tidy. Else R | T, the same | T | T: `PlaceEnded`, `withdraw`, tidy | S, and the tidy is tried again | S where nothing of it is owed. While an end of it waits for a reader: R, naming the reader and `flume confirm` |
| **done** | as *drop*; R where the kind lands | as *drop* | as *drop* | as *drop* | as *drop* | as *drop* | as *drop* | – | S | S |
| **finish** | R: it runs no conversation | T for a lost conversation: `FinishRequested`, `StageEnded`. Else R | R: the conversation waits on work | R | T for a conversation that is quiet or forced: `FinishRequested`, `close_agent`. Else R | R: it runs no conversation | T: `FinishRequested`, `StageEnded` | R | R | R |
| **message** | T: the message waits in the log at the place's address | T, the same | T where the wait is an answer's to an agent: a new answer, as *answer*. Else the message waits in the log. R for a base place, which runs no agent | T, the same as *creating* | T: the message waits in the log, and a notice tells the agent once it waits | T: it is the answer | T: the message waits in the log, and `StageResumed` | T, the same as *creating* | R | R |
| **answer** by key | R | R: no question waits, naming what the place waits on | T where the key is the question's whose answer named the work: `QuestionAnswered`, the open waits end as `replaced`. Else R | R | R | T: `QuestionAnswered`, then `AnswerReceived` once handed, or a start that carries it. With `waits`: a `WaitBegan` for each, and nothing is handed yet | R: no question waits | R | R | R |
| **needs** (an agent's own) | R | R: its stage does not run | R | R | T with the start's secret: `StageEnded`, `QuestionAsked` | T once its answer is recorded. Else R | R | R | R | R |
| **priority** | R | T | T | T: the line is ordered again | T | T | T | T | R | R |
| **decide** a statechart's decision | R | T where a decision stands there: `DecisionAnswered`. With `waits` the engine gets it once they ended. Else R | T: a new answer of that decision. Else R | as *waiting* | T if quiet or forced by a stop first. Else R | as *running* | as *waiting* | as *waiting* | R | R |
| **hibernate** | R | R: nothing runs | T for an agent kept open: its session is kept | R | T where the kind allows it and the agent is quiet or it is forced: `close_agent`, `StageHibernated` | T: its session is kept for the answer | R: no live agent | R | R | R |
| **resume** | R | R: nothing hibernates | R: the answer or the work resumes it | R | R | R: the answer resumes it | T: `StageResumed`, room | R | R | R |
| **take** the base | R | T for a base place with no submission and no fix: `TakeRequested`, `take_base`. S while a take is open | T for a base place with no submission and no fix. S while a take is open | – | – | – | – | R: a submission is open | R | R |
| **move** to a stream | R | T | T | T: joins the new stream's line | T: the next start uses it | T | T | T | R | R |

The table holds what today's checks do, apart from waits on work and one more: a drop or a done of a place that is being created. Today's answers that it is taken and ends nothing, and the launch goes on. The specification has it end the place (`an_outcome_after_a_drop_is_recorded`), so `decide` takes it. In each row that takes an answer, one whose named work leads back to the place is R (decision 16). The test `today_answers_each_request_as_the_table_says` asks each request in each state of today's engine, before a check moves. The column *waiting on work* and what the table says of `waits` have no check of today. Their cases run against `decide` alone. This change decides the rows **launch**, **drop** and **done** in `decide`, and what ends a wait on work. The second change decides the other rows.

An act that runs is not a state of its own. A request that needs the same agent or the same worktree as an act that runs is decided so:

| while this act runs | drop, done | stop | retry | others |
|---|---|---|---|---|
| `create_place`, `run_setup` | T: the tidy starts after its end | R: no agent | R | as *creating* |
| `open_agent` | T: `close_agent` after its end | T if forced: the same. Else R: the agent is not quiet | R: the terminal has not answered for the start | as the table |
| `close_agent` | T: nothing more is closed | T: nothing more is closed | R until its end: the agent has begun and is live | a message T: it waits in the log |
| `hand_words` | as *running*, and its end is recorded | as *running*, and its end is recorded | T if quiet or forced: its end is recorded. Else R | a second answer R, naming the first |
| `submit` | T: its end is recorded, then `withdraw` | as the table | a stage: as the table. The submission: decided after its end, as *submitted* | as the table |
| `take_base` | T: its end is recorded, then `withdraw` | as the table | R for the submission: the take is open | take S |
| `remove_place` | S | R: no live agent | R | R |

What `decide` does with an act's end. "Tried again" and "sent once more" begin an act with a new id. "Does it again", in the last column, runs the same act under its own id (decision 7):

| act | done | failed or its limit reached | left with no end after a restart |
|---|---|---|---|
| each | `ActEnded` with the act's own facts, then what the state now asks for | `ActEnded` with the words, then the row's next step | a look; "happened" is *done*, "did not happen" does it again, "cannot tell" is *failed* |
| `create_place` | `PlaceCreated`, `run_setup` | `PlaceEnded` as refused, `remove_place` | as above |
| `run_setup` | `ReadinessStepFinished` for each step, room | the steps, and a wait on the caller | does it again |
| `open_agent` | `AgentOpened`, `hand_words` | `StageEnded` as never begun, room given back | as above |
| `close_agent` | what asked for it: `StageStopped`, `StageHibernated`, a fresh run, or the tidy | the stage stays as it is, and the asker gets the words | as above |
| `hand_words` | `PromptReceived`, `MessageReceived` or `AnswerReceived` | sent once more, then `StageEnded` as never begun for a prompt, else the asker gets the words | "cannot tell" sends nothing again |
| `submit` | `SubmissionQueued` | `SubmissionBlocked`, and a wait on the caller | as above |
| `take_base` | `TakeQueued` | `TakeEnded` as failed | as above |
| `launch_place` | `FixLaunched` | tried again at the next settle | as above |
| `remove_place` | `PlaceRemoved`, then `PlaceTidied` once no delivery is owed | kept, with the words; tried again at the next settle | as above |

## Where each fact goes

The changes that move the facts, by the number that the tables use:

| | change | facts of today | new facts |
|---|---|---|---|
| 1 | `flume-decides-each-change-of-a-place-in-one-function` (this one) | 14 | |
| 1b | `each-change-of-flume-goes-through-the-one-function`, the second change | 9 | 1 |
| 2 | `a-places-launch-waits-and-runs-are-events` | 148 | |
| 3 | `flume-starts-a-launch-once-for-its-id` | 1 | |
| 4 | `each-merge-and-fix-of-a-place-is-an-event` | 39 | |
| 5 | `what-only-this-computer-needs-is-in-the-computers-own-store` | 37 | |
| 6 | `each-wait-in-flume-says-whom-or-what-it-is-on` | 52 | 7 |
| 7 | `the-new-flume-keeps-no-file-of-a-places-state` | 2 | |
| | moved already | 15 | |
| | **all** | **317** | **8** |

Of today's facts, by home: 210 in events of the drive's store, 15 in that store already, 40 worked out at the read, 31 in events of the computer's own store, 21 in a material. The 8 new ones are in events of the drive's store from the first day and never in the document.

The numbers are the inventory's, which counts 321. Its facts 9, 41 to 43, 222, 224 to 229 and 258 are a hold's. They go with it (decision 15) and have no row. Its fact 110, a start's messages, has none either: a message is an entry of Flume's log (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`). The rows 330 to 338 are the 9 facts that a place's state holds and the inventory does not. Of its 309 with no hold it counts 222 for the drive, 16 in the store already, 21 worked out and 50 for the computer, and counts no files apart. The differences are these, and no fact is lost in them:

- **21 facts are materials.** 18 of them the inventory counts for the drive: the resolved kind, the four settings, the parameters, a start's settings and its record, the words of a dialog, the statechart's template, three of a session's declaration, a contested file list, and four of a stage's end: its report, the agent's last words, what it made and a command's output. They hold a repository's content, an agent's transcript, a screen, a log or environment values, and the drive's store syncs. The other 3 it counts for the computer: the secret, twice, and the last screen.
- **8 facts of the computer are worked out**: whether an agent is being opened, whether words are being handed over, who takes an answer, who makes the place, and four marks of a call to the merge queue in flight or cut off. Each is an `ActStarted` with no `ActEnded`. The act's start must be written with the decision, in one commit, so it is in the drive's store, and a second record of it could differ.
- **9 facts of the computer are the telemetry's, made again from the events**: the spans of a place, of a run and of a wait, and what a wait's span says. Flume decides nothing from them, so no event holds them ("The spans of a trace" below).
- **1 fact that the inventory has in the store already is not all there**: when a start began. A resume of the run is a new time, which `StageResumed` gives from change 2.
- **1 fact moves from the drive to the computer**: when the agent was first seen quiet. It is a last look at an agent, and those stay on the host. What it causes, `StageStuck`, names the time in the drive's store.

The 9 facts of change 1b are marks of a call that an old writer makes, the setup's steps, which a retry runs again, and why a close failed. They can be read from events only once each such call is an act of `decide`.

"Moved already" facts are read from today's forms of their events. Once Flume writes version 10's event of the same name, the tables read them from every form that a store holds, as "Older forms" below lists.

Tests with the prefix `reads_back_` commit the event to a scratch store, build the state anew from the tables, and compare every field of the row. They are unit tests of the crate `flume`, in the drive store's profile. Those with `works_out_` are unit tests of flume-core. The change that moves a fact adds the test, except for the 15 whose tests stand.

| # | fact | home | where | moved by | test that reads it back |
|---|---|---|---|---|---|
| 1 | `HeldState.phase` | event of the drive's store | PlaceCreated.act; PlaceEnded.outcome; PlaceRemoved.act; PlaceTidied | 1 | `reads_back_place_created` |
| 2 | `HeldState.readiness` | event of the drive's store | ReadinessStepFinished.step, .passed; the output in .output_file | 1b | `reads_back_readiness_step_finished` |
| 3 | `HeldState.current` | worked out at the read | the stage of the newest StageStarted or open RoomWaitBegan | 2 | `works_out_held_state_current` |
| 4 | `HeldState.failures` | event of the drive's store | ActEnded.result, .words of a close | 1b | `reads_back_act_ended` |
| 5 | `HeldState.priority` | event of the drive's store | PlaceLaunched.priority; PlacePriorityChanged.priority | 2 | `reads_back_place_launched` |
| 6 | `HeldState.priority_from` | event of the drive's store | PlaceLaunched.priority_source, .priority_control; PlacePriorityChanged.source, .control | 2 | `reads_back_place_launched` |
| 7 | `HeldState.shown` | event of the computer's store | CluesShown.clues | 5 | `reads_back_clues_shown` |
| 8 | `HeldState.role` | event of the drive's store | PlaceLaunched.role | 2 | `reads_back_place_launched` |
| 10 | `HeldState.waiting` | event of the drive's store | WaitBegan.wait, .on (person); WaitEnded.wait | 6 | `reads_back_wait_began` |
| 11 | `HeldState.stall_after` | event of the drive's store | PlaceLaunched.stall_after_seconds | 2 | `reads_back_place_launched` |
| 12 | `HeldState.unwoken` | event of the drive's store | RoleWakeFailed.role, .words; RoleWoken.role | 6 | `reads_back_role_wake_failed` |
| 13 | `HeldState.moves` | event of the drive's store | AccountChanged.stage | 2 | `reads_back_account_changed` |
| 14 | `HeldState.unsettled` | event of the drive's store | StartSettingsDiffered.run_id | 2 | `reads_back_start_settings_differed` |
| 15 | `HeldState.uncarried` | event of the drive's store | ConversationCarryFailed.run_id | 2 | `reads_back_conversation_carry_failed` |
| 16 | `HeldState.terminals` | event of the computer's store | TerminalUsed.terminal | 5 | `reads_back_terminal_used` |
| 17 | `HeldState.forecast` | event of the drive's store | ForecastChanged.result | 4 | `reads_back_forecast_changed` |
| 18 | `HeldState.fixes` | event of the drive's store | FixLaunched.fix; FixEnded.fix | 4 | `reads_back_fix_launched` |
| 19 | `HeldState.contested` | event of the drive's store | WaitBegan.contest; WaitEnded.wait | 6 | `reads_back_wait_began` |
| 20 | `HeldState.done_moves` | event of the drive's store | MoveClaimed.made | 1 | `reads_back_move_claimed` |
| 21 | `HeldState.done_controls` | event of the drive's store | v1.LiveControlAnswered.id, .words | 1 | `reads_back_live_control_answered` |
| 22 | `PlaceRecord.id` | event of the computer's store | PlaceRegistered.path | 5 | `reads_back_place_registered` |
| 23 | `PlaceRecord.repository` | event of the computer's store | PlaceRegistered.repository_path | 5 | `reads_back_place_registered` |
| 24 | `PlaceRecord.location` | event of the computer's store | PlaceRegistered.location_path | 5 | `reads_back_place_registered` |
| 25 | `PlaceRecord.address` | in the store already | v1.PlaceLaunched.repository | moved already | `a_read_joins_the_document_with_the_store` |
| 26 | `PlaceRecord.name` | in the store already | v1.PlaceLaunched.name | moved already | `a_read_joins_the_document_with_the_store` |
| 27 | `PlaceRecord.branch` | in the store already | v1.PlaceLaunched.branch | moved already | `a_read_joins_the_document_with_the_store` |
| 28 | `PlaceRecord.base` | in the store already | v1.PlaceLaunched.base | moved already | `a_read_joins_the_document_with_the_store` |
| 29 | `PlaceRecord.kind` | material, by its fingerprint | PlaceLaunched.kind_file; its .stages and .lands in the event | 2 | `reads_back_the_file_of_place_launched` |
| 30 | `PlaceRecord.declared` | event of the drive's store | PlaceLaunched.declared_by | 2 | `reads_back_place_launched` |
| 31 | `PlaceRecord.kind_from` | event of the drive's store | PlaceLaunched.kind_source | 2 | `reads_back_place_launched` |
| 32 | `PlaceRecord.base_revision` | event of the drive's store | PlaceLaunched.base_revision; BaseRevisionChanged.revision | 2 | `reads_back_place_launched` |
| 33 | `PlaceRecord.base_from` | event of the drive's store | PlaceLaunched.base_source; BaseRevisionChanged.source | 2 | `reads_back_place_launched` |
| 34 | `PlaceRecord.binding` | event of the drive's store | PlaceLaunched.binding | 2 | `reads_back_place_launched` |
| 35 | `PlaceRecord.brief` | event of the drive's store | PlaceLaunched.brief | 2 | `reads_back_place_launched` |
| 36 | `PlaceRecord.mark` | event of the drive's store | PlaceLaunched.mark | 2 | `reads_back_place_launched` |
| 37 | `PlaceRecord.settings` | material, by its fingerprint | PlaceLaunched.settings_file; the variables' names in .variables | 2 | `reads_back_the_file_of_place_launched` |
| 38 | `PlaceRecord.every_stage` | material, by its fingerprint | PlaceLaunched.settings_file; the variables' names in .variables | 2 | `reads_back_the_file_of_place_launched` |
| 39 | `PlaceRecord.repository_settings` | material, by its fingerprint | PlaceLaunched.settings_file; the variables' names in .variables | 2 | `reads_back_the_file_of_place_launched` |
| 40 | `PlaceRecord.repository_agents` | material, by its fingerprint | PlaceLaunched.settings_file; the variables' names in .variables | 2 | `reads_back_the_file_of_place_launched` |
| 44 | `PlaceRecord.recipients` | event of the drive's store | PlaceLaunched.recipients | 2 | `reads_back_place_launched` |
| 45 | `PlaceRecord.recipients_from` | event of the drive's store | PlaceLaunched.recipients_source | 2 | `reads_back_place_launched` |
| 46 | `PlaceRecord.stream` | event of the drive's store | PlaceLaunched.stream, .stream_source, .stream_selector, .stream_control; PlaceStreamChanged.stream | 2 | `reads_back_place_launched` |
| 47 | `PlaceRecord.intent` | event of the drive's store | PlaceLaunched.intent, .launch | 3 | `reads_back_place_launched` |
| 48 | `PlaceRecord.fixes_as` | event of the drive's store | PlaceLaunched.fix_kind | 2 | `reads_back_place_launched` |
| 49 | `PlaceRecord.fix_of` | event of the drive's store | PlaceLaunched.fix_of | 2 | `reads_back_place_launched` |
| 50 | `PlaceRecord.notes_of` | event of the drive's store | PlaceLaunched.notes_of | 2 | `reads_back_place_launched` |
| 51 | `PlaceRecord.token` | event of the drive's store | PlaceLaunched.token | 2 | `reads_back_place_launched` |
| 52 | `PlaceRecord.drive` | worked out at the read | the drive whose store holds the PlaceLaunched | 7 | `works_out_place_record_drive` |
| 53 | `PlaceRecord.params` | material, by its fingerprint | PlaceLaunched.params_file | 2 | `reads_back_the_file_of_place_launched` |
| 54 | `PlaceRecord.claims_origin` | event of the drive's store | PlaceLaunched.claims_origin | 2 | `reads_back_place_launched` |
| 55 | `CheckoutHeld.repository` | event of the computer's store | CheckoutRegistered.repository_path | 5 | `reads_back_checkout_registered` |
| 56 | `CheckoutHeld.folder` | event of the computer's store | CheckoutRegistered.folder_path | 5 | `reads_back_checkout_registered` |
| 57 | `CheckoutHeld.address` | event of the drive's store | CheckoutAdded.address | 2 | `reads_back_checkout_added` |
| 58 | `CheckoutHeld.base` | event of the drive's store | CheckoutAdded.base | 2 | `reads_back_checkout_added` |
| 59 | `CheckoutHeld.binding` | event of the drive's store | CheckoutAdded.binding | 2 | `reads_back_checkout_added` |
| 60 | `CheckoutHeld.revision` | event of the drive's store | CheckoutAdded.revision; CheckoutMoved.revision | 2 | `reads_back_checkout_added` |
| 61 | `CheckoutHeld.base_from` | event of the drive's store | CheckoutAdded.source; CheckoutMoved.source | 2 | `reads_back_checkout_added` |
| 62 | `CheckoutHeld.moved_at` | event of the drive's store | CheckoutMoved.at | 2 | `reads_back_checkout_moved` |
| 63 | `CheckoutHeld.unmoved` | event of the drive's store | CheckoutMoveFailed.tip, .words | 2 | `reads_back_checkout_move_failed` |
| 64 | `StageHeld.name` | event of the drive's store | PlaceLaunched.stages | 2 | `reads_back_place_launched` |
| 65 | `StageHeld.state` | event of the drive's store | StageStarted.stage; AgentOpened.run_id; AgentStarted.run_id; StageRefused.stage; StageStuck.run_id; StageRecovered.run_id; StageStopped.run_id; StageEnded.outcome; StageHibernated.run_id; StageResumed.run_id; RoomWaitBegan.stage | 2 | `reads_back_stage_started` |
| 66 | `StageHeld.starts` | in the store already | v1.StageStarted.run | moved already | `a_read_joins_a_stages_runs_from_the_store` |
| 67 | `StageHeld.refused_part` | event of the drive's store | StageRefused.part | 2 | `reads_back_stage_refused` |
| 68 | `StageHeld.refused_setting` | event of the drive's store | StageRefused.setting | 2 | `reads_back_stage_refused` |
| 69 | `StageHeld.since` | event of the drive's store | the .at of the event that gave the state: StageStarted.at and the others | 2 | `reads_back_each_stage_state` |
| 70 | `StageHeld.wait_recorded` | worked out at the read | the stage's open RoomWaitBegan | 2 | `works_out_stage_held_wait_recorded` |
| 71 | `StageHeld.made_from` | event of the drive's store | StageEntered.made_count | 2 | `reads_back_stage_entered` |
| 72 | `StageHeld.counts` | event of the drive's store | StageStarted.counted | 2 | `reads_back_stage_started` |
| 73 | `StageHeld.room` | event of the drive's store | RoomWaitBegan.stage; RoomWaitEnded.stage | 2 | `reads_back_room_wait_began` |
| 74 | `StageHeld.round` | event of the drive's store | WaitBegan.wait, .on (round); WaitEnded.wait | 6 | `reads_back_wait_began` |
| 75 | `StartHeld.n` | in the store already | v1.StageStarted.run | moved already | `a_read_joins_a_stages_runs_from_the_store` |
| 76 | `StartHeld.started_at` | event of the drive's store | v1.StageStarted.started_at; StageResumed.at of the newest resume | 2 | `reads_back_stage_resumed` |
| 77 | `StartHeld.command` | event of the drive's store | StageStarted.command | 2 | `reads_back_stage_started` |
| 78 | `StartHeld.start_head` | event of the drive's store | StageStarted.start_head | 2 | `reads_back_stage_started` |
| 79 | `StartHeld.made_from` | event of the drive's store | StageStarted.made_count | 2 | `reads_back_stage_started` |
| 80 | `StartHeld.words` | event of the drive's store | StageStarted.words | 2 | `reads_back_stage_started` |
| 81 | `StartHeld.identity` | event of the drive's store | StageStarted.stage, .run; AgentOpened.resume | 2 | `reads_back_stage_started` |
| 82 | `StartHeld.secret` | material, by its fingerprint | AgentRegistered.secret_file | 5 | `reads_back_the_file_of_agent_registered` |
| 83 | `StartHeld.program` | event of the drive's store | StageStarted.program | 2 | `reads_back_stage_started` |
| 84 | `StartHeld.settings` | material, by its fingerprint | StageStarted.start_file | 2 | `reads_back_the_file_of_stage_started` |
| 85 | `StartHeld.start_record` | material, by its fingerprint | StageStarted.start_file | 2 | `reads_back_the_file_of_stage_started` |
| 86 | `StartHeld.from` | event of the drive's store | StageStarted.settings_from | 2 | `reads_back_stage_started` |
| 87 | `StartHeld.account` | event of the drive's store | StageStarted.pool, .account, .account_source | 2 | `reads_back_stage_started` |
| 88 | `StartHeld.record` | event of the computer's store | AgentRecordFound.record_path | 5 | `reads_back_agent_record_found` |
| 89 | `StartHeld.prompt` | event of the drive's store | PromptSent.prompt_file, .carried, .at; PromptReceived.at | 2 | `reads_back_prompt_sent` |
| 90 | `StartHeld.begun_at` | event of the drive's store | AgentStarted.at | 2 | `reads_back_agent_started` |
| 91 | `StartHeld.first_quiet` | event of the computer's store | AgentRead.quiet_since_at | 5 | `reads_back_agent_read` |
| 92 | `StartHeld.last_head` | event of the drive's store | AgentHeadMoved.head | 2 | `reads_back_agent_head_moved` |
| 93 | `StartHeld.last_head_move` | event of the drive's store | AgentHeadMoved.at | 2 | `reads_back_agent_head_moved` |
| 94 | `StartHeld.past_limit` | event of the drive's store | StageLimitPassed.at | 2 | `reads_back_stage_limit_passed` |
| 95 | `StartHeld.printed` | event of the computer's store | AgentRegistered.printed_file | 5 | `reads_back_agent_registered` |
| 96 | `StartHeld.opening` | worked out at the read | the open ActStarted that opens the agent | 1b | `works_out_start_held_opening` |
| 97 | `StartHeld.group` | event of the drive's store | StageStarted.group | 2 | `reads_back_stage_started` |
| 98 | `StartHeld.may_name` | event of the drive's store | StageStarted.may_name | 2 | `reads_back_stage_started` |
| 99 | `StartHeld.dialog` | material, by its fingerprint | AgentDialogOpened.dialog_file; AgentDialogClosed.run_id | 2 | `reads_back_the_file_of_agent_dialog_opened` |
| 100 | `StartHeld.conversation` | event of the drive's store | StageStarted.conversation | 2 | `reads_back_stage_started` |
| 101 | `StartHeld.session` | event of the drive's store | StageStarted.session_name, .session_source | 2 | `reads_back_stage_started` |
| 102 | `StartHeld.label` | event of the drive's store | StageStarted.label, .label_source | 2 | `reads_back_stage_started` |
| 103 | `StartHeld.terminal` | event of the computer's store | AgentRegistered.terminal | 5 | `reads_back_agent_registered` |
| 104 | `StartHeld.stream` | event of the drive's store | StageStarted.stream | 2 | `reads_back_stage_started` |
| 105 | `StartHeld.own` | event of the drive's store | StageStarted.own_settings | 2 | `reads_back_stage_started` |
| 106 | `StartHeld.answered` | event of the drive's store | AnswerReceived.run_id | 2 | `reads_back_answer_received` |
| 107 | `StartHeld.hibernated` | event of the drive's store | StageHibernated.why, .at | 2 | `reads_back_stage_hibernated` |
| 108 | `StartHeld.resumes` | event of the drive's store | StageResumed.resume, .by, .at | 2 | `reads_back_stage_resumed` |
| 109 | `StartHeld.handing` | worked out at the read | the open ActStarted that hands words | 1b | `works_out_start_held_handing` |
| 111 | `StartHeld.counts` | event of the drive's store | StageStarted.counted | 2 | `reads_back_stage_started` |
| 112 | `StartHeld.boom` | event of the drive's store | StageStarted.boom_entry | 2 | `reads_back_stage_started` |
| 113 | `StartHeld.asked` | event of the drive's store | AnswerReceived.counted | 2 | `reads_back_answer_received` |
| 114 | `StartHeld.span` | worked out at the read | the span id made from the StageStarted of its run | 5 | `works_out_start_held_span` |
| 115 | `StartHeld.asking_since` | event of the computer's store | AgentRead.asking_since_at | 5 | `reads_back_agent_read` |
| 116 | `StartHeld.waiting_read` | event of the computer's store | AgentRead.waiting_since_at | 5 | `reads_back_agent_read` |
| 117 | `StartHeld.unread_since` | event of the computer's store | AgentRead.unread_since_at | 5 | `reads_back_agent_read` |
| 118 | `StartHeld.own_work_since` | event of the computer's store | AgentRead.own_work_since_at | 5 | `reads_back_agent_read` |
| 119 | `StartHeld.unanswered` | event of the computer's store | AgentRead.unanswered_since_at | 5 | `reads_back_agent_read` |
| 120 | `StartHeld.observed` | event of the computer's store | AgentRead.exited | 5 | `reads_back_agent_read` |
| 121 | `StartHeld.outlives_since` | event of the computer's store | AgentRead.outlives_since_at | 5 | `reads_back_agent_read` |
| 122 | `StartHeld.ended_quiet_at` | event of the computer's store | AgentRead.ended_quiet_at | 5 | `reads_back_agent_read` |
| 123 | `StartHeld.named` | event of the computer's store | SessionNamed.run_id | 5 | `reads_back_session_named` |
| 124 | `RoomWait.order` | event of the computer's store | StageOrdered.order | 5 | `reads_back_stage_ordered` |
| 125 | `RoomWait.words` | event of the drive's store | RoomWaitBegan.words | 2 | `reads_back_room_wait_began` |
| 126 | `RoomWait.carry` | event of the drive's store | RoomWaitBegan.carry | 2 | `reads_back_room_wait_began` |
| 127 | `RoomWait.live` | event of the computer's store | ConversationProcessesRead.processes | 5 | `reads_back_conversation_processes_read` |
| 128 | `RoomWait.live_unread` | event of the computer's store | ConversationProcessesRead.unread_words | 5 | `reads_back_conversation_processes_read` |
| 129 | `RoomWait.left` | event of the computer's store | ConversationProcessesRead.left | 5 | `reads_back_conversation_processes_read` |
| 130 | `CarryFrom.start` | event of the drive's store | RoomWaitBegan.carry (its run_id) | 2 | `reads_back_room_wait_began` |
| 131 | `CarryFrom.cause` | event of the drive's store | RoomWaitBegan.carry (its cause) | 2 | `reads_back_room_wait_began` |
| 132 | `CarryFrom.carry` | event of the drive's store | RoomWaitBegan.carry (its carried) | 2 | `reads_back_room_wait_began` |
| 133 | `CarryFrom.why` | event of the drive's store | RoomWaitBegan.carry (its words) | 2 | `reads_back_room_wait_began` |
| 134 | `CarryFrom.resumed_by` | event of the drive's store | RoomWaitBegan.carry (its resumed_by) | 2 | `reads_back_room_wait_began` |
| 135 | `RoundHeld.began` | event of the drive's store | WaitBegan.round_from | 6 | `reads_back_wait_began` |
| 136 | `RoundHeld.since` | event of the drive's store | WaitBegan.since_at | 6 | `reads_back_wait_began` |
| 137 | `RoundHeld.waiting` | event of the drive's store | WaitChanged.waiting | 6 | `reads_back_wait_changed` |
| 138 | `RoundHeld.unread` | event of the drive's store | WaitChanged.words | 6 | `reads_back_wait_changed` |
| 139 | `RoundHeld.taken` | event of the drive's store | WaitEnded.taken | 6 | `reads_back_wait_ended` |
| 140 | `StageEnd.head` | event of the drive's store | StageEnded.head | 2 | `reads_back_stage_ended` |
| 141 | `StageEnd.words` | event of the drive's store | StageEnded.words | 2 | `reads_back_stage_ended` |
| 142 | `StageEnd.needs` | event of the drive's store | StageEnded.needs | 2 | `reads_back_stage_ended` |
| 143 | `StageEnd.addressee` | event of the drive's store | StageEnded.addressee | 2 | `reads_back_stage_ended` |
| 144 | `StageEnd.commits` | event of the drive's store | StageEnded.commits | 2 | `reads_back_stage_ended` |
| 145 | `StageEnd.group` | event of the drive's store | StageEnded.group | 2 | `reads_back_stage_ended` |
| 146 | `StageEnd.report` | material, by its fingerprint | StageEnded.report_file | 2 | `reads_back_the_file_of_stage_ended` |
| 147 | `StageEnd.last_words` | material, by its fingerprint | StageEnded.last_words_file | 2 | `reads_back_the_file_of_stage_ended` |
| 148 | `StageEnd.made` | material, by its fingerprint | StageEnded.made_file | 2 | `reads_back_the_file_of_stage_ended` |
| 149 | `StageEnd.ran` | material, by its fingerprint | StageEnded.output_file; the exit code in .exit_code | 2 | `reads_back_the_file_of_stage_ended` |
| 150 | `StageEnd.screen` | material, by its fingerprint | ScreenRead.screen_file | 5 | `reads_back_the_file_of_screen_read` |
| 151 | `StageEnd.unsettled` | event of the drive's store | StageEnded.settings_missing | 2 | `reads_back_stage_ended` |
| 152 | `StageEnd.left_in_pane` | event of the computer's store | AgentLeft.process | 5 | `reads_back_agent_left` |
| 153 | `StageEnd.open_until` | event of the drive's store | SessionKeptOpen.until_at | 2 | `reads_back_session_kept_open` |
| 154 | `StageEnd.closed` | event of the drive's store | SessionClosed.by, .at | 2 | `reads_back_session_closed` |
| 155 | `StageEnd.idle_since` | event of the drive's store | SessionIdled.at | 2 | `reads_back_session_idled` |
| 156 | `StageEnd.no_round_on` | event of the drive's store | StageEnded.no_round_on | 2 | `reads_back_stage_ended` |
| 157 | `SubmissionHeld.due` | event of the drive's store | SubmissionRequested.at | 4 | `reads_back_submission_requested` |
| 158 | `SubmissionHeld.submits` | event of the drive's store | SubmissionQueued.submission | 4 | `reads_back_submission_queued` |
| 159 | `SubmissionHeld.id` | event of the drive's store | SubmissionQueued.entry | 4 | `reads_back_submission_queued` |
| 160 | `SubmissionHeld.request` | event of the drive's store | SubmissionQueued.request | 4 | `reads_back_submission_queued` |
| 161 | `SubmissionHeld.before` | event of the drive's store | SubmissionQueued.previous_entry | 4 | `reads_back_submission_queued` |
| 162 | `SubmissionHeld.submitting` | worked out at the read | the open ActStarted that submits | 1b | `works_out_submission_held_submitting` |
| 163 | `SubmissionHeld.cut_off` | worked out at the read | an open ActStarted that submits, of a run of flume host that ended | 1b | `works_out_submission_held_cut_off` |
| 164 | `SubmissionHeld.send_backs` | event of the drive's store | WorkSentBack.count | 4 | `reads_back_work_sent_back` |
| 165 | `SubmissionHeld.verdict` | event of the drive's store | SubmissionEnded.outcome, .commit, .words, .files_file, .entries, .place_removed, .branch_removed | 4 | `reads_back_submission_ended` |
| 166 | `SubmissionHeld.onto` | event of the drive's store | SubmissionEnded.onto | 4 | `reads_back_submission_ended` |
| 167 | `SubmissionHeld.waiting` | event of the drive's store | SubmissionBlocked.words | 4 | `reads_back_submission_blocked` |
| 168 | `SubmissionHeld.waiting_since` | event of the drive's store | SubmissionBlocked.at | 4 | `reads_back_submission_blocked` |
| 169 | `SubmissionHeld.unread` | event of the computer's store | SubmissionUnread.words | 5 | `reads_back_submission_unread` |
| 170 | `SubmissionHeld.passed_over` | event of the computer's store | EntryPassedOver.entry | 5 | `reads_back_entry_passed_over` |
| 171 | `SubmissionHeld.landing_refused` | event of the drive's store | LandingRefused.of | 4 | `reads_back_landing_refused` |
| 172 | `TakeHeld.takes` | event of the drive's store | TakeRequested.take | 4 | `reads_back_take_requested` |
| 173 | `TakeHeld.revision` | event of the drive's store | TakeQueued.revision | 4 | `reads_back_take_queued` |
| 174 | `TakeHeld.asked` | event of the drive's store | TakeRequested.at | 4 | `reads_back_take_requested` |
| 175 | `TakeHeld.id` | event of the drive's store | TakeQueued.entry | 4 | `reads_back_take_queued` |
| 176 | `TakeHeld.request` | event of the drive's store | TakeQueued.request | 4 | `reads_back_take_queued` |
| 177 | `TakeHeld.before` | event of the drive's store | TakeQueued.previous_entry | 4 | `reads_back_take_queued` |
| 178 | `TakeHeld.verdict` | event of the drive's store | TakeEnded.outcome, .commit, .words, .files_file, .entries | 4 | `reads_back_take_ended` |
| 179 | `TakeHeld.held` | event of the drive's store | LandingRefused.words | 4 | `reads_back_landing_refused` |
| 180 | `TakeHeld.asking` | worked out at the read | the open ActStarted that takes | 1b | `works_out_take_held_asking` |
| 181 | `TakeHeld.cut_off` | worked out at the read | an open ActStarted that takes, of a run of flume host that ended | 1b | `works_out_take_held_cut_off` |
| 182 | `TakeHeld.follows` | event of the drive's store | PlaceLaunched.follows_takes | 2 | `reads_back_place_launched` |
| 183 | `TakeHeld.fix_waits` | event of the drive's store | WaitBegan.wait, .on (work) | 4 | `reads_back_wait_began` |
| 184 | `TakeHeld.failed_at` | event of the drive's store | TakeEnded.at | 4 | `reads_back_take_ended` |
| 185 | `ChartHeld.template` | material, by its fingerprint | PlaceLaunched.template_file | 2 | `reads_back_the_file_of_place_launched` |
| 186 | `ChartHeld.words` | event of the drive's store | WorkSentBack.words | 2 | `reads_back_work_sent_back` |
| 187 | `ChartHeld.over` | worked out at the read | the statechart's state after the newest TransitionApplied | 2 | `works_out_chart_held_over` |
| 188 | `ChartHeld.decisions` | worked out at the read | the statechart's state and its template | 2 | `works_out_chart_held_decisions` |
| 189 | `ObjectHeld.regions` | event of the drive's store | TransitionApplied.regions | 2 | `reads_back_transition_applied` |
| 190 | `ObjectHeld.entered_at` | event of the drive's store | TransitionApplied.at | 2 | `reads_back_transition_applied` |
| 191 | `ObjectHeld.counters` | event of the drive's store | TransitionApplied.counters | 2 | `reads_back_transition_applied` |
| 192 | `ObjectHeld.applied` | event of the drive's store | TransitionApplied.transition | 2 | `reads_back_transition_applied` |
| 193 | `ObjectHeld.set_aside` | event of the drive's store | TransitionApplied.set_aside | 2 | `reads_back_transition_applied` |
| 194 | `AnswerGiven.id` | event of the drive's store | DecisionAnswered.answer_id | 2 | `reads_back_decision_answered` |
| 195 | `AnswerGiven.region` | event of the drive's store | DecisionAnswered.region | 2 | `reads_back_decision_answered` |
| 196 | `AnswerGiven.answer` | event of the drive's store | DecisionAnswered.answer | 2 | `reads_back_decision_answered` |
| 197 | `AnswerGiven.by` | event of the drive's store | DecisionAnswered.by | 2 | `reads_back_decision_answered` |
| 198 | `AnswerGiven.at` | event of the drive's store | DecisionAnswered.at | 2 | `reads_back_decision_answered` |
| 199 | `ChartStageHeld.entry` | event of the drive's store | StageEntered.entry | 2 | `reads_back_stage_entered` |
| 200 | `ChartStageHeld.send_backs` | event of the drive's store | WorkSentBack.count | 2 | `reads_back_work_sent_back` |
| 201 | `ChartSession.stage` | event of the drive's store | SessionAdded.stage | 2 | `reads_back_session_added` |
| 202 | `ChartSession.entry` | event of the drive's store | SessionAdded.entry | 2 | `reads_back_session_added` |
| 203 | `ChartSession.n` | event of the drive's store | SessionAdded.session | 2 | `reads_back_session_added` |
| 204 | `ChartSession.file` | material, by its fingerprint | SessionAdded.declaration_file | 2 | `reads_back_the_file_of_session_added` |
| 205 | `ChartSession.declared` | material, by its fingerprint | SessionAdded.declaration_file | 2 | `reads_back_the_file_of_session_added` |
| 206 | `ChartSession.command` | material, by its fingerprint | SessionAdded.declaration_file | 2 | `reads_back_the_file_of_session_added` |
| 207 | `DecisionHeld.region` | worked out at the read | the statechart's state and its template | 2 | `works_out_decision_held_region` |
| 208 | `DecisionHeld.state` | worked out at the read | the statechart's state and its template | 2 | `works_out_decision_held_state` |
| 209 | `DecisionHeld.kind` | worked out at the read | the statechart's state and its template | 2 | `works_out_decision_held_kind` |
| 210 | `DecisionHeld.answers` | worked out at the read | the statechart's state and its template | 2 | `works_out_decision_held_answers` |
| 211 | `DecisionHeld.shows` | worked out at the read | the statechart's state and its template | 2 | `works_out_decision_held_shows` |
| 212 | `DecisionHeld.since` | worked out at the read | the statechart's state and its template | 2 | `works_out_decision_held_since` |
| 213 | `TraceHeld.trace` | in the store already | v1.PlaceLaunched.place | moved already | `a_read_joins_the_document_with_the_store` |
| 214 | `TraceHeld.from` | in the store already | v1.PlaceLaunched.launched_at | moved already | `a_read_joins_the_document_with_the_store` |
| 215 | `TraceHeld.span` | worked out at the read | the span id made from its PlaceLaunched | 5 | `works_out_trace_held_span` |
| 216 | `TraceHeld.ended` | worked out at the read | the time of the place's PlaceEnded | 5 | `works_out_trace_held_ended` |
| 217 | `WaitHeld.span` | worked out at the read | the span id made from its WaitBegan or RoomWaitBegan | 6 | `works_out_wait_held_span` |
| 218 | `WaitHeld.stage` | worked out at the read | WaitBegan.stage, RoomWaitBegan.stage | 6 | `works_out_wait_held_stage` |
| 219 | `WaitHeld.on` | worked out at the read | WaitBegan.on; the host for a RoomWaitBegan | 6 | `works_out_wait_held_on` |
| 220 | `WaitHeld.for_move` | worked out at the read | WaitBegan.move | 6 | `works_out_wait_held_for_move` |
| 221 | `WaitHeld.since` | worked out at the read | the time of its WaitBegan or RoomWaitBegan | 6 | `works_out_wait_held_since` |
| 223 | `WaitHeld.stalled` | worked out at the read | a WaitStalled of its wait | 6 | `works_out_wait_held_stalled` |
| 230 | `Waiting.on` | event of the drive's store | WaitBegan.move | 6 | `reads_back_wait_began` |
| 231 | `Waiting.stalled` | event of the drive's store | WaitStalled.at | 6 | `reads_back_wait_stalled` |
| 232 | `WaitingOn.act` | worked out at the read | the place's stages, submission and questions, once each is an event | 6 | `works_out_waiting_on_act` |
| 233 | `WaitingOn.stage` | worked out at the read | the place's stages, submission and questions, once each is an event | 6 | `works_out_waiting_on_stage` |
| 234 | `WaitingOn.why` | worked out at the read | the place's stages, submission and questions, once each is an event | 6 | `works_out_waiting_on_why` |
| 235 | `WaitingOn.since` | worked out at the read | the place's stages, submission and questions, once each is an event | 6 | `works_out_waiting_on_since` |
| 236 | `WaitingOn.words` | worked out at the read | the place's stages, submission and questions, once each is an event | 6 | `works_out_waiting_on_words` |
| 237 | `WaitingOn.open_until` | worked out at the read | the place's stages, submission and questions, once each is an event | 6 | `works_out_waiting_on_open_until` |
| 238 | `WaitingOn.closed` | worked out at the read | the place's stages, submission and questions, once each is an event | 6 | `works_out_waiting_on_closed` |
| 239 | `EndHeld.read_at` | event of the drive's store | the .at of the end's event: StageStuck.at, SubmissionEnded.at, TakeEnded.at, WaitLimitPassed.at, WaitStalled.at, PlaceEnded.at | 6 | `reads_back_each_end` |
| 240 | `EndHeld.delivery_recorded` | worked out at the read | the end's key among v4.Delivery | 7 | `works_out_end_held_delivery_recorded` |
| 241 | `EndHeld.answer` | event of the drive's store | AnswerReceived.act, .key, .words, .by, .sent_at, .at | 2 | `reads_back_answer_received` |
| 242 | `EndHeld.claim` | worked out at the read | the open ActStarted that hands an answer | 1b | `works_out_end_held_claim` |
| 243 | `EndOf.Stage.stage` | in the store already | v1.StageStarted.stage | moved already | `a_read_joins_a_stages_runs_from_the_store` |
| 244 | `EndOf.Stage.start` | in the store already | v1.StageStarted.run | moved already | `a_read_joins_a_stages_runs_from_the_store` |
| 245 | `EndOf.Stage.state` | in the store already | v1.StageEnded.outcome | moved already | `a_read_joins_a_stages_runs_from_the_store` |
| 246 | `EndOf.Stage.quiet_from` | event of the drive's store | StageStuck.quiet_since_at | 2 | `reads_back_stage_stuck` |
| 247 | `EndOf.Stage.answered` | event of the drive's store | StageEnded.answers | 2 | `reads_back_stage_ended` |
| 248 | `EndOf.Stage.end` | event of the drive's store | StageEnded.end and its other fields, as the rows of StageEnd give them | 2 | `reads_back_stage_ended` |
| 249 | `EndOf.Submission.submit` | event of the drive's store | SubmissionEnded.submission | 4 | `reads_back_submission_ended` |
| 250 | `EndOf.Submission.verdict` | event of the drive's store | SubmissionEnded.outcome | 4 | `reads_back_submission_ended` |
| 251 | `EndOf.Take.take` | event of the drive's store | TakeEnded.take | 4 | `reads_back_take_ended` |
| 252 | `EndOf.Take.verdict` | event of the drive's store | TakeEnded.outcome | 4 | `reads_back_take_ended` |
| 253 | `EndOf.Stall.since` | event of the drive's store | WaitBegan.since_at | 6 | `reads_back_wait_began` |
| 254 | `EndOf.Stall.waiting` | event of the drive's store | WaitBegan.move | 6 | `reads_back_wait_began` |
| 255 | `EndOf.Stall.answerer` | event of the drive's store | WaitStalled.answerer | 6 | `reads_back_wait_stalled` |
| 256 | `EndOf.Stall.stop_short` | event of the drive's store | WaitStalled.question | 6 | `reads_back_wait_stalled` |
| 257 | `EndOf.Stall.answerer_read` | event of the drive's store | WaitStalled.answerer_words | 6 | `reads_back_wait_stalled` |
| 259 | `EndOf.Unread.stage` | event of the drive's store | WaitBegan.stage | 6 | `reads_back_wait_began` |
| 260 | `EndOf.Unread.start` | event of the drive's store | WaitBegan.run_id | 6 | `reads_back_wait_began` |
| 261 | `EndOf.Unread.since` | event of the drive's store | WaitBegan.since_at | 6 | `reads_back_wait_began` |
| 262 | `EndOf.Unread.unread` | event of the drive's store | WaitBegan.words | 6 | `reads_back_wait_began` |
| 263 | `EndOf.OwnWork.stage` | event of the drive's store | WaitBegan.stage | 6 | `reads_back_wait_began` |
| 264 | `EndOf.OwnWork.start` | event of the drive's store | WaitBegan.run_id | 6 | `reads_back_wait_began` |
| 265 | `EndOf.OwnWork.since` | event of the drive's store | WaitBegan.since_at | 6 | `reads_back_wait_began` |
| 266 | `EndOf.OwnWork.tasks` | event of the drive's store | WaitBegan.tasks | 6 | `reads_back_wait_began` |
| 267 | `EndOf.Outlives.stage` | event of the drive's store | WaitBegan.stage | 6 | `reads_back_wait_began` |
| 268 | `EndOf.Outlives.start` | event of the drive's store | WaitBegan.run_id | 6 | `reads_back_wait_began` |
| 269 | `EndOf.Outlives.since` | event of the drive's store | WaitBegan.since_at | 6 | `reads_back_wait_began` |
| 270 | `EndOf.Over.over` | in the store already | v1.PlaceEnded.outcome, .commit | moved already | `a_read_joins_the_document_with_the_store` |
| 271 | `EndOf.Over.words` | event of the drive's store | PlaceEnded.words | 1 | `reads_back_place_ended` |
| 272 | `EndOf.Nothing.words` | event of the drive's store | PlaceEnded.words | 1 | `reads_back_place_ended` |
| 273 | `EndOf.Nothing.head` | event of the drive's store | PlaceEnded.head | 1 | `reads_back_place_ended` |
| 274 | `Phase.Over.over` | in the store already | v1.PlaceEnded.outcome, .commit | moved already | `a_read_joins_the_document_with_the_store` |
| 275 | `Phase.Gone.over` | in the store already | v1.PlaceEnded.outcome, .commit | moved already | `a_read_joins_the_document_with_the_store` |
| 276 | `Phase.Tidied.over` | in the store already | v1.PlaceEnded.outcome, .commit | moved already | `a_read_joins_the_document_with_the_store` |
| 277 | `Phase.Making.by` | worked out at the read | the open ActStarted that makes the place | 1 | `works_out_phase_contents_making_by` |
| 278 | `Phase.Over.kept` | worked out at the read | the newest ActEnded of the tidy, and a fresh look at the place | 1 | `works_out_phase_contents_over_kept` |
| 279 | `Phase.Gone.at` | event of the drive's store | PlaceRemoved.at | 1 | `reads_back_place_removed` |
| 280 | `Phase.Tidied.at` | event of the drive's store | PlaceTidied.at | 1 | `reads_back_place_tidied` |
| 281 | `Phase.Tidied.pending_for` | worked out at the read | each v4.Delivery with no v4.Confirmation | 1 | `works_out_phase_contents_tidied_pending_for` |
| 282 | `HoldHeld.identity` | event of the computer's store | ProcessTrackingStarted.run_id, .resume | 5 | `reads_back_process_tracking_started` |
| 283 | `HoldHeld.scope` | event of the computer's store | ProcessTrackingStarted.scope | 5 | `reads_back_process_tracking_started` |
| 284 | `HoldHeld.unscoped` | event of the computer's store | ProcessTrackingStarted.unscoped_words | 5 | `reads_back_process_tracking_started` |
| 285 | `HoldHeld.ended_at` | event of the computer's store | ProcessTrackingEnded.at | 5 | `reads_back_process_tracking_ended` |
| 286 | `HoldHeld.secret` | material, by its fingerprint | ProcessTrackingStarted.secret_file | 5 | `reads_back_the_file_of_process_tracking_started` |
| 287 | `ForecastHeld.at` | event of the drive's store | ForecastChanged.at | 4 | `reads_back_forecast_changed` |
| 288 | `ForecastHeld.forecast` | event of the drive's store | ForecastChanged.head, .onto, .result, .files_file, .entries, .words | 4 | `reads_back_forecast_changed` |
| 289 | `BaseFix.number` | event of the drive's store | FixLaunched.fix | 4 | `reads_back_fix_launched` |
| 290 | `BaseFix.name` | event of the drive's store | FixLaunched.name | 4 | `reads_back_fix_launched` |
| 291 | `BaseFix.place` | event of the drive's store | FixLaunched.fix_place | 4 | `reads_back_fix_launched` |
| 292 | `BaseFix.cause` | event of the drive's store | FixLaunched.fix_cause | 4 | `reads_back_fix_launched` |
| 293 | `BaseFix.launched` | event of the drive's store | FixLaunched.at | 4 | `reads_back_fix_launched` |
| 294 | `BaseFix.onto` | event of the drive's store | FixLaunched.onto | 4 | `reads_back_fix_launched` |
| 295 | `BaseFix.ended` | event of the drive's store | FixEnded.outcome, .commit, .words | 4 | `reads_back_fix_ended` |
| 296 | `ContestedHeld.cause` | event of the drive's store | WaitBegan.contest (its cause) | 6 | `reads_back_wait_began` |
| 297 | `ContestedHeld.queue` | event of the drive's store | WaitBegan.contest (its queue) | 6 | `reads_back_wait_began` |
| 298 | `ContestedHeld.with` | event of the drive's store | WaitBegan.entries | 6 | `reads_back_wait_began` |
| 299 | `ContestedHeld.onto` | event of the drive's store | WaitBegan.contest (its onto) | 6 | `reads_back_wait_began` |
| 300 | `ContestedHeld.files` | material, by its fingerprint | WaitBegan.contest (its files_file) | 6 | `reads_back_the_file_of_wait_began` |
| 301 | `ContestedHeld.words` | event of the drive's store | WaitBegan.words | 6 | `reads_back_wait_began` |
| 302 | `ContestedHeld.since` | event of the drive's store | WaitBegan.since_at | 6 | `reads_back_wait_began` |
| 303 | `AccountMove.on` | event of the drive's store | AccountChanged.on | 2 | `reads_back_account_changed` |
| 304 | `AccountMove.from` | event of the drive's store | AccountChanged.from | 2 | `reads_back_account_changed` |
| 305 | `AccountMove.to` | event of the drive's store | AccountChanged.to | 2 | `reads_back_account_changed` |
| 306 | `AccountMove.why` | event of the drive's store | AccountChanged.why | 2 | `reads_back_account_changed` |
| 307 | `AccountMove.at` | event of the drive's store | AccountChanged.at | 2 | `reads_back_account_changed` |
| 308 | `AccountMove.carried` | event of the drive's store | AccountChanged.carried | 2 | `reads_back_account_changed` |
| 309 | `AccountMove.window` | event of the drive's store | AccountChanged.window | 2 | `reads_back_account_changed` |
| 310 | `AccountMove.until` | event of the drive's store | AccountChanged.until_at | 2 | `reads_back_account_changed` |
| 311 | `UnsettledStart.stage` | event of the drive's store | StageStarted.stage of the run | 2 | `reads_back_stage_started` |
| 312 | `UnsettledStart.start` | event of the drive's store | StartSettingsDiffered.run_id | 2 | `reads_back_start_settings_differed` |
| 313 | `UnsettledStart.at` | event of the drive's store | StartSettingsDiffered.at | 2 | `reads_back_start_settings_differed` |
| 314 | `UnsettledStart.unsettled` | event of the drive's store | StartSettingsDiffered.difference | 2 | `reads_back_start_settings_differed` |
| 315 | `UncarriedStart.stage` | event of the drive's store | StageStarted.stage of the run | 2 | `reads_back_stage_started` |
| 316 | `UncarriedStart.start` | event of the drive's store | ConversationCarryFailed.run_id | 2 | `reads_back_conversation_carry_failed` |
| 317 | `UncarriedStart.at` | event of the drive's store | ConversationCarryFailed.at | 2 | `reads_back_conversation_carry_failed` |
| 318 | `UncarriedStart.words` | event of the drive's store | ConversationCarryFailed.words | 2 | `reads_back_conversation_carry_failed` |
| 319 | `MoveDone.id` | event of the drive's store | MoveClaimed.made | 1 | `reads_back_move_claimed` |
| 320 | `MoveDone.taken` | event of the drive's store | MoveClaimed.taken; MoveTaken.made | 1 | `reads_back_move_claimed` |
| 321 | `MoveDone.words` | event of the drive's store | v1.MoveAnswered.words | 1 | `reads_back_move_answered` |
| 330 | `StageHeld.sent_back` | event of the drive's store | WorkSentBack.words | 2 | `reads_back_work_sent_back` |
| 331 | `StageHeld.untaken` | event of the drive's store | RetryRequested.words; QuestionAsked.words; AgentStarted.run_id | 2 | `reads_back_retry_requested` |
| 332 | `SubmissionHeld.earlier` | event of the drive's store | SubmissionQueued.submission, .entry; SubmissionEnded.submission | 4 | `reads_back_submission_queued` |
| 333 | `SubmissionHeld.request_read` | worked out at the read | SubmissionQueued.at, and the time of the last look, which flume host keeps while it runs | 4 | `works_out_submission_held_request_read` |
| 334 | `EndOf.Submission.earlier` | worked out at the read | a SubmissionQueued after the one that ended | 4 | `works_out_end_of_submission_earlier` |
| 335 | `EndOf.BranchHeld.branch` | event of the drive's store | WaitBegan.branch_hold (its branch) | 6 | `reads_back_wait_began` |
| 336 | `EndOf.BranchHeld.check` | event of the drive's store | WaitBegan.branch_hold (its check) | 6 | `reads_back_wait_began` |
| 337 | `EndOf.BranchHeld.file` | event of the drive's store | WaitBegan.branch_hold (its file) | 6 | `reads_back_wait_began` |
| 338 | `EndOf.BranchHeld.since` | event of the drive's store | WaitBegan.since_at | 6 | `reads_back_wait_began` |
| 322 | `HeldState.named_work` | event of the drive's store | WaitBegan.wait, .on (work); WaitEnded.wait | 6 | `reads_back_a_wait_on_work` |
| 323 | `NamedWork.work` | event of the drive's store | WaitBegan.work | 6 | `reads_back_a_wait_on_work` |
| 324 | `NamedWork.question` | event of the drive's store | WaitBegan.question | 6 | `reads_back_a_wait_on_work` |
| 325 | `NamedWork.since` | event of the drive's store | WaitBegan.since_at | 6 | `reads_back_a_wait_on_work` |
| 326 | `NamedWork.unread` | event of the drive's store | WaitChanged.words | 6 | `reads_back_a_wait_on_work` |
| 327 | `NamedWork.end` | event of the drive's store | WaitEnded.work_end | 6 | `reads_back_a_wait_on_work` |
| 328 | `NamedWork.answer` | event of the drive's store | QuestionAnswered.words, .waits, .by; for a retry RetryRequested.target, .stage | 6 | `reads_back_question_answered` |
| 329 | `StageHeld.stopped_by` | event of the drive's store | StopRequested.by | 1b | `reads_back_stop_requested` |

### The four points that the accepted rules add

This change builds three, and the second change the fourth.

| point | rule | built in | test that proves it |
|---|---|---|---|
| a place's drive is in the store of the host before `PlaceLaunched` | `flume-host-serves-each-drive-an-attachment-or-a-held-place-names@7b04cd192485` | change 1, tasks 5.10 and 5.11 | `a_places_drive_is_in_the_hosts_store_before_its_launch`, `flume_host_opens_the_drive_of_each_registered_place` |
| what names a start's processes is committed before the terminal starts the program | `flume-holds-each-start-by-its-secret-and-the-hosts-scope@a3cece11dc00` | change 1b, with the start | `a_starts_tracking_is_committed_before_its_program_starts` |
| a hook writes its message whether or not `flume host` answers, and `flume host` commits it at its next start | `each-command-of-flume-asks-flume-host@8e86b6dc83af` | change 1, tasks 6.7 and 6.8 | `a_hook_leaves_its_message_with_no_flume_host`, `a_message_left_while_flume_host_was_stopped_is_committed_at_its_start` |
| a status ask takes in each message that stands when it arrives | `flume-host-answers-status-from-the-status-it-keeps@a96f80c21a4f` | change 1, task 6.9 | `a_status_ask_takes_in_each_message_that_stands` |

The facts of a registration and of a start's tracking have rows at change 5. Change 1 writes a registration in full and change 1b a start's tracking, with the secret as a material, and Flume reads those facts from the document until change 5 turns the rows. Two things are the exception: from change 1 Flume reads from the store of the host which drives to open and which places are its own.

### What else each change holds

Parts of the design that are no row of the table, each with its holder:

| part | holder |
|---|---|
| `decide`, the event writer, materials, the queues, the acts, the requests of a launch, a drop, a done and a tidy over the socket | 1 |
| a queue, unfinished acts and room for registered places alone | 1 |
| each other request and change in `decide`, each other command's request over the socket, the room queue, a start's tracking in the store of the host | 1b |
| `Engine::update`, its loop, the lock of each place's settle and `room.lock` go | 1b |
| folder messages, and what a status ask waits for | 1 |
| every hold of work goes: the command, the options, the move, the state, the facts, the help and the pages | 1 |
| a launch goes on from the branch of its own unit or from a named head, and a kept branch of an ended unit moves aside | 1 |
| an old lease's agent is stopped at once, its submission is withdrawn, and its place is dropped once the merge queue ended that submission; once a place of a launch landed, its other places are dropped (`a-lease-replaced-drops-its-old-place@a47100e47519`) | 3 |
| `WorkSaved`, `save_work` and `remove_saved_work`, an offer's `saved`, and a start at the saved stage | `flume-saves-unfinished-work-and-goes-on-from-it` |
| a launch's promotion policy, its raise, and its way to the merge queue | `a-flume-launch-names-its-promotion-policy` |
| words with a finish: `FinishRequested.words` is null until then | the change that builds `a-stages-end-takes-the-policy-auto-or-manual@bab5f81d1e6c`, which has no unit that this plan knows |
| which drives to open, read from the store of the host | 1 |
| stream, priority and waits for room: written in version 10's forms, version 3's read | 2 |
| the place's folder is named by the place's id in the store, and no longer by its path | 5 |
| one launch for each id, also when it is asked again after a restart | 3 |
| the place where sluice's result goes in | 1b; its content: Sluice's design |
| what the state folder keeps beside the places: accounts, kept branches, the watch, notes, controls, repositories, the terminals' records | 5 |
| the spans of a place and of its runs, made from the events and no longer from two states | 5 |
| the spans of its waits, the same way | 6 |
| each wait on an agent, a round or an entry of the merge queue has a record, and is reported once past its limit | 6 |
| an answer names work: the options, the events, the look at each settle and timber's answer | 6 |
| each question says whether a person or an agent answers, and is made by its act | 6 |
| the document, its join and its reader go; a check refuses a build that writes one | 7 |
| `served.rs`'s stamp goes, and the capacity message reads the stores | 7 |
| the scripts under `trackers/` read `flume status --json` | 7 |
| `deliveries.json` and `intents/`, which nothing reads, go | 7 |
| the version's notes name the reset by hand: the new version starts with no state, and no code reads or converts the state of before | 7 |
| the first command that changes something starts `flume host` on a bare install | after the group: `a-command-starts-flumes-program-where-no-service-manager-does` |

## The new events

The forms are the cloud's, as the plan of its change `flumes-store-holds-every-fact-of-a-place` gives them at `4b49774741`, in its decisions 1, 2 and 4. The last two columns are Flume's. Where a published form differs from these lists, the published one stands. The first list is version 10 of the schema `flume`. The second is version 1 of a schema of its own, `flume-host-store`, since its events never leave the computer and one of its types is a path. In the published set, `flume-host` is another thing: the messages of `flume host`'s socket. "Written from" is the number of the change whose Flume first writes the event.

Every event is a closed object. Each event of the first list also holds, required:

- `place: place_id`
- `lease: lease?`, which in `WorkSaved` is never null
- `cause: cause_id`, the id of the request, act, look, folder message, move or control that it comes from
- `at: time`, when it happened

Each event of the second list holds `at: time` and `cause: cause_id`, and `place: place_id` where the list says so.

`?` marks a value that may be null. Each field is required all the same. `[x]` is a list of at most 500.

### The events of versions 6 to 9

Read on boomdrive-cloud's main at `51aff7a5f9`. The last row's events are on a bolt of its own and not on that main. In "holder", `flume-builds-its-schemas-…` is `flume-builds-its-schemas-from-the-pinned-stable-set`, which generates the Rust of each event of the pinned set, lets a store take it and writes no row for it. This change builds none of these events.

| event | what Flume does with it | holder |
|---|---|---|
| `v6.ReadingTaken` | Writes it: each reading of an account, for the drive's pages. `AccountRead` in the store of the host stays what Flume picks an account by. | `flume-records-each-accounts-reading-in-its-store` |
| `v7.LaunchOffered` | Reads it: an offer with its parameters, beside `v1.LaunchOffered`. The launch made of it is a request like any other, and its parameters are the material of `PlaceLaunched.params_file`. | `flume-takes-a-launch-offer-with-its-parameters` |
| `v8.StageStarted` | Writes and reads it. From change 2 Flume writes version 10's form in its place, whose `command` says what `runs` says, and only reads this one. | `flume-builds-its-schemas-…`, then change 2 |
| `v9.Delivery`, `v9.Handover`, `v9.Confirmation`, `v9.Known` | Writes and reads them in place of version 4's four, in a drive's store and in the store of the host. A turn that records an end holds the delivery in the newest form that Flume writes by then. | `flume-takes-weirs-one-form-of-each-delivery-record` |
| `v9.MoveSigned` | Knows it and does nothing of it: the move is done from its `v1.MoveMade`. As a message of a queue it changes nothing. | `flume-builds-its-schemas-…` |
| `v9.LaunchOffered` | Reads it: the offer of version 7 with `saved`, the saved commit to go on from, which may be null or left out. | change 3 reads it; its `saved` is read by `flume-saves-unfinished-work-and-goes-on-from-it` |
| `v9.PlaceLaunched`, `v9.PlaceEnded` | Never writes them. Version 10's forms hold all that they hold: `launch` in both, `stream` and `priority`, and the end's `head`, with its `reason` in `words`. The tables read them where a store holds one. | `flume-builds-its-schemas-…` |
| `v9.MergeRequested`, `v9.MergeCancelRequested`, `v9.MergeStatusChanged` | Reads the two requests, and writes the status. | `flume-submits-a-bolt-on-its-callers-ask-and-takes-it-back` |
| planned: `v9.AmendmentKept`, `v9.AmendmentReceived` | Writes and reads them. | the cloud's `bolt/the-cloud-carries-each-amendment-to-the-host` defines them; `flume-keeps-each-amendment-and-gives-it-to-each-agent-of-the-work` |

### Older forms

Flume writes the newest form of an event alone, never two forms of one event at a time. The tables read each older form that a store holds, and give a field that the older form lacks as unknown. A drive's log is never rewritten, so its older events stay.

| version 10's event | older forms that the tables read | newest form written from | written until then |
|---|---|---|---|
| `PlaceLaunched` | `v1`, `v3`, `v9` | change 2 | `v3.PlaceLaunched` |
| `PlaceEnded` | `v1`, `v9` | change 1 | `v1.PlaceEnded` |
| `StageStarted` | `v1`, `v8` | change 2 | `v8.StageStarted` |
| `StageEnded` | `v1`, `v2` | change 2 | `v1.StageEnded`, and `v2.StageEnded` for a failed run |
| `PlacePriorityChanged` | `v3` | change 2 | `v3.PlacePriorityChanged` |
| `RoomWaitBegan`, `RoomWaitEnded` | `v3` | change 2 | version 3's |
| `QuestionAsked` | `v1` | change 6 | `v1.QuestionAsked` |
| `QuestionAnswered` | `v1` | change 6 | `v1.QuestionAnswered` |

The last column is only for the group's branch. Main gets the group whole, so a Flume on a host writes version 10's form of each. The events of versions 1 and 5 that version 10 does not replace, such as `v1.MoveAnswered` and `v5.LaunchDeclined`, are the newest forms of their names and stay.

### Version 10 of Flume's store

| event | fields | written from | skippable | what a reader gets wrong that passes over it |
|---|---|---|---|---|
| `ActStarted` | `act: act_id`, `kind: act_kind`, `stage: stage?`, `run_id: run_id?`, `limit_seconds: int` | 1 | no | It takes the act as not begun, and starts it a second time. |
| `ActEnded` | `act: act_id`, `result: act_result`, `words: text?` | 1 | no | It holds the act open for ever, and looks at the outside again at each start. |
| `ReadinessStepFinished` | `act: act_id`, `step: name`, `passed: bool`, `output_file: file?` | 1 | no | It shows a place whose setup failed as ready, and starts a stage in it. |
| `PlaceCreated` | `act: act_id`, `revision: revision` | 1 | no | It shows the place as still being made, and refuses each request of it. |
| `RetryRequested` | `target: retry_target`, `stage: stage?`, `words: text?`, `waits: [work]`, `forced: bool` | 1b | no | It cannot say why an agent was ended and a fresh run began. |
| `StopRequested` | `run_id: run_id?`, `by: address?`, `forced: bool` | 1b | no | It reads the agent's end as a loss, and reports the stage lost. |
| `FinishRequested` | `run_id: run_id`, `words: text?`, `forced: bool` | 1b | no | It reads the conversation's end as a loss, and does not move the place on. |
| `MoveClaimed` | `made: move_id`, `taken: bool` | 1 | no | It does a member's move a second time. |
| `MoveTaken` | `made: move_id` | 1 | no | It answers a move that changed the place as not done. |
| `PlaceEnded` | `launch: launch_id?`, `outcome: ended`, `commit: revision?`, `head: revision?`, `words: text?` | 1 | no | It shows finished work as live, and starts more of it. |
| `PlaceRemoved` | `act: act_id` | 1 | no | It shows a worktree that is gone, and removes it again. |
| `PlaceTidied` | none of its own | 1 | no | It keeps the place in the list of what stands on a host. |
| `PlaceLaunched` | `launch: launch_id?`, `planned_work: planned_work?`, `intent: intent?`, `name: name`, `kind: name`, `repository: repository?`, `branch: place_branch`, `base: branch`, `base_revision: revision`, `base_source: base_source`, `declared_by: declared_by`, `kind_source: kind_source`, `kind_file: file`, `template_file: file?`, `settings_file: file`, `params_file: file?`, `variables: [name]`, `stages: [stage]`, `lands: bool`, `binding: binding`, `brief: text?`, `mark: name?`, `recipients: [address]`, `recipients_source: recipients_source`, `role: address?`, `stream: name`, `stream_source: stream_source`, `stream_selector: selector?`, `stream_control: control_id?`, `priority: priority`, `priority_source: priority_source`, `priority_control: control_id?`, `promotion_policy: promotion_policy`, `stall_after_seconds: int`, `fix_kind: name?`, `fix_of: fix_ref?`, `notes_of: notes_ref?`, `claims_origin: name?`, `follows_takes: bool`, `token: token` | 2 | no | It does not know the place at all, and refuses each later event of it. |
| `PlacePriorityChanged` | `priority: priority`, `source: priority_source`, `control: control_id?` | 2 | no | It orders the queue by an old priority. |
| `PromotionPolicyRaised` | `by: address?` | 4 | no | It merges work that a caller asked to approve first. |
| `PlaceStreamChanged` | `stream: name`, `source: stream_source`, `selector: selector?`, `control: control_id?` | 2 | no | It counts the place's next agent against the wrong stream. |
| `BaseRevisionChanged` | `revision: revision`, `source: base_source` | 2 | no | It counts a stage's commits from the wrong commit. |
| `CheckoutAdded` | `checkout: int`, `address: repository?`, `base: branch`, `binding: binding`, `revision: revision`, `source: base_source` | 2 | no | It shows a standing role's place without one of its repositories. |
| `CheckoutMoved` | `checkout: int`, `revision: revision`, `source: base_source` | 2 | no | It shows an old revision for a repository that the role reads. |
| `CheckoutMoveFailed` | `checkout: int`, `tip: revision?`, `words: text` | 2 | yes | It does not say why a checkout is behind. Nothing is decided from it. |
| `StageEntered` | `stage: stage`, `entry: int`, `made_count: int` | 2 | no | It gives a stage's second entry the runs of its first. |
| `SessionAdded` | `stage: stage`, `entry: int`, `session: int`, `declaration_file: file` | 2 | no | It misses one of the agents that a stage's entry runs. |
| `TransitionApplied` | `transition: transition_id`, `regions: [region_state]`, `counters: [counter]`, `set_aside: [set_aside]` | 2 | no | It holds the statechart in an old state, and offers a decision that no longer stands. |
| `DecisionAnswered` | `answer_id: name`, `region: name`, `answer: name`, `waits: [work]`, `by: address` | 2 | no | It asks a person again for a decision that they made. |
| `WorkSentBack` | `stage: stage?`, `source: sent_back_source`, `count: int`, `words: text?` | 2 | no | It counts too few rounds of fixes, and goes past the limit. |
| `RoomWaitBegan` | `stage: stage`, `words: text`, `carry: carry?` | 2 | no | It shows a stage that waits for room as one that does nothing, and drops the conversation that it carries. |
| `RoomWaitEnded` | `stage: stage` | 2 | no | It keeps the stage in the line for room, and gives it room twice. |
| `WaitBegan` | `wait: wait_id`, `on: wait_on`, `work: work?`, `question: question_id?`, `stage: stage?`, `run_id: run_id?`, `move: move?`, `since_at: time`, `words: text?`, `tasks: [own_task]`, `entries: [entry]`, `contest: contest?`, `round_from: int?`, `origin: name?` | 4 | no | It shows a place that waits as one that does nothing, and cannot say on what it waits. |
| `WaitChanged` | `wait: wait_id`, `words: text?`, `waiting: int?`, `entries: [entry]` | 6 | no | It names the wrong work as what the place waits on. |
| `WaitEnded` | `wait: wait_id`, `work_end: work_end?`, `taken: int?` | 4 | no | It shows a wait that is over, and does not move the place on. |
| `StageRefused` | `stage: stage`, `part: name?`, `setting: name?`, `words: text` | 2 | no | It tries a start again and again that cannot begin. |
| `StageStarted` | `run_id: run_id`, `stage: stage`, `run: count`, `command: bool`, `program: name`, `settings_from: [setting_source]`, `start_file: file`, `pool: name?`, `account: name?`, `account_source: account_source?`, `start_head: revision`, `made_count: int`, `counted: counted?`, `boom_entry: int?`, `words: text?`, `group: group?`, `may_name: [address]`, `conversation: conversation?`, `session_name: name?`, `session_source: session_source`, `label: name?`, `label_source: label_source?`, `stream: name`, `own_settings: own_settings` | 2 | no | It does not know the run, and starts a second agent for the stage. |
| `AgentOpened` | `act: act_id`, `run_id: run_id`, `resume: int` | 2 | no | It shows a start whose agent never opened. |
| `PromptSent` | `run_id: run_id`, `resume: int`, `attempt: int`, `prompt_file: file`, `carried: bool` | 2 | no | It sends the prompt again. |
| `PromptReceived` | `run_id: run_id`, `resume: int` | 2 | no | It reads the agent as one that never began. |
| `AgentStarted` | `run_id: run_id`, `resume: int` | 2 | no | It ends the stage as never begun. |
| `AgentHeadMoved` | `run_id: run_id`, `head: revision` | 2 | yes | It shows an old time for the agent's last commit. The next one puts it right. |
| `AgentDialogOpened` | `run_id: run_id`, `dialog_file: file` | 2 | no | It does not say that the agent waits in a dialog. |
| `AgentDialogClosed` | `run_id: run_id` | 2 | no | It says that the agent still waits in a dialog. |
| `StageLimitPassed` | `run_id: run_id`, `limit_seconds: int` | 2 | yes | It does not mark a long run as long. Nothing is ended for it. |
| `WorkSaved` | `head: revision`, `stage: stage` | `flume-saves-unfinished-work-and-goes-on-from-it` | no | It offers an older commit to go on from. |
| `StageStuck` | `run_id: run_id`, `quiet_since_at: time`, `words: text?` | 2 | no | It shows a stage that needs its caller as one that works. |
| `StageRecovered` | `run_id: run_id` | 2 | no | It shows a stage that works again as stuck. |
| `StageStopped` | `run_id: run_id` | 2 | no | It shows a stopped stage as one that works. |
| `StageEnded` | `run_id: run_id`, `stage: stage`, `end: count`, `outcome: outcome`, `head: revision?`, `report_file: file?`, `words: text?`, `needs: needs?`, `addressee: address?`, `last_words_file: file?`, `commits: [revision]`, `made_file: file?`, `group: group?`, `exit_code: int?`, `output_file: file?`, `settings_missing: settings_difference?`, `answers: int`, `no_round_on: name?` | 2 | no | It shows a finished run as working, and never starts the next stage. |
| `StartSettingsDiffered` | `run_id: run_id`, `difference: settings_difference` | 2 | no | It retries a start for ever that begins without its settings. |
| `ConversationCarryFailed` | `run_id: run_id`, `words: text` | 2 | no | It carries a conversation again that cannot be carried. |
| `AccountChanged` | `on: account_on`, `stage: stage?`, `pool: name`, `from: name`, `to: name`, `why: account_why`, `carried: bool`, `window: name?`, `until_at: time?` | 2 | yes | It does not say why an agent runs under another account. The start names the account. |
| `SessionKeptOpen` | `run_id: run_id`, `until_at: time` | 2 | no | It refuses an answer that the open agent can take. |
| `SessionIdled` | `run_id: run_id` | 2 | no | It counts the time to hibernate from the wrong moment. |
| `SessionClosed` | `run_id: run_id`, `by: closed_by` | 2 | no | It sends an answer to an agent that is gone. |
| `StageHibernated` | `run_id: run_id`, `why: hibernated_by` | 2 | no | It shows a kept conversation as lost. |
| `StageResumed` | `run_id: run_id`, `resume: int`, `by: resumed_by` | 2 | no | It shows a conversation that works as one that sleeps, and resumes it twice. |
| `MessageSent` | `message: message_id`, `run_id: run_id`, `resume: int`, `words: text`, `by: address?` | 2 | no | It cannot say what the agent was told. |
| `MessageReceived` | `message: message_id` | 2 | no | It sends the message again. |
| `AnswerReceived` | `question: question_id`, `run_id: run_id`, `act: answer_act`, `key: end_key?`, `words: text`, `waits: [work]`, `by: address?`, `sent_at: time?`, `counted: counted` | 2 | no | It holds the stage as waiting on an answer that the agent has. |
| `SubmissionRequested` | none of its own | 4 | no | It never hands the work to the merge queue. |
| `SubmissionQueued` | `act: act_id`, `submission: int`, `entry: entry_id?`, `request: name?`, `previous_entry: entry_id?` | 4 | no | It submits the same work again. |
| `SubmissionBlocked` | `words: text` | 4 | no | It does not say why finished work is not in the queue. |
| `LandingRefused` | `of: landing_of`, `words: text` | 4 | no | It waits on a queue that waits on a person. |
| `SubmissionEnded` | `submission: int`, `outcome: verdict`, `onto: revision?`, `commit: revision?`, `words: text?`, `files_file: file?`, `entries: [entry]`, `place_removed: bool`, `branch_removed: bool` | 4 | no | It shows landed work as still in the queue. |
| `TakeRequested` | `take: int` | 4 | no | It takes the base in twice. |
| `TakeQueued` | `act: act_id`, `take: int`, `entry: entry_id?`, `request: name?`, `previous_entry: entry_id?`, `revision: revision?` | 4 | no | It asks the queue for the same take again. |
| `TakeEnded` | `take: int`, `outcome: verdict`, `onto: revision?`, `commit: revision?`, `words: text?`, `files_file: file?`, `entries: [entry]` | 4 | no | It submits a branch whose base it did not take in. |
| `ForecastChanged` | `head: revision`, `onto: revision`, `result: forecast`, `files_file: file?`, `entries: [entry]`, `words: text?` | 4 | no | It launches no fix for a conflict that comes. |
| `FixLaunched` | `fix: int`, `name: name`, `fix_place: place_id`, `fix_cause: fix_cause`, `onto: revision?` | 4 | no | It launches a second fix for one conflict. |
| `FixEnded` | `fix: int`, `outcome: fix_outcome`, `commit: revision?`, `words: text?` | 4 | no | It waits for ever on a fix that ended, and launches no other. |
| `WaitLimitPassed` | `wait: wait_id` | 6 | no | It reports one long wait again and again. |
| `RoleWakeFailed` | `role: address`, `words: text` | 6 | yes | It does not say why a role was not started. The delivery still waits for the role. |
| `RoleWoken` | `role: address` | 6 | yes | It shows a failed wake that a later wake put right. |
| `QuestionAsked` | `id: question_id`, `question: question_key`, `stage: stage?`, `words: text?`, `answered_by: answered_by`, `addressee: address?`, `moves: [move]` | 6 | no | It does not show that anybody must act. |
| `QuestionAnswered` | `question: question_id`, `words: text`, `waits: [work]`, `by: address?` | 6 | no | It shows a question that was answered as open, and asks again. |
| `WaitStalled` | `wait: wait_id`, `question: question_id?`, `answerer: address?`, `answerer_words: text?` | 6 | no | It reports one stalled move again and again. |

### Version 1 of the store of the host

`AccountRead` holds only what a session that Flume started reported. The host's own reading of an account is a file that Flume reads and never writes to a store. `RepositoriesChanged` with an empty list says that the drive has none any more. Flume takes no points and no pace today, so no event holds a charge; the work that builds them adds its event to this schema.

| event | fields | written from | skippable | what a reader gets wrong that passes over it |
|---|---|---|---|---|
| `PlaceRegistered` | `place: place_id`, `drive: name`, `path: host_path`, `repository_path: host_path`, `location_path: host_path` | 1 | no | No command on this computer finds the place, and after a restart the store of its drive may stay closed. |
| `PlaceUnregistered` | `place: place_id` | 1 | no | It lists a folder that is gone. |
| `CheckoutRegistered` | `place: place_id`, `checkout: int`, `repository_path: host_path`, `folder_path: host_path` | 5 | no | A tidy leaves the folder behind. |
| `CluesShown` | `place: place_id`, `clues: words` | 5 | yes | It shows the same line once more. |
| `TerminalUsed` | `place: place_id`, `terminal: name` | 5 | no | A tidy leaves a tab open. |
| `AgentRegistered` | `place: place_id`, `run_id: run_id`, `resume: int`, `secret_file: file`, `terminal: name`, `printed_file: file?` | 5 | no | It refuses the agent's own words, since it cannot check the secret. |
| `AgentRecordFound` | `place: place_id`, `run_id: run_id`, `resume: int`, `record_path: host_path` | 5 | no | It cannot read whether the agent received its prompt. |
| `SessionNamed` | `place: place_id`, `run_id: run_id`, `resume: int` | 5 | yes | It names the session once more. |
| `ProcessTrackingStarted` | `place: place_id`, `run_id: run_id`, `resume: int`, `secret_file: file`, `scope: name?`, `unscoped_words: words?` | 1b | no | Processes of the agent run on after it ended. |
| `ProcessTrackingEnded` | `place: place_id`, `run_id: run_id`, `resume: int` | 1b | no | It looks for processes that are gone. |
| `AgentRead` | `place: place_id`, `run_id: run_id`, `resume: int`, `exited: exit?`, `quiet_since_at: time?`, `asking_since_at: time?`, `waiting_since_at: time?`, `unread_since_at: time?`, `own_work_since_at: time?`, `unanswered_since_at: time?`, `outlives_since_at: time?`, `ended_quiet_at: time?` | 5 | no | After a restart it counts an agent's quiet time from nothing. |
| `StageOrdered` | `place: place_id`, `stage: stage`, `order: int` | 5 | no | It starts what came last before what came first. |
| `ConversationProcessesRead` | `place: place_id`, `stage: stage`, `processes: [process]`, `unread_words: words?`, `left: process?` | 5 | no | It carries a conversation that a person still uses. |
| `ScreenRead` | `place: place_id`, `run_id: run_id`, `screen_file: file` | 5 | yes | Status cannot show the last screen of an agent that never began. |
| `AgentLeft` | `place: place_id`, `run_id: run_id`, `process: process` | 5 | no | It leaves an agent alone in its pane, which nobody ends. |
| `SubmissionUnread` | `place: place_id`, `of: landing_of`, `words: words` | 5 | yes | It does not say that the queue did not answer. The next settle asks again. |
| `EntryPassedOver` | `place: place_id`, `entry: entry_id`, `words: words` | 5 | yes | It reads an entry again that is not the place's. |
| `AccountRead` | `pool: name`, `account: name`, `program: name`, `session: name?`, `windows: [usage_window]` | 5 | no | It picks an account by an old reading. |
| `AccountSpent` | `pool: name`, `account: name`, `until_at: time`, `words: words?`, `window: name?`, `reset_read: bool`, `again: bool` | 5 | no | It starts an agent on an account that has no room. |
| `BranchKept` | `repository_path: host_path`, `branch: branch`, `kind: kind`, `name: name`, `head: revision` | 5 | no | A new launch of the name makes a second branch beside the kept one. |
| `BranchReleased` | `repository_path: host_path`, `branch: branch` | 5 | no | It takes up a branch that is gone. |
| `WatchStarted` | `limit_seconds: int`, `by: process?` | 5 | no | It says that nobody watches the host. |
| `WatchFinished` | none of its own | 5 | no | It waits out the limit of a watch that ended. |
| `StreamPaused` | `drive: name`, `stream: name`, `control: control_id` | 5 | no | It starts agents on a paused stream. |
| `StreamDrained` | `drive: name`, `stream: name`, `control: control_id` | 5 | no | It starts agents on a stream that is to run empty. |
| `StreamResumed` | `drive: name`, `stream: name`, `control: control_id` | 5 | no | It starts nothing on a stream that was let go. |
| `OriginAdded` | `drive: name`, `profile: name`, `origin: name`, `address: repository?`, `repository_path: host_path`, `path: host_path`, `kind: kind`, `source: name`, `declaration_file: file?`, `launched_name: name`, `stem: name`, `base: branch`, `priority: priority`, `recipients: [address]`, `intent: name?` | 5 | no | A person's notes on the work launch nothing. |
| `NotesRead` | `drive: name`, `profile: name`, `position: int?`, `unread_words: words?` | 5 | no | It reads notes again that it acted on. |
| `NotesLaunchOwed` | `drive: name`, `entry: int`, `origin: name`, `name: name`, `person: address`, `notes_file: file` | 5 | no | A person's notes are lost at a restart. |
| `NotesLaunchEnded` | `drive: name`, `entry: int`, `name: name`, `refused_words: words?` | 5 | no | It launches the same notes again. |
| `RepositoriesChanged` | `drive: name`, `repositories: [repository]` | 5 | no | It offers a drive's work no repository. |
| `TerminalRecordChanged` | `terminal: name`, `key: name`, `record_file: file` | 5 | no | A tidy leaves tabs and panes that Flume made. |
| `TerminalRecordRemoved` | `terminal: name`, `key: name` | 5 | no | It closes a tab that is gone. |

### The spans of a trace

An event is for what Flume decides from, and only the telemetry reads a span. So neither store holds one, and the telemetry makes each again from the event that began what it traces:

| the span of | begun by | the id that it is made from |
|---|---|---|
| a place | `PlaceLaunched` | `place` |
| a run | `StageStarted` | `run_id` |
| a wait | `WaitBegan` | `wait` |
| a wait for room | `RoomWaitBegan` | `place`, `stage` and `cause` |

The span's id is the first 16 hexadecimal digits of the SHA-256 of that event's name and those values, so one event always gives the same id. Where the digits are all zeros, which no span's id may be, the last is 1. The span starts at the event's `at`, and a resume of a run starts no new one. What a wait's span says, its stage, its move and whether it stalled, comes from the wait's own events.

After a restart the telemetry goes on with the same ids, so no trace has a gap. The test `a_run_over_a_restart_is_one_span`, in the telemetry's module, restarts Flume in the middle of a run and reads one span for the run, from its first start. Change 5 adds it.

An id that a place's document holds is not carried over: a span that is open at the switch ends there.

### What version 10 still needs

Rows 335 to 337 read a field that the list above does not have: `WaitBegan.branch_hold`, optional, an object of `branch: branch`, `check: name` and `file: text`, the file's path in its repository. It says which branch the merge queue holds, and on which check and file, for a wait `on` `merge_queue`. Change 6 is the first to write it.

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
| `bool` | true or false | both |
| `branch` | string, 1 to 300, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `carry` | object: `run_id: run_id`, `resume: int`, `cause: carry_cause`, `carried: bool`, `words: text?`, `resumed_by: resumed_by?` | drive |
| `carry_cause` | one of `spent`, `lost`, `hibernated` | drive |
| `cause_id` | string, 1 to 64, `^[A-Za-z0-9_-]+$` | both |
| `closed_by` | one of `time`, `stopped`, `agent_ended`, `account_spent`, `hibernated` | drive |
| `contest` | object: `cause: fix_cause`, `queue: branch`, `onto: revision?`, `files_file: file?` | drive |
| `control_id` | string, 1 to 64, `^[A-Za-z0-9_-]+$` | both |
| `conversation` | object: `run: count`, `cause: carry_cause`, `carried: bool`, `words: text?` | drive |
| `count` | integer, 1 to 9007199254740991 | drive |
| `counted` | object: `run: count`, `at: time`, `head: revision`, `made_count: int`, `boom_entry: int?` | drive |
| `counter` | object: `name: name`, `value: int` | drive |
| `declared_by` | one of `launch`, `repository`, `flume`, `host` | drive |
| `end_key` | string, 1 to 400, `^[^/\r\n][^\r\n]*$` | drive |
| `ended` | one of `landed`, `dropped`, `done`, `refused` | drive |
| `entry` | object: `id: entry_id`, `branch: branch?` | drive |
| `entry_id` | string, 1 to 64, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `exit` | object: `code: int?`, `signal: int?`, `gone: bool`, `at: time` | computer |
| `file` | string, `^[0-9a-f]{64}$` | both |
| `fix_cause` | object: `kind: fix_cause_kind`, `head: revision?`, `onto: revision?`, `entry: entry_id?` | drive |
| `fix_cause_kind` | one of `forecast`, `submission_failed`, `submission_conflicted`, `take_conflicted`, `take_failed` | drive |
| `fix_outcome` | one of `landed`, `dropped`, `refused` | drive |
| `fix_ref` | object: `place: place_id`, `fix: int`, `cause: fix_cause` | drive |
| `forecast` | one of `clear`, `conflict` | drive |
| `group` | object: `index: int`, `number: name?`, `tasks: int` | drive |
| `hibernated_by` | one of `idle`, `caller`, `kept_open`, `round` | drive |
| `host_path` | string, 1 to 4096, `^/` | computer |
| `int` | integer, 0 to 9007199254740991 | both |
| `intent` | object: `name: name`, `digest: file` | drive |
| `kind` | string, 1 to 300, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `kind_source` | object: `identity: kind`, `source: name`, `revision: revision?`, `hash: file?` | drive |
| `label_source` | one of `host_repository_kind`, `host_kind`, `host_repository`, `kind` | drive |
| `landing_of` | one of `submission`, `take` | both |
| `launch_id` | string, 1 to 64, `^[A-Za-z0-9_-]+$` | drive |
| `lease` | object: `launch: launch_id`, `number: count` | drive |
| `message_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | drive |
| `move` | one of `answer`, `retry`, `drop` | both |
| `move_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | drive |
| `name` | string, 1 to 200, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `needs` | one of `needs_answer`, `found_work` | drive |
| `notes_ref` | object: `place: place_id`, `origin: name`, `entry: int`, `notes: int`, `stem: name` | drive |
| `outcome` | one of `delivered`, `ended-short`, `finished`, `lost`, `never-begun`, `failed` | drive |
| `own_settings` | one of `none`, `passed`, `refused` | drive |
| `own_task` | object: `id: name`, `since_at: time?` | drive |
| `place_branch` | string, 0 to 300, `^([^/\r\n][^\r\n]*)?$` | drive |
| `planned_work` | object: `type: planned_work_type`, `id: planned_work_id` | drive |
| `planned_work_id` | string, `^[0-9a-f]{32}$` | drive |
| `planned_work_type` | one of `unit`, `bolt` | drive |
| `place_id` | string, `^[0-9a-f]{32}$` | both |
| `priority` | integer, -9007199254740991 to 9007199254740991 | both |
| `priority_source` | one of `launch`, `offer`, `origin`, `role`, `caller`, `control` | drive |
| `process` | object: `pid: int`, `started_at: time` | computer |
| `promotion_policy` | one of `auto`, `manual` | drive |
| `question_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | drive |
| `question_key` | string, 1 to 400, `^[^/\r\n][^\r\n]*$` | drive |
| `recipients_from` | one of `launch`, `environment`, `session`, `answerer`, `standing`, `base_place`, `role_run` | drive |
| `recipients_source` | object: `from: recipients_from`, `agent: name?`, `source: name?` | drive |
| `region_state` | object: `region: name`, `state: name`, `entered_at: time` | drive |
| `repository` | string, 1 to 200, `^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$` | both |
| `resumed_by` | one of `caller`, `message`, `answer`, `delivery`, `round` | drive |
| `retry_target` | one of `current`, `stage`, `submission` | drive |
| `revision` | string, `^([0-9a-f]{40}\|[0-9a-f]{64})$` | both |
| `run_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | both |
| `selector` | object: `repository: name?`, `kind: kind?` | drive |
| `sent_back_source` | one of `submission`, `found_work`, `decision` | drive |
| `session_source` | one of `launch`, `stream_stage`, `stream_kind`, `stream`, `stream_name`, `own`, `role` | drive |
| `set_aside` | object: `region: name`, `inner: name`, `state: name` | drive |
| `setting_source` | object: `setting: name`, `source: name` | drive |
| `settings_difference` | object: `missing: [name]`, `different: [name]`, `program: bool`, `session: bool`, `process: bool`, `mode: name?` | drive |
| `soak_time` | string, 2 to 20, `^[1-9][0-9]*[smhdw]$` | drive |
| `stage` | string, 1 to 300, `^[^/\r\n][^\r\n]*$`; in the store of the host `^[^\r\n]+$` | both |
| `stream_source` | one of `launch`, `intent`, `host_repository_kind`, `host_repository`, `host_kind`, `drive`, `default`, `move` | drive |
| `text` | object: `words: words`, `file: file?` | drive |
| `time` | RFC 3339 date-time (`format: date-time`) | both |
| `token` | string, 1 to 64, `^[^/\r\n][^\r\n]*$` | drive |
| `transition_id` | string, 1 to 200, `^[^/\r\n][^\r\n]*$` | drive |
| `usage_window` | object: `name: name`, `used_percent: int`, `resets_at: time?` | computer |
| `verdict` | one of `landed`, `failed`, `conflict`, `withdrawn`, `refused` | drive |
| `wait_id` | string, `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | drive |
| `wait_on` | one of `person`, `agent`, `work`, `merge_queue`, `round`, `stop` | drive |
| `words` | string, 0 to 8000 | both |
| `work` | object: `place: place_id?`, `repository: repository?`, `name: name`, `channel: name?`, `installation: name?`, `soak_time: soak_time?` | drive |
| `work_end` | object: `result: work_result`, `commit: revision?`, `version: name?` | drive |
| `work_result` | one of `merged`, `runs`, `dropped`, `sent_back`, `circle`, `replaced` | drive |

`x?` is `x` or null. "Drive" is version 10 of `flume`, "computer" is `flume-host-store`. What the forms do not say:

- `file` is a material's fingerprint. A material that an event of no place names is in `materials/` of the state folder, and goes once no event that stands names it.
- `text` holds cleaned words, and `file` where the whole text differs. `words` alone is cleaned too.
- `token` is the random part of the place's delivery keys. It opens nothing.
- `group`: the title and the tasks are in the start's file. `own_task`: its description is in the start's folder. `kind_source`: the names of its files are in the kind's file.

### Fields that decisions 16 and 17 read

| fact | where it is |
|---|---|
| the unit of a launch | `planned_work` of `v9.LaunchOffered` and of `v10.PlaceLaunched` |
| the unit, the launch and the lease's number of a kept branch | the `lease` of `BranchKept`, which holds the launch and its number; the unit is in the `PlaceLaunched` of that place |
| the promotion policy of a place's landing | `promotion_policy` of `v10.PlaceLaunched`, and `PromotionPolicyRaised` for a raise |
| a wait that ended since it closed a circle | `circle` of `work_result` |

## How Flume works while some facts have moved

One table in the code, `HOMES` in `crates/flume-seams/src/homes.rs`, has a row for each of the 317 facts of today and for each new one, with its home. It stands beside the document, below flume-core, since each store profile and its fake strip the document at a write. Today's strip and fill of the document both read it. The document repeats four moved facts, the place's id, a run's number and the stage and the number that an end names: by them a read finds the store's rows. So each fact is read from one home, the one that its row names, and none is left without one.

`decide` names every change by its event from the first day, also where no store takes the event yet. One fold applies each event to the state. The turn then does two things:

- It writes to a store each event that Flume writes by then, as the lists' column "written from" says.
- After the stores took them, it writes into the document the facts of the new state whose row still names the document.

An event can hold a field whose fact another change moves later, such as `PlaceLaunched.intent`. The field is filled from the event's first day. Flume reads the fact from the document until its row turns, and from the event after that. `WaitBegan` is written for a fix that waits on other work from change 4, for a wait on an agent, a round or an entry of the merge queue, on a person, on the person who stopped the place, and on work that an answer names, from change 6.

So a later change does three things for a group of facts: it turns the rows of `HOMES`, adds the tables' columns with their tests, and lists the events as written. It changes no check in `decide`.

| after change | in stores | Flume's readers |
|---|---|---|
| 1 | a place's life, the acts that `decide` begins, a member's moves; the 15 facts of today; each place's registration | read the state through the join, as today |
| 1b | and each act and request, the setup's steps, each start's tracking | the same |
| 2 | and the launch, runs, statecharts, waits for room | the same |
| 3 | and the launch's id; a launch asked again is found by it in the store | the same |
| 4 | and submissions, takes, forecasts, fixes | the same |
| 5, at any time after 1 | and what only this computer needs | the terminals, accounts and the watch read the store of the host |
| 6 | and each other wait, stalls, whom a question is for | the questions come from acts |
| 7 | all; the document is empty and goes | each reader reads the stores |

After each change the whole gate and the slow walkthroughs pass on that mix. Main gets no half, so no host meets a document of an earlier step.

At the switch the new version starts with no state (`an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc`): no document, and an empty store of the host. No code converts the state of before. A drive's store is not empty, since its log comes back from the cloud, and it holds older events and places that this host launched before. The tables read those events. This host registers none of those places, so it acts for none of them.

Before the switch, boomdrive-planner reads what is held then, and which places are open. This plan has no code for either.

## Claims

The 37 rules that hold with no file for each place. "Stands" means that today's code does it and this group keeps it.

| rule | what it asks here | change |
|---|---|---|
| `each-place-is-a-state-machine-built-from-its-events@e63886092771` | The state is what the events give; each request and each act's end is an event. | 1 to 7 |
| `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131` | One function decides, and makes no call that waits. | 1, 1b |
| `weir-resident-gives-each-tool-its-queues-and-runs-its-acts@3b29720a7352` | The queue commits, runs the acts and hands back what has no end. | 1 |
| `flumes-held-state@7e58861f4207` | The narrative of all of this. | 1 to 7 |
| `flume-keeps-its-held-state-on-its-host-outside-every-repository@a45c99134ab0` | No document of a place's state outside the stores. Departed from until change 7, as below. | 7 |
| `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@a2c50bd779be` | A material or a folder message that does not read stays and is named. | 1 |
| `a-place-is-named-in-flumes-store-by-its-trace@26933cefca55` | `place` is the launch's trace. | stands |
| `a-places-launch-and-end-are-facts-of-flumes-store-alone@067f30522e82` | `PlaceLaunched` before the worktree is made, `PlaceEnded` before the agent is ended. | 1 |
| `a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone@83e611dcdf8f` | `StageStarted` before the agent opens; a start that never opened keeps its run; a resume starts none. | 1b, 2 |
| `flumes-store-keeps-each-place-after-its-document-goes@4459d43ef162` | No event takes a place out of the tables. | 1 |
| `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it@a63e78f8c9fe` | Materials are written once, before the event; no drive event holds a path. | 1, 5 |
| `each-command-of-flume-asks-flume-host@8e86b6dc83af` | Requests over the socket, and the folder messages. | 1, 1b |
| `flume-host-serves-each-drive-an-attachment-or-a-held-place-names@7b04cd192485` | The drive is registered first, and `flume host` learns its drives from the registrations. | 1 |
| `flume-holds-each-start-by-its-secret-and-the-hosts-scope@a3cece11dc00` | `ProcessTrackingStarted` is committed first, with the secret's fingerprint. | 1b, 5 |
| `flume-host-answers-status-from-the-status-it-keeps@a96f80c21a4f` | What an ask waits for. | 1 |
| `a-read-holds-each-change-before-its-ask-and-waits-for-no-pass@b7c3cb7bd2aa` | A status ask waits for no act and no settle. | 1 |
| `flume-host-serves-status-and-its-subscription-on-its-socket@04e313cc0cc9` | The same document on the socket. | stands |
| `flumes-status@7fca4404ffa3` | The narrative of status. Its fields only grow. | stands |
| `an-ends-delivery-is-committed-with-the-write-that-records-the-end@4e22df5ac44f` | The delivery's event is in the turn that records the end. | 1, 1b |
| `flume-confirms-an-outcome-only-once-it-acted-on-it@59c5192e79ee` | A result is confirmed once its turn is written. | 1b, 4 |
| `a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it@93589b125cf8` | `decide` gives both events from the state that it leaves; `PlaceEnded` ends each open wait. | 2 |
| `a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start@f4d87cc37711` | News of a made place whose first stage never began starts it. | 1b |
| `flume-host-does-a-members-move-once-while-its-question-takes-it@0c6e7ecf40a8` | The three events of a move. | 1 |
| `flume-host-does-each-live-control-once-and-its-record-decides-the-answer@f7cf9217f4aa` | The change and the answer in one commit. | 1; a stream's marks 5 |
| `flume-host-does-each-live-control-and-each-host-answers-it@76b16f40a98e` | Which host answers stays as it is. | stands |
| `flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition@b3cb33b546ac` | `decide` calls the engine, and its answer is `TransitionApplied`. | 1b, 2 |
| `each-atom-is-bound-to-one-operation-of-one-seam@0b133284ef6c` | The engine's evidence comes from the state and the looks. | 1b, 2 |
| `a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another@9766197beb12` | `AccountSpent` in the store of the host. | 5 |
| `an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started@ec66f33458f5` | `AccountRead` holds a session's report alone. | 5 |
| `a-places-points-are-its-callers-and-bound-a-streams-first-starts@9d822be3633f` | Flume takes no points today, so nothing is written. | not built |
| `flume-keeps-each-origin-on-its-host-and-reads-the-sends-at-each-watch@91b43cde339d` | `OriginAdded` holds all that a new launch needs; the read and the owed launches are one commit. | 5 |
| `the-runner-gives-flume-host-each-drives-repositories-by-one-ask@687569fdc988` | `RepositoriesChanged` for each drive that an ask changes. | 5 |
| `flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once@49a410b496b9` | The capacity is read at each commit. | 7 |
| `a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration@e95762e7f511` | Deliveries stay as they are. | stands |
| `status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing@bfd312a476f4` | Status's read of a binding stays as it is. | stands |
| `sluice-host-alone-fetches-and-only-when-an-act-asks@5d623c27eb02` | No act here fetches in another way than today. | stands |
| `boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers@fac539f4c27a` | Binds boom alone. | none |

The rules on waits, on answers and on work that goes on:

| rule | what it asks here | change |
|---|---|---|
| `each-wait-names-whom-or-what-it-waits-on@0428f3710b9c` | No hold, and each wait names what ends it. | 1, 6 |
| `a-members-move-on-a-places-question-is-an-event-in-flumes-store@940de5c98634` | An answer names the work that comes first. | 1, 1b, 6 |
| `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes@68bfbcd361e6` | A wait on work, a base place with units and a stopped place never stall. | 1, 6 |
| `each-wait-of-a-place-on-its-caller-is-one-question@bb0370cac439` | A question asked again has a new id and a new key. | 1, 6 |
| `each-wait-on-an-agent-or-the-merge-queue-is-a-record@7563be44878d` | Each such wait has its `WaitBegan` and `WaitEnded`. | 6 |
| `a-settle-reads-only-the-places-where-something-is-pending@a367cdbfc901` | A place that waits on work is pending. | 6 |
| `status-gives-each-fact-of-each-place-with-where-it-came-from@15777fe4fa35` | Status has no field for a hold. | 1 |
| `a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@3929a8664e8f`, `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@c60a184034b2` | A base place waits on its units, and is submitted on an ask. | 1, 6 |
| `a-unit-can-wait-for-where-another-units-work-runs@c53c924d0ac1` | The form of an entry of `waits`. | 6 |
| `one-live-place-for-each-repository-kind-and-name@9fadf89634de` | Decision 17. | 1 |
| `a-launch-granted-again-starts-from-its-base@0e4bb55cafd6` | A launch goes on from its own unit's branch. The saved commit is a later piece's. | 1 |
| `a-lease-replaced-drops-its-old-place@a47100e47519` | The old place ends only once the merge queue ended its submission. | 3 |
| `a-branch-goes-only-when-its-base-holds-each-change-of-it@2840b3d22f90` | A branch that moves aside keeps every commit. | 1 |

Relied on beside them:

- `flume-host-decides-each-places-events-in-turn@c057441ea2f6`
- `each-event-of-a-place-holds-its-own-facts@3dcbbf90aa39`: no event is made by comparing two states, and none sets "whatever changed"
- `an-act-is-done-only-after-its-event-is-committed@7047238b8340`
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`
- `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`
- `every-act-of-flume-is-safe-to-repeat@ce357261788a`
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`
- `a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89`
- `a-tools-store-holds-no-repository-content@de94d3729f08`: it binds the store that syncs. The store of the host holds folders and no content either.
- `each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`
- `a-released-schema-version-only-grows@0255d45b5e20`: version 10 is new, since its `PlaceLaunched`, `PlaceEnded`, `StageStarted` and `StageEnded` require more than those of before
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@938866387e18`: Flume writes the newest form of each event alone, and its tables read each older form that a store holds
- `version-three-of-flumes-store-holds-each-places-stream-priority-and-waits@78869037805c`: it holds while Flume writes `v3.PlaceLaunched`. boomdrive-design amends it for the newest form, so change 2 departs from nothing.
- `an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc`: no code converts the state of before
- `the-service-manager-starts-each-resident@ee06cbb8fdaa`: decision 14. boomdrive-design amends `each-command-of-flume-asks-flume-host@8e86b6dc83af`, which differs from it on a bare install.
- `names-use-the-domains-terms@16a574f08fa9`: a wait begins, as the rule on waits for room says, so the other waits have `WaitBegan`
- `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: the two tables of holders
- `flumes-store-records-each-wait-for-room-and-each-priority@274456ec033e`: Flume writes these facts in version 10's forms, which also say where a priority came from and what a wait carries

The code still follows two retired rules, and the second change ends the first: `a-write-commits-its-places-events-through-flume-host-at-the-base-it-read@947941d1cd72`. The second, `a-read-document-gives-no-fact-of-flumes-store-before-its-join@8956c817c43f`, goes with the document in change 7.

Departed from:

- `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify@ec5e1ce4277d` says that no task runs the whole checks. Here the last task of each group runs the whole gate and the slow walkthroughs. The brief of this work asks for it, since the earlier try was checked once at its end and failed there. The verify stage runs the gate once more as always. Each other task has a narrow check of its own.
- `flume-keeps-its-held-state-on-its-host-outside-every-repository@a45c99134ab0` allows no document of a place's state outside the store, and `each-place-is-a-state-machine-built-from-its-events@e63886092771` and `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131` say the same. Main has that document today. It stays on the group's branch, with fewer facts after each change, until change 7 removes it. The branch reaches main only after that.

## Risks / Trade-offs

- [An answer names work by a wrong name, or a unit that never got a place] → The answer is refused at once, naming what no place of the store stands for, and the question stays open.
- [A caller still uses `flume hold` at the switch] → The command is refused as unknown. boomdrive-planner reads what is held before the switch.
- [Old writers and `decide` change one place side by side] → Both go through the place's queue, an old write on a moved version is decided again, and an act of `decide` waits for the lock of the place's settle.
- [The second change moves the rest of the 124 write sites] → They move module by module. The fence's list of files that still write in the old way gets shorter with each task and is empty at its end, and the old scenarios run after each group.
- [A host acts for a place of another computer] → Only `Records::things` and `Records::stored` name places to weir, both read the registrations, and a test runs two hosts on one drive.
- [A check gets lost on its way into `decide`] → Task 5.1 writes the table as cases against today's code first. The same cases then run against `decide`.
- [Weir's queue lands with another form] → Only `crates/flume/src/queues.rs` knows it, and the table of needs says what the form must allow.
- [A status ask waits on a message whose turn the store refuses] → Weir tries that turn again, and the asker's own limit of 60 seconds ends the wait with its words. Status then says that the store refuses.
- [The published schemas differ from these lists] → `events:schema-generated` fails on a difference, and the list or the schema is mended before a task uses it.
- [A path hides in words in a form that the pattern does not know] → The seams' types mark which fields are paths, so those never become words. The pattern is the second guard.
- [Two commits in one turn] → Only the drive's commit counts, an event of the host with no drive's part does no harm, and a test stops Flume at each step.
- [A stop between the drive's commit and the document leaves the facts that have not moved as they were] → No host runs that mix. The gate and the walkthroughs of a group stop Flume only where the tests of group 6 do.
- [More events for each start] → About 12 for a stage's run. A look at an agent writes only when what it saw changed.

## Migration Plan

1. The cloud publishes and reads the two schemas. Then the pin in `devenv.yaml` moves.
2. Weir's version with the queue is pinned.
3. This change lands on the group's branch. A review follows, then the second change, then the others.
4. The branch reaches main whole. The version that holds it starts with no state, as its notes say. How the places that are open on this computer cross is settled apart from Flume, before change 7.
5. Going back means installing the version before. It cannot read what this one wrote, so it has only the state folder that was set aside at the reset, if one was.

## The second change

`each-change-of-flume-goes-through-the-one-function` is the second change of this bolt. It starts from this section after the review of this change, and nothing here is built before. It moves the 9 facts of change 1b, and its Flume is the first to write `RetryRequested`, `StopRequested`, `FinishRequested`, `ProcessTrackingStarted` and `ProcessTrackingEnded`.

### What it decides

**Every request and every other change is decided in `decide`.** The rows of the table of requests that this change leaves, and each module of decision 10. Each call that an old writer made with a mark in the document becomes an act with its `ActStarted` and `ActEnded`.

**Room is given by one queue of the host.** Two places' queues could each count one free room and both start. So one more queue, with the key `room` in the store of the host, holds the host's order of starts. It offers room to one registered place at a time, as a look with one id. The look asks the first place in line. That place's turn writes `StageStarted` or answers that it no longer wants the room. Only then does the room queue make the next offer, on a count that it reads from the stores again. So no room is given twice, and nothing is counted in memory. A restart makes the offer again. This takes the place of `room.lock`.

**Every command asks.** Each command sends its request with an id and acts on nothing itself. The socket's `write` ask goes. `commit` stays on the socket for a person's client of deliveries, and refuses each event of a place.

**What names a start's processes comes first.** `ProcessTrackingStarted` is in the turn that decides the start, so the store of the host holds it before the drive's store takes the start.

**A first stage that nothing started.** At each news, `decide` looks for a made place whose first stage never began and does not wait. It starts that stage as the launch does (`a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start@f4d87cc37711`).

**An answer that names work.** `decide` takes the answer, the retry and the decision with their `waits`, by the rows and the refusals that this change wrote. No command gives a list yet.

**How sluice says what came of a merge.** It goes in at one place: the look `MergeResult`, which news of the merge queue starts in the queue of the place that submitted or took. `decide` answers its end with `SubmissionEnded` or `TakeEnded` and what follows. Flume confirms a result to the merge queue only once that turn is written (`flume-confirms-an-outcome-only-once-it-acted-on-it@59c5192e79ee`). What the look reads, how the news reaches Flume and how the confirmation is sent come from Sluice's design. Until then the merge queue seam and its profile read it, as today.

### Its tasks

Every request goes through the function:

- 1.1 The retry, stop, finish, priority, take and a move to a stream are decided in `decide`. `acts.rs`, `room.rs`, `take.rs` and `live_controls.rs` leave the fence's list. Check: `sluice exec <base> -- moon run core:test-files -- machine::requests::tests::callers`, the table's cases of these requests.
- 1.2 The message, answer, needs, a decision's answer, hibernate and resume are decided there. `agent_acts.rs`, `answer_takes.rs`, `open_sessions.rs`, `question_moves.rs`, `hibernate.rs` and `deliver.rs` leave the list. Check: `sluice exec <base> -- moon run core:test-files -- machine::requests::tests::agents`.
- 1.3 An answer, a retry and a decision that name work wait on it, and a circle is refused with nothing written. Check: `sluice exec <base> -- moon run core:test-files -- machine::requests::tests::waits`.
- 1.4 No case of the table is listed as not yet moved. The setup's steps, why a close failed, and the marks of a call that is open or was cut off are read from the store or worked out, and the 9 rows of change 1b in `HOMES` are turned. Check: `sluice exec <base> -- moon run core:test-files -- each_request_in_each_state_follows_the_table`.
- 1.5 A question whose words name a file keeps its whole text in a material. Check: `sluice exec <base> -- moon run core:test-files -- a_question_with_a_path_keeps_its_whole_text`.
- 1.6 Each command that this change left in the old way sends its request with an id to flume host's socket and acts on nothing itself. Check: `sluice exec <base> -- moon run flume:test-files -- a_command_asks_flume_host_and_acts_on_nothing`, one case for each command, run in the test's own process over fakes.
- 1.7 A command follows its request to its end, says at its limit what still runs, and can be cut off without harm. Check: `sluice exec <base> -- moon run flume:test-files -- a_command_says_what_still_runs`, and for the cut `a_request_goes_on_when_its_command_ends` the same way.
- 1.8 The socket has no `write` ask and takes no event of a place. Check: `sluice exec <base> -- moon run flume:test-files -- the_socket_takes_no_event_of_a_place`.
- 1.9 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

Every other change goes through the function:

- 2.1 A launch's first stage, a stage's start, the reading of an agent and a stage's end are decided in `decide`: `launch.rs`, `start.rs`, `start_record.rs`, `reading.rs`, `end.rs`, `ends.rs`, `observe.rs`, `unsettled.rs`, `uncarried.rs`, `holds.rs`, `spent.rs`, `live.rs`, `status.rs` and `held.rs` leave the fence's list. Check: `sluice exec <base> -- moon run core:test-files -- machine::runs::tests`.
- 2.2 `ProcessTrackingStarted` is committed to the store of the host before the terminal starts the program, and its end once the host answers it. Check: `sluice exec <base> -- moon run flume:test-files -- a_starts_tracking_is_committed_before_its_program_starts`.
- 2.3 News starts a made place's first stage that never began. Check: `sluice exec <base> -- moon run core:test-files -- news_starts_a_first_stage_that_never_began`.
- 2.4 A slow act of any kind, a submit among them, holds neither its own queue nor another's. Check: `sluice exec <base> -- moon run flume:test-files -- a_slow_act_holds_no_queue`, which gains the kinds that this change begins.
- 2.5 The host's room is given by one queue, and `room.lock` goes. Check: `sluice exec <base> -- moon run flume:test-files -- one_room_is_given_once`.
- 2.6 A statechart's transitions, rounds, batches and a standing role's checkouts are decided there: `chart.rs`, `round.rs`, `batch.rs`, `standing_role.rs` and `wake.rs` leave the list. Check: `sluice exec <base> -- moon run core:test-files -- machine::charts::tests`.
- 2.7 Submissions, takes, forecasts and fixes are decided there, and the merge queue's result comes in through the one look that the design names, and is confirmed only once its turn is written. `submit.rs`, `take.rs`, `base.rs` and `fixes.rs` leave the list. Check: `sluice exec <base> -- moon run core:test-files -- machine::merges::tests`.
- 2.8 The settle, the tidy, the deliveries and telemetry only bring news and read the state: `settle.rs`, `tidy.rs`, `deliveries.rs` and `telemetry.rs` leave the list. Check: `sluice exec <base> -- moon run core:test-files -- a_settle_only_brings_news`, a new test over fakes that count each write of a place.
- 2.9 `Engine::update`, its loop and the per-place lock are gone, and the fence's rule has no exception but the queue. Check: `sluice exec <base> -- moon run root:fence`.
- 2.10 The conformance scenarios cite the clauses of the specs as this change leaves them, and none cites one that is gone. Check: `sluice exec <base> -- moon run conformance:coverage`.
- 2.11 The count of calls to a remote under load is what it was. Check: `sluice exec <base> -- moon run conformance:calls`.
- 2.12 The README and the site's pages say that a command needs `flume host`, and what a command prints while its request still runs. Check: `sluice exec <base> -- site-build`.
- 2.13 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

### Its specs

The requirements of this change's specs that name what `decide` decides so far, which commands ask, and the old writers are widened to every one. The text for that, and the requirements that only the second change makes true:

`place-decisions`:

```markdown
### Requirement: One function decides each change of a place

Flume SHALL decide each change of a place in one function. It SHALL take the place's state and one message: a request, an act's end, an act with no recorded end, an event that another writer's store sent, or news. News SHALL hold no content. It SHALL answer the events to write with the acts to start, or a refusal with its reason, and SHALL make no call that waits (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it`).

#### Scenario: Each request in each state
- **WHEN** the unit test `each_request_in_each_state_follows_the_table` gives the function each request in each state of a place
- **THEN** each answer is the events or the refusal that the design's table names

#### Scenario: One message twice
- **WHEN** the unit test `the_same_state_and_message_give_the_same_answer` gives the function one state and one message two times
- **THEN** both answers are the same

### Requirement: A request that no state takes is refused

Flume SHALL refuse a request that the place's state does not take. The refusal SHALL name the place and say why, and Flume SHALL write no event and start no act for it.

#### Scenario: A finish of a place with no conversation
- **WHEN** the unit test `a_refused_request_writes_nothing` asks to finish a place that runs no conversation
- **THEN** the answer names the place and says that it runs no conversation, the store holds no new event, and the fakes record no call

### Requirement: An answer that names work waits on it

An answer to a place's question, by a retry, a message, an answer or a decision, SHALL take a list of the work that comes first. Flume SHALL record the answer with its list and one wait for each entry, SHALL hand over nothing and start nothing for the answer, and SHALL go on with the answer's words once each of those waits ended as merged or as running where the entry says. A newer answer SHALL end the open waits as replaced (`a-members-move-on-a-places-question-is-an-event-in-flumes-store`).

#### Scenario: A stop-short answered with two pieces of work
- **WHEN** the unit test `an_answer_that_names_work_waits_on_it` answers an agent's question with words and two named places, and the two then land one after the other
- **THEN** nothing is handed to the agent before the second landing, and then the agent gets the words once

#### Scenario: A second answer
- **WHEN** the unit test `a_newer_answer_ends_the_waits_of_the_first` answers that question again with other words and no work
- **THEN** both waits end as replaced, and the agent gets the second words alone

#### Scenario: An answer that closes a circle
- **WHEN** the unit test `an_answer_that_closes_a_circle_writes_nothing` answers the question of one place with a place that waits on the first
- **THEN** the answer is refused naming both, the question stays open, and the store holds no new event

### Requirement: An outcome is always recorded

Flume SHALL record what an act's end says happened, whatever was decided since the act began, and SHALL decide what follows on the place's state at that time (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A drop before the agent's opening ends
- **WHEN** the unit test `an_outcome_after_a_drop_is_recorded` drops a place while its agent opens, and the terminal then says that the agent opened
- **THEN** the store holds the act's end, and the next act closes that agent

### Requirement: Outside words are cleaned before they are decided on

The requirement's text stays, and gains this scenario.

#### Scenario: A question that names a file
- **WHEN** the unit test `a_question_with_a_path_keeps_its_whole_text` has an agent stop short with words that name a file under its worktree
- **THEN** the event names `<place>/` for the worktree, and the file that it names holds the words as the agent gave them

### Requirement: A material is written once

Flume SHALL write a secret, a prompt, resolved settings and each long text as a material: a file in the place's folder, named by its SHA-256 and readable by the host's user alone, before the event that names it. It SHALL never change such a file, SHALL read no state from it, and SHALL remove it with the place's folder.

### Requirement: Each place has one queue

The requirement's text stays, and the scenario of a slow act takes a submit in place of the setup.

#### Scenario: A slow act of another place
- **WHEN** the unit test `a_slow_act_holds_no_queue` lets one place's submit wait, and asks for a change of priority of that place and of another
- **THEN** both are answered while the submit still waits

### Requirement: One place's start takes no room that another's took

`flume host` SHALL offer room to waiting stages through one queue of the host, to one place at a time, in the order that the host's queue gives them. It SHALL make the next offer only once that place started or declined, on a count of the runs that the stores then hold as open.

#### Scenario: One room and two places
- **WHEN** the unit test `one_room_is_given_once` lets two places wait for one room
- **THEN** the place first in line starts, and the other waits until that run ends

### Requirement: What names a start's processes is committed before its program starts

Flume SHALL commit `ProcessTrackingStarted` of each start, with the start's identity, its scope and the fingerprint of its secret, to the store of the host before the terminal starts the program (`flume-holds-each-start-by-its-secret-and-the-hosts-scope`).

#### Scenario: A stop before the open
- **WHEN** the unit test `a_starts_tracking_is_committed_before_its_program_starts` stops flume host after each step of a start
- **THEN** each time the fake terminal logged an open, the store of the host already held that start's `ProcessTrackingStarted`, no event holds the secret, and one with no start is ended at the next settle

### Requirement: A made place's first stage always starts

Where a made place's first stage never began and waits on nothing, Flume SHALL start it at the next news of the place, as the launch does (`a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start`).

#### Scenario: A first start that the store refused
- **WHEN** the unit test `news_starts_a_first_stage_that_never_began` refuses the commit of a launch's first start and then settles
- **THEN** the stage starts once, and a stage that waits for room is not started a second time
```

`agent-processes, MODIFIED`:

```markdown
### Requirement: Each start asks the host for its hold

At each start of an agent, and of a command stage's run, the core SHALL ask the host for the start's hold by the start's secret, SHALL commit the hold to flume's store of the host and record it with the place before the terminal opens the start, with why the host made no scope where the hold says why, and SHALL give the hold's words in the start's command. The start's mark is its secret in `FLUME_SECRET`, which its command carries already (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A host with a scope

- **WHEN** the fake host is scripted with a scope, and a fix is launched and its code stage starts
- **THEN** the fake host logged one hold asked for the start's secret, the fake terminal's opened command carries the fake's hold words for that secret, and the place records the start's hold with the fake's scope for it, not ended

#### Scenario: A host with none

- **WHEN** the fake host has no scope, and a fix is launched and its code stage starts
- **THEN** the opened command carries no hold words, and the place records the start's hold with no scope

#### Scenario: A run's hold

- **WHEN** the fake host is scripted with a scope, and update@1's move runs
- **THEN** the fake terminal's run command carries the fake's hold words for the run's secret, and the place records the run's hold with the fake's scope
```

`caller-acts`:

```markdown
### Requirement: A command asks flume host for each act

A command that acts on a place SHALL send its request, with an id that it makes, to `flume host` and SHALL act on nothing itself. Where no `flume host` answers, it SHALL refuse before it does anything, naming the socket (`each-command-of-flume-asks-flume-host`).

#### Scenario: A drop from the command line
- **WHEN** the test `a_command_asks_flume_host_and_acts_on_nothing` runs `flume drop` over fakes of the outside with flume host's socket served in the test
- **THEN** the command's own fakes record no call, flume host's record one close, and the command prints the place's status

#### Scenario: No flume host
- **WHEN** the same test runs `flume drop` with no socket served
- **THEN** the command refuses naming the socket, and no fake records a call

### Requirement: A command waits for the end of what it asked

A command SHALL print its answer once each act that its request began has ended, or once its own time limit passes. At the limit it SHALL say that the request is taken and what still runs. A command that is cut off SHALL leave the request as it stands.

#### Scenario: A command that is cut off
- **WHEN** the test `a_request_goes_on_when_its_command_ends` ends a retry's command while the agent opens
- **THEN** the agent opens, and the act's end is in the store

#### Scenario: A limit that passes
- **WHEN** the test `a_command_says_what_still_runs` asks for a stop whose close does not answer in the command's limit
- **THEN** the command says that the stop is taken and that the close of the agent still runs
```

`drive-stores`:

```markdown
### Requirement: Only a place's queue commits the place's events

`flume host` SHALL commit an event of a place only in a turn of that place's queue. Its socket SHALL take no event of a place from a command (`flume-host-decides-each-places-events-in-turn`, `each-command-of-flume-asks-flume-host`).

#### Scenario: A commit asked over the socket
- **WHEN** the unit test `the_socket_takes_no_event_of_a_place` sends a `commit` ask that holds `v1.PlaceEnded`
- **THEN** flume host refuses it, naming the event, and the store holds no new event
```

`held-state, in place of "One document per place, written by compare-and-set"`:

```markdown
### Requirement: A place's document is written in the place's turn

Only the queue of a place SHALL write the place's document, after the stores took the turn's events. No act SHALL read, decide and write it again on a moved version (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: Two acts on one place at once
- **WHEN** a stop and a retry act on one place at once over one fake store
- **THEN** the held state ends as one after the other leaves it, and the place has at most one agent

#### Scenario: A write outside the queue
- **WHEN** `root:fence` runs on a tree where a file other than the queue's writes a place's document
- **THEN** it fails and names the file and the line
```
