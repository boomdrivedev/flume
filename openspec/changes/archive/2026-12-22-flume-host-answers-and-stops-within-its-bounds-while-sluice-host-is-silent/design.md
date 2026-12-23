# Design

## Context

See proposal.md for why. The root cause is traced in trackers/flume-fixes/rca-a-silent-sluice-host-holds-every-path-of-flume-host.md. These facts of the code shape the approach:

- **One connection for each ask.** `Host` in `crates/flume/src/profiles/merge_queue/sluice/ask.rs` connects with no bound, then waits 60 seconds for each line. A read takes two lines, the hello and the answer, and a repository's read is an overview and a `status` for each base whose records moved. So one silent repository can hold a status answer for minutes.
- **Status asks the queue from four places.** `Engine::repository_reads` reads each repository once for its places. `checkout_copies` in `status.rs` and `repository_copies` in `repository.rs` ask the queue's `copies` beside it, and `fetcher_copies` asks the fetcher's, which on a host with sluice is sluice host too.
- **An ask of status waits for two reads at most.** `Kept::status` in `crates/flume/src/served.rs` has an ask that arrives during a read wait for that read and take the next.
- **A submitter's act is one line.** `Ask::Submitter` answers once the act is made, and `ask_at` takes the first line after the hello as the answer.
- **A stop waits for every core call.** weir-resident's `Tasks::stop` returns once every tracked call has returned. Every call of the core in flume host runs through `resident::core`, which catches a panic and answers its words. A core is built afresh for each call, so nothing in memory survives one.
- **A submit is marked before it is asked.** `submit_here` writes `submitting` before it calls the queue and counts the submit with the answer. A process that ends between the two leaves `submitting` set, `due` clear and no submit counted. `pending` reads such a place as waiting on nothing, so no watch settles it again. A take's `asking` is followed by `collect_take` where the queue holds its entry, and stays open for good where it holds none.
- **Only flume host submits and takes** (`a-worktree-names-its-one-submitter`), and one flume host runs on a host.
- **Why a resident ends is written already**, by weir-resident's `Run::end` in `host()`, once its tasks have stopped.

The claims this design rests on:

