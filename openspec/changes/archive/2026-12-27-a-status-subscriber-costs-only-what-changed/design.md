# Design

## Context

See proposal.md for the motivation. `served::Kept` keeps one document for each form of ask, under one counter, `changed`. Each settle pass, commit, turn of a place, host document and file event moves that counter, and nothing says what changed. So the next ask, or each subscription two seconds later, builds a core and runs `Engine::status_of`: every place's events, git head, change, agent and terminal, and every repository named.

What a place's status holds comes from three kinds of source:

- **facts read through a seam**: the head, the change, the deliverable, the agent, the terminal, the submission, the copies, the checkouts;
- **the place's held state**, built from its events;
- **facts of other places**, worked out from memory: the places on a base place's branch, the reason of a stage's entry in the host's queue, the deliveries that the stores owe.

The host's part is worked out from every place's held state, the life of each live start as its watch heard it, and the host's documents and configuration.

This design relies on these claims: `flume-host-answers-status-from-the-status-it-keeps` (its new version, 1b792c7962da, is proposed with this change), `a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`, `flume-host-serves-status-and-its-subscription-on-its-socket`, `one-read-in-flight`, `reads-go-through-the-resident`, `status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing`, `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`, `one-observation-says-whether-a-starts-agent-lives`, `each-place-is-a-state-machine-built-from-its-events`, `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`, `a-residents-core-stays-synchronous-behind-a-tokio-edge`, `flumes-reads-start-no-git-process`, `flume-reads-sluices-records-on-sluice-hosts-socket`, `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`, `code-outside-a-profile-names-no-tool` and `a-gate-test-asserts-no-real-time-bound`.

## Goals / Non-Goals

**Goals:**

- The cost of a change is one read of the place it names, whatever the count of places and repositories, in flume host and in sluice host alike.
- One function puts a document together, for the parts kept and for a whole read alike, so the two cannot differ in form.

**Non-Goals:**

- A new ask, a new field, or a document that carries only the difference. The socket's form stays.
- The other followers of `changed`: the lead of the stores and the capacity on the socket to the cloud keep their counter as it is.
- What a settle itself reads.

## Decisions

### 1. The core reads parts and puts them together

`status.rs` splits in two. *Reading* takes the places to read and gives a `PlacePart` for each: its held state, the facts read through seams, and the moment of the read by the host's clock. Places read together share one ask of each repository's merge queue and one reading of each terminal, as `repository_reads` and `read_terminals` do now. *Putting together* takes the parts of every place and gives the `Answer`. It works out each fact that comes from other places or from the deliveries, and calls no place's seam. A place that does not read is a part too, with why, so `unread_places` comes from the parts. A place that this computer no longer registers has no part.

`Engine::status` and `Engine::status_of` read every part and put them together. The answers for one place, for each line and with repositories go the same way. A line is the one that the place's part gives, since status already gives the same line. The core's own status of one place, which the check of a quiet agent asks for each second, reads the facts of that place and the held state alone of each other.

- Not taken: keeping each place's finished `PlaceStatus`. A launch on a base place's branch, a confirm or a freed room would then leave other places' entries wrong, or have them read again.
- Not taken: a diff of whole documents. It saves the sending and none of the reading.

### 2. The host has a part of its own

The brief names a part for each place and each repository. The rest of the document is the host's. It is read again in each read that a change causes, since almost every change of a place can move room. It takes the held states and the agents' states from the kept parts, so it reads no place and opens no repository. It costs the host's own files, the watches in memory and one reading of the terminals.

The counts and the places must agree on whether an agent lives. So where the life of a start that the host's part reads differs from the one in its place's part, flume host reads that place as well before it puts the document together. An exit thus shows with the next document, before its place's settle.

### 3. Each change says what it changed

A `Changes` value takes the place of the bare `watch::Sender<u64>` where a change is told. `tell(Named)` gives the change the next number, keeps that number for each part it names, and moves `changed`. `Named` is a place, a repository by its folder, the host, or everything. A place is named by its id in flume's store, by its path, or by the name of its own folder in the state folder, whichever the teller holds, and each is another form, so none reads as another.

| Source | Names |
|---|---|
| a commit through an open store (`Moving`) | the place of each event, by `Event::place`; the host for an event of none |
| a turn of a place's queue | its place, told before the turn's asker is answered, as well as by the queue's feed |
| what the process alone remembers of a place (`HeldStates`) | its place |
| a host's document (`HeldStates::telling`) | the host |
| a place's settle that ends (`Watch::begin`, `CoreReads::settle`) | its place |
| a pass of the watch | the host |
| a change heard in the merge queue | the repository, and each place of it that its merge queue can move (`moved_by_its_merge_queue`) |
| a file event in the state folder | the place whose folder holds the path; the host for any other path that counts |
| an act of a place's submitter (`CoreReads::submitter`) | its place |
| the open or the shut of a store, and file events that were lost | everything |

A commit is told after the store took it and before its asker is answered, so an ask that follows finds the word. An event of a delivery names no place: what it moves is worked out as the document is put together (decision 1). `Named` has no default, so a new source must choose.

