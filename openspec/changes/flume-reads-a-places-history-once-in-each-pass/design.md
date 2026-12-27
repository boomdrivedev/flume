# Design

## Context

See `proposal.md` for why. The state that shapes the approach:

- The drive store's profile, `LiveStoreDrive`, is one value for each opened store, and every engine of flume host shares it. It is the store of a drive and the store of the host alike. `events_of` and `records_of` check each row of a place at each call (`Event::read`, through weir's check of a value). `controls`, `offers`, `launches(0)` and `deliveries(0)` check the log again.
- `HeldStates` keeps each place's built state by the count of its events. It needs the checked events to know the count, so each hit pays for the whole check. One settle reads every place several times: its registry, its base's count, its room and its followed repositories.
- `on_branch` (`crates/flume-core/src/base.rs`) reads every place through `every_held`, at every decision, every write and most steps of a base place, by `on_branch_count`. boomdrive-ops measured that it takes most of a settle's time: one settle grew from 0.12 to 0.65 seconds from 25 to 125 places. It is the first place to look.
- A restart of a stage writes more events of its place, and each later read checks all of them again. So each retried start took longer than the last.
- LiveStore's leader writes a batch to its log before it publishes the new `sync_state`. Up to `upstream_head`, no rebase moves an event. After it, a rebase gives each event of ours a later number.
- weir's `commit` returns only once the leader wrote the events.
- The core's `base_count` reads each other live agent on the base from its terminal. One settle also reads its own place's agent at several steps.
- `submission` reads the merge queue for every live place whose kind lands. The sluice profile asks sluice host's `overview` at each such read, and the inbox at each settle of an open submission. The subscription's document already holds that overview whole.

## Goals / Non-Goals

**Goals:**

- One settle of one place reads the new rows alone, asks the terminal once and the merge queue at most once, with 20 places and with 200.
- One reading of the store's order: a read equals what a read from nothing gives, before and after the cloud orders events.

**Non-Goals:**

- weir's checker and LiveStore's code.
- `status` and the list: they read each fact where it lives, as now (`status-reads-each-fact-where-it-lives-and-changes-nothing`).
- Any new event, table, setting or file. What flume host keeps here is memory alone.
- A figure of time. The brief rules a count as the proof, so this change claims no gain in time and `a-change-times-its-gain-in-speed-before-and-after-in-one-run` has nothing to bind.

## Decisions

### 1. The kept events live in the store's profile

`LiveStoreDrive` holds, behind one lock, the checked events of its log up to a border, each with its number in the log. An index gives each place's events, the events of a delivery, of an offer, of a live control and of a launch, and the registrations of the store of the host. Each read of the seam `DriveStore` and of `HostRecords` answers from the kept events with the events after them. The core and the fakes know nothing of a border.

The value ends with the opened store. A store that shuts and opens again, with another backend among the reasons, starts from nothing.

*Alternative: keep them in the core.* The core would then hold a border, which is a fact of a store's sync. *Alternative: keep built states alone.* `HeldStates` does, and still needs the count of the events.

The tables stay: the waits of flume host watch them, and the commit writes them. This departs from one sentence of `each-place-is-a-state-machine-built-from-its-events@e63886092771`, that flume reads a place only from the tables that the store builds. flume now reads the same events in the log's order. The state still comes from the events by the one function (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131`), and a check holds the kept events equal to the tables. The brief rules that the border is a number of the log, which the tables do not hold. A new version of the claim is proposed to Boom.

### 2. The border first, then the rows

One read does this, in this order, under the lock:

1. Read `sync_state` once. With a backend, attached or given, the border is `upstream_head`. With none, the border is the last event that step 2 reads.
2. Query the log for the events after the last kept number.
3. Check each event once. Keep those up to the border. Give the others with the kept ones, and keep none of them.

An event that settles between steps 1 and 2 is read as not settled, which costs one more check and is never wrong. In the other order, an event could be kept at a number that a rebase then moves.

A number is the log's `seq_num.global`. The row number `n` of a table is never a border or a kept number, since a rebase numbers rows again. `own_records` gives the log's number: its readers in the core hold their position in memory beside the same store, and use it only as a mark that grows.

The query of step 2 runs only where the leader's head or border differs from the last read's, or a commit by this value ended since. Otherwise no event is new, and the last read's events after the border stand. So a settle that asks for 200 places runs no 200 queries.

### 3. A place's events are found as the materializers find them

An event names its place, or names a run whose start names it (`StageEnded` of versions 1 and 2). The index follows the same rule as the materializers `kept`, `kept_making` and `kept_of_run`, from one list that both read. The events after the border are indexed anew at each read, since a rebase can put another event before them.

### 4. `HeldStates` keeps its key, and asks for it alone

The seams `DriveStore` and `HostRecords` gain the count of a place's events, by default the length of what `events_of` and `records_of` give. The profile answers it from its index. `state_of` asks for the two counts first, and takes the events only where the count moved. So `on_branch`, `every_held` and each other read of all places copy and check no event of a place that did not move: for each such place they look up two counts and share its built state. `on_branch` still reads at each ask, so it misses no place launched meanwhile.

*Alternative: one reading of all places for a whole settle.* A step would then decide by places as they stood before the step.

The state is built again where the count of a place's events and records moves. A pull only adds events, and LiveStore drops none of a client's own on a rebase, so a place whose order changed also has a greater count. The function that builds the state is not touched.

### 5. The last known state of each agent