- `no-wait-on-another-tool-holds-a-resident-past-its-bounds`: a line within each client's bound, and a stop that ends each wait through weir-bounded's halt, the halted call failing before it writes again.
- `a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`: another tool's part as last read, with its age.
- `sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change`: a bound for each line, never for a change's whole answer.
- `a-client-waits-on-a-busy-flume-host`: a client's 60 seconds for each line.
- `a-resident-writes-why-it-ends`.
- `flume-host-answers-status-from-the-status-it-keeps` and `one-read-in-flight`: asks share a read, and an unchanged status is not read again.
- `flume-reads-sluices-records-on-sluice-hosts-socket` and `residents-ask-each-other-by-socket`.
- `a-worktree-names-its-one-submitter`: only flume host's asks are ever cut off.
- `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it` and sluice's `a-submit-at-its-live-entrys-head-gives-that-entry-back`: what a cut-off submit goes on from.
- `a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`.
- `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages` and `a-settle-reads-only-the-places-where-something-is-pending`.
- `weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote` and `a-halt-can-be-awaited-on-tokios-notify`: the halt.
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`.
- `code-outside-a-profile-names-no-tool`: the core and the seams name no sluice.

It departs from none of them.

## Goals / Non-Goals

**Goals:**

- Each status answer comes within 60 seconds of its ask, whatever sluice host does.
- A client's submit gets a line within each 60 seconds, for as long as it takes.
- A stop of flume host ends within launchd's 20 seconds with sluice host silent, and its log says why it ended.
- Nothing that a stop cut off is lost, or recorded as an answer that the queue never gave.

**Non-Goals:**

- The close and the open of a base place's branch, which run a sluice process with no bound. They stay with the held fix fix--main--flume-host-makes-and-tidies-a-places-branch-by-asking-sluice-host. Until it lands, a stop waits for one that is running.
- A shorter bound for the asks of settles and acts. A settle waits in its own task, so it holds no client, and the halt ends it.
- A record of what a place waits on (`each-wait-on-an-agent-or-the-merge-queue-is-a-record`), which is another unit's.
- The asks that flume host answers through the lead of its stores (`read`, `controls`). They ask sluice host nothing for their own answer.
- Any change of sluice.

## Decisions

### 1. One moment bounds all that a status answer asks of the merge queue

`Engine::status_of` takes `until`, 10 seconds from now (`MERGE_QUEUE_WITHIN` in `crates/flume-core/src/status.rs`), once for each answer. It passes it to every read of the queue and the fetcher that the answer makes: `repository_reads`, `checkout_copies`, `repository_copies`, `fetcher_copies` and the fallback in `place_status_read`, which reads through `read_repository` too. The moment is the process's monotonic clock's, an `Instant`, since the host's fake clock counts whole seconds. `Engine::status` and `place_status`, the answer of an act, each take one of their own.

An ask waits for two reads at most, so the queue takes 20 of its 60 seconds, and 40 stay for building two answers. A bound for each line, or for each repository, adds up with the number of bases and repositories. That sum is the fault.

`MergeQueue::read_repository` gains `until`, and `RepositoryRead` gains `last_read: Option<LastRead>`, `LastRead { at: Seconds, words: String }`. `Fetcher` gains `read_copies(repository, until)`, which answers `CopiesBy { copies, last_read }` and by default gives `copies` with none. The seams' defaults ignore `until`, as they wait on no process.

- Not taken: status read from what a background read keeps, never asking at the ask. An answer must hold each change made before its ask, so it still has to ask, and wait where there is no answer.
- Not taken: `waiting` lines for a status ask. An older client takes the first line for its answer, and a caller of status wants an answer it can act on now.

### 2. The sluice profile keeps each repository's last whole read

`ask.rs` keeps, for each folder, the last overview with its time, and the last whole read: an overview with the records of each base it names, and its time. `overview` and `submissions_in` write them, so each settle's read refreshes them. That matters where sluice host answers in 12 seconds: every status falls back, and the settles, which wait longer, keep the fallback fresh. A base that sluice refuses in words was answered, and is kept passed over.

`read_repository` tries a read by `until`. Where that fails on the bound, on no socket or on a closed connection, it gives the last whole read with `last_read`, or the last overview where no branch is asked. Where none is kept, it could not be read, in the failure's words. A read never mixes two reads' parts, so its one age holds for all of it. A refusal in sluice's own words is an answer, and is given as now.

The keep is the process's, as `kept()` is now: a flume host that has just started has none, and says so. Nothing is written to disk.

The core puts `last_read` with its age on `PlaceStatus`, `CheckoutStatus` and `RepositoryStatus`, skipped where there is none, and adds nothing to `cannot_read` for it, since the part was read. `print.rs` prints one line for it. `Kept` is unchanged: a document with a `last_read` serves asks until something changes, as each document does, and each watch's settle, once a minute at least, is such a change. `last_read.at` lets a reader compute the age later.

### 3. A halted ask ends its whole core call by unwinding

A halted ask cannot answer in the seam's words. `submit_here` would record `Submitted::Refused` as the place's verdict and tell its caller that the merge queue refused it. So a halted ask gives no answer: it ends the core's call. `flume_seams::Halted` holds the words, and `Halted::end(words) -> !` raises it with `std::panic::resume_unwind`, which calls no panic hook. `resident::core` takes a `Halted` payload as `Err` with its words, before it reads a panic's. `side_by_side` already carries a thread's payload to its caller.

This is what the claim asks: the call fails before it writes again. To the held state it is the end that a SIGKILL at that wait makes, which flume must survive anyway, and every guard on the way is dropped: a place's settle lock, a turn, a handing's mark.

- Not taken: a `Halted` answer in each seam's enum. Every caller in the core would have to stop at it, and one that forgot would write a refusal.
- Not taken: a store that refuses writes after the halt. It would also refuse a write that rests on no halted ask, which the claim lets run to its end.
- Not taken: leaving the blocking threads behind at a stop. The process would end in the middle of a write of the store.

### 4. One halt, given to each core flume host builds

`resident::children` makes a `weir_bounded::Halt` beside the children, and a task on `tasks` sets it once their token is cancelled. So whatever stops the tasks sets the halt, a signal or a start that failed. `BuildOver` becomes `Fn(ChildCall, Halt) -> Result<Engine, String>`. `profiles::core` hands the halt to `BuiltIn`, which gives it to `Sluice` (`with_halt`) and to the fetcher. Each command's own build gives `Halt::default()`, which nothing sets.

The core stays synchronous (`a-residents-core-stays-synchronous-behind-a-tokio-edge`), so an ask waits with `poll` on a socket that does not block, for 100 milliseconds at a time, and reads the halt and its bound between. The client of flume host's own socket, `Asking` in `served.rs`, already waits so for its bound. It moves to `crates/flume/src/line.rs` as `Lines`, which takes the peer's name, a bound for each line, and optionally a moment that ends them all and a halt. Both clients use it. Its connect does not block either, through nix's `socket`: Linux answers `EAGAIN` where the listener's backlog is full, and the connect is tried again within the bound. macOS refuses such a connect at once, in the words of a socket that nothing answers on.

In the watch's loop, `run` leaves once its token is cancelled rather than settling again, and `Watch::begin` prefers the stop to a turn. The subscription's `hold` races its connect, its hello and its writes against its stop.

### 5. A stop leaves no connection waiting

`connection` in `served.rs` waits up to 60 seconds for a client's hello or ask, and with no bound for a client to take a line. Either would outlast launchd's 20 seconds. Each read of a client's line races the stop, which ends the connection with nothing said. Each write takes `WITHIN` at most, and 2 seconds, weir-bounded's `GRACE`, once the stop has come.

### 6. Lines for a submitter's act, where its client reads them

`Ask::Submitter` becomes `{ act, lines }`, the act flattened, so the line on the socket keeps its form and gains `"lines":true`. An older flume host ignores the field, and an older client does not send it. While the act runs, `connection` sends `{"waiting": <words>}` each 10 seconds (`LINE_EVERY`), the pace of sluice host's own. The words are flume host's own, that it still makes the act, for which place, and for how long, so they hold too while the act waits on something other than the queue. A client that left stops nothing: the act runs to its answer, as now. A write that fails ends the lines, and the act is still awaited, so the log says that its answer reached no client.

`SocketSubmitter` sends `lines` and passes over each `waiting` line, each bounded by `WITHIN`.

All four acts get lines, since a claim and a release wait on sluice host's hello and answer, up to 120 seconds.

flume's own bound for a line of sluice host's stays at 60 seconds in an act. Where sluice host sends no line in it, the act is refused in the words it has now, and the settles after it read the base's records (`A landing read after a refusal ends the work`).

- Not taken: passing sluice host's `stderr` lines on. They would need a way through the core and the seam, and a client learns nothing it acts on.

### 7. What a stop cut off is marked at the next start

A stop now ends submits as a matter of course, so the place left `submitting` must go on. `Engine::mark_cut_off` runs in `serves` before the socket's server starts. No act can run before it, so each `submitting` and each `asking` it finds is the last run's. In one write for each place it sets `cut_off` on the submission, clears `submitting` and sets `due`; on a take it sets `cut_off` and leaves `asking`. It reads held state alone, so flume host's start still waits on no merge queue.

`pending` reads a cut-off submission pending, whatever holds it, and `due` submits it whatever holds it, since the ask was made before. `submit_here` reads the base's records first, as before any submit. For a cut-off one:

| The records | What flume does |
|---|---|
| cannot be read | nothing; the next settle reads them again |
| landed on the base | the work is over, as now |
| a newest entry that is not `before` | takes it as the place's submission, counted once, in one write that clears `cut_off` and `due`; the settles after read its outcome as any submission's |
| none, or `before` | submits, and the claim's write clears `cut_off` |

For that to hold, the claim's write must keep the branch's newest entry as `before`, which today only the answer's write does. The last row covers a retry at an open entry's head too: sluice gives the same entry back, and at a new head it makes a new one. Today `submitted` would then hold the entry given back as both `id` and `before`, and `own_read` would read it as another place's. So `submitted` never holds the answer's own entry as `before`.

A take's `before` is written once `read_taken` gave it, before the take is asked. `collect_take` follows the take's entry as it does now and clears `cut_off`. Where the records can be read and hold no entry of it, it holds the take refused, with no fix launched, and its caller can ask again.

- Not taken: asking a cut-off take again. A take is made at its caller's ask, and the base may have moved since.
- Not taken: `submitting` alone read as cut off by a settle. A caller's ask can be submitting beside a settle, so only the start can tell.

## Risks / Trade-offs

- [A repository whose sluice host answers in 11 to 60 seconds now gives a last read where it gave a fresh one] → `last_read` says so with its age, and the settles keep it at most about a minute old.
- [More than eight repositories are read eight at a time, so a silent one can spend the time of a later one that would answer] → they share one sluice host, and the later one is given as last read.
- [An unwinding skips code that expects to run] → only guards run, as for a panic, which `resident::core` already serves on from. The tests of tasks 3.3 and 5.2 hold what is left behind.
- [A halted ask of a fetcher inside a launch leaves the launch part made] → it is the state that a kill leaves now, which the next settles take up (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).
- [A stop still waits for a `sluice branch delete` that is running] → the held fix's change to a socket ask takes this change's halt with it.

## Migration Plan

Nothing to migrate. `cut_off` is absent in a state written before and reads false. The first start after the upgrade also marks each place that an earlier flume host left `submitting`, so those go on too. An earlier flume reads a state with `cut_off` as due, and submits it.