The stamp of the held state stays, for a write that an ask overtakes. It is taken for each place's folder and for the rest of the state folder, so an ask names only what moved. The look for messages before an ask lists the `messages` folder of each place's folder in the state folder, one launched since the last read among them, and asks the core only for a place where one stands. Both read directory entries, and no place.

### 4. One keeper reads, apart from the round

A new module, `kept_status.rs`, holds the parts and replaces `served::Kept`. For each part it keeps the number of the newest change when its read began. An ask notes the newest number as it arrives. A part serves the ask where no change up to that number names the part after its read began. Where parts do not serve it, the ask waits its turn for one read of all the parts named by then, and the asks that wait with it share that read. The document for each form of ask is kept until a part moves.

The round's read runs beside that, in a task of its own. A part that it read is taken only where the kept one's read began earlier. So an ask never waits for the round, and the round never brings back an older fact. A place can then be in two reads at once. That happens only where a change came after the round's read of it began, so the two are not one read by `one-read-in-flight`, and `a-read-holds-each-change-before-its-ask-and-waits-for-no-pass` asks for a read apart from each round.

At the start nothing is kept, so the first asks wait for the first whole read.

### 5. A repository is compared by its commit

The part of a repository has two halves. One is what its commit gives: the binding and the kinds, with the revision that they were read at. The other is what the merge queue answers of it: whether it lands the default branch, and the copies (decision 8). On a change heard in it, the keeper reads its default branch and that branch's commit through the history seam (`default_branch`, `origin_held`, `head`), by the rule that the binding is read by: `origin`'s where the copy holds it, else the repository's own. That is one read of refs in the one repository named. The same commit leaves the first half as it is. A part whose binding could not be read has no commit, so it is read again.

A change of a place compares nothing, so it opens none of the named repositories. "Opened" is said of the repositories that the follower names. The read of the changed place still reads that place's own head and change where they lie.

A repository's part is kept while a subscription names it, or an ask named it since the last round.

### 6. The round reads everything

`resident::run` tells the keeper to read everything where a pass begins `every` or more after the last such read began, and so once a minute by default, however often the merge queue makes it settle. The round reads each repository whole, without comparing commits. That is what the brief's fourth point asks, and it mends what no commit shows: a kind from a host's source, the merge queue's answer, the copies. The rule of the commit governs every read between rounds. Where a part moved in a round, the keeper wakes the subscriptions.

### 7. An age is worked out at the answer and is no difference

A part holds the moment that it was read at. Putting together adds the time since to each age: a copy's, a last read's and an agent's own task's. So a kept part gives honest ages. A subscription compares documents with those ages left out. Otherwise each change would send a document only because time passed.

### 8. The merge queue is asked about the changed repository alone

A read that a change causes asks the merge queue, through its seam, only about these:

- the repository of each place that the change names, for the place's submission and copies;
- the repository of a place whose agent the host's part shows started or ended, since that place is read with the change (decision 2);
- a repository that the one subscription heard a change in, for its places that the queue can move and for the second half of its part;
- a repository that a client names while no part of it is kept, for its part.

The host's part asks the merge queue nothing. Putting together asks nothing either, so the ask that `place_status_read` starts today for a place with no submission read moves into the reading. Where one read takes places and the part of one repository, they share one `read_repository`. The answers about every other repository stand as last read, with their ages (decision 7).

The subscription follows only the repositories where a change can move a place (`Engine::followed`), and that set does not grow for status. A repository outside it is asked about when one of its places changes, and at the round. The round asks once about each repository, so the asks of a minute are one for each repository and one for each change, where today they are their product.

- Not taken: building the submissions and the copies from the subscription's documents. They do not hold the records of a decided submission, as `flume-reads-sluices-records-on-sluice-hosts-socket` found, so a second reader would give other answers than the ask.

### 9. A subscription waits for its client with no bound

flume host waits 60 seconds for a client's hello and for its ask. A subscription then waits for a change, a round, a stop or its client's close, and none of these waits is bounded. A client that follows a quiet host sends nothing, so its silence says nothing of whether it is there. Its close, or a document that it does not take, ends the connection.

### Departures from claims

- `status-reads-each-fact-where-it-lives-and-changes-nothing` says that flume keeps none of these facts between asks. `flume host` keeps them in parts, as its accepted claim `flume-host-answers-status-from-the-status-it-keeps` already has it keep the status. Each read of the core's still reads each fact where it lives, and writes nothing.
- `flume-host-answers-status-from-the-status-it-keeps@a96f80c21a4f` says that a change flume host does not see reaches status at the next settle. Its proposed version says: at the next settle of its place, or within the minute.

## Risks / Trade-offs

- [A source of change names the wrong part, so status is stale] → the minute's round reads everything, and `the_document_from_the_parts_is_the_whole_reads` compares the kept document with a whole read after each kind of change.
- [An agent that goes quiet or a commit in git shows up to a minute later than today] → the agent's stop hook asks a settle, which names the place. The proposal says it plainly.
- [The copies of a repository are up to a minute old between rounds] → each gives its age from when its fetch began.
- [The round costs what each change costs today, in sluice host too] → it runs once a minute, and it does not grow with the changes.
- [The parts take memory] → one status of each place is held once, where today each form of ask holds a document of its own.