`Watches`, the memory that flume host gives each engine, keeps the last state that a terminal gave of each start's agent, by its identity and secret. Each reading of a terminal's state writes it, status's among them. The start's exit forgets it. It is a clue and no truth: no step decides by it (`one-observation-says-whether-a-starts-agent-lives@075981a4dec5`).

`base_count` takes the settled place's state from the settle's own reading, and each other place's from this memory. An agent with no known state counts as running, as one whose terminal does not answer counts now. After a start flume host settles each live start first, so the memory fills before a count matters. Status goes on reading each agent itself.

### 6. One settle, one reading of its agent

An engine built for a settle keeps the terminal's answer for its own place's agent, at the one place where the core asks `Terminal::state`. Each act on the agent (an open, a send, a close, an answer to its dialog) forgets the answer. An act that ends an agent reads it afresh first, so flume never ends one that began to work since (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

### 7. What was heard, through the merge queue seam

`MergeQueue` gains `heard(repository, base, branch)`. It answers what the profile's subscription holds of the branch, or that nothing is heard. By default nothing is heard, so a profile with no subscription works as now. The core names no tool; the sluice profile implements it.

In the sluice profile the subscription hands each overview whole to the memory that `ask.rs` keeps by folder. `heard` then:

- answers *none* where no base of that overview names the branch, in its entries or its recent lines, and no kept record of that version does. It asks nothing.
- else reads the place's base and each base that names the branch: the records kept at that version, or one `status <base> --all`.
- answers *not heard* where the subscription ended, does not follow the folder, or sent nothing of it yet.

Every read of an overview that a settle makes goes through the same memory, so `read-entry` and `read-taken` ask no overview either while one is heard.

An overview can be older than flume's own act, since the subscription and the ask are two connections. So a submit, a take, a withdrawal, a push again, an open and a close mark the folder, when they begin and when they end, whatever they answer. A marked folder is not heard until an overview that flume asked for has answered. After that, of two overviews the one with the later versions stands, since sluice's version of a base only grows.

This departs from `flume-reads-sluices-records-on-sluice-hosts-socket@fc1d9d42ad23`, by which each read asks for the overview. The rest of it stands: the records of a base are asked by `status` once for each version. That claim did not take the subscription's documents alone, since they lack a decided entry's words; nor does this design. A new version of the claim is proposed to Boom.

*Alternative: `heard` answers from the live entries of the overview alone.* It would spare the one `status`, and give two parsers of one record.

### 8. What a settle asks for a submission

| The place | Its settle |
|---|---|
| nothing submitted, heard | reads what was heard, and asks nothing |
| nothing submitted, not heard | asks nothing |
| nothing submitted, in a settle that names no place, not heard | reads its repository once, for all such places together |
| something submitted, heard | reads what was heard: at most one ask |
| something submitted, not heard | asks as now |

Something is submitted where flume submitted the place, keeps an earlier entry of it, or holds a submit that a stop cut off.

flume host goes on following only the repositories of `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription@9ddf12b60005`. So a hand's landing of a place with nothing submitted, in a repository not followed, waits for the submit, which reads the records first and submits nothing (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it@a66b0255766e`), or for a settle that names no place.

*Alternative: follow the repository of every working place.* It would read such a landing at once, against that claim, and each landing in a busy repository would then start a settle for work that it cannot move.

### 9. The inbox is asked where an outcome can wait

The records are read before the inbox. A settle of an open submission asks the inbox where one of these holds:

- nothing is heard
- this process read no inbox of the place whole since its last submit
- the records give the own entry or an earlier one decided, its landing refused, or no entry
- the branch is held, and the entry is not a request's
- the last inbox was not read, passed a branch over, or left an outcome not confirmed
- flume acted on an outcome from the record that no inbox gave yet

In every other case the records say that nothing of the place is decided, so the inbox has nothing new. The act on an outcome, its confirmation and the last inbox before a landed place is tidied stay (`flume-confirms-an-outcome-only-once-it-acted-on-it`). The marks are memory: after a restart the first settle asks.

### 10. The counts

`LiveStoreDrive` counts the rows of the log that it read, those among them that it had read before, the events that it checked and the events that it gave out. The fakes of the terminal and the merge queue log their calls. The proof of one settle runs the real stores with those fakes, as `real_stores.rs` does, and compares whole logs of calls between 20 and 200 places, so a new ask for each place fails it whatever its name. It settles a place at work, a submitted place and a base place, whose settle goes through `on_branch`.

The proof of the restarts retries one stage nine times over the same stores and reads the counts around each. The old rows are none at each. The build of the restarted place's own state goes over all its events in memory, which this change leaves so.

The proof with a cloud runs weir's fake cloud (`weir_resident::kit::Cloud`), which holds a push of ours while it writes another computer's event. It compares each read of the kept value with the same read of a value that kept nothing, over the same opened store.

## Risks / Trade-offs

- [The events of a store stay in memory while it is open] → They are the checked values that each read made and dropped, once and not many times over. `HeldStates` keeps the built states already.
- [A read holds the lock while it checks new events] → Only the first read of an opened store checks its whole log, which each settle does many times now. Each later read checks the new events alone.
- [An overview older than a change by a hand] → The next overview comes from the same subscription and starts a settle. flume's own acts mark the folder (decision 7).
- [An outcome that waits in the inbox with no sign in the records] → sluice writes an outcome's delivery with the record it decides. The first inbox after a submit and after a restart is asked whatever the records say.
- [weir's checker is not on weir's main] → The first task stops there and says so. No later task begins before it.

## Migration Plan

Nothing on disk changes. A flume host that starts reads each store once, as now, and keeps what it read. Going back to the version before needs no step.
