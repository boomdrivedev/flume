# Design

## Context

See proposal.md for the motivation. What stands today:

- `v9.MergeRequested`, `v9.MergeCancelRequested` and `v9.MergeStatusChanged` are generated in `crates/flume-events/src/generated/v9.rs`. The drive store's profile materializes each to nothing (`crates/flume/src/profiles/drive/livestore.rs`, near line 1660), and `Places::apply` passes them over (`crates/flume-events/src/places.rs`, near 1318). Their descriptions in `v9.rs` say what each field means.
- `Engine::retry_answering` (`crates/flume-core/src/acts.rs`, 543) is the only path that submits a base place. It refuses a live place on the branch and an open take, writes `RetryTaken`, and calls `Engine::submit` (`submit.rs`, 846).
- The merge queue seam reads a withdrawal and cannot ask for one.
- Live controls are the pattern to follow at each layer: the fold and guard `Controls` (`places.rs`, 1429 to 1690), `DriveStore::controls`, `answer_controls` (`crates/flume-core/src/live_controls.rs`), and the lead's `controls()` with its wait (`crates/flume/src/resident.rs`, 946, 1718 and 2137).

The requester acts on each status so, by the published design of the schema:

| Status | What the requester does |
|---|---|
| `queued` | Waits |
| `blocked` | Asks again under the same number |
| `head-changed` | Judges the new head, and asks under the next number |
| `rejected`, `failed` | Shows the reason. A retry asks under the next number |
| `canceled` | Asks later under the next number |
| `merged` | Reads the place's end |

## Goals / Non-Goals

**Goals:** one act, reached by the store's events, which the cloud's sync or `flume merge` brings; each request done once; an end for each request in Flume's store.

**Non-Goals:**

- A question for a base place that was never submitted. Its wait takes its start time at the first settle that reads no live place on its branch (`waiting_read`, `crates/flume-core/src/held.rs`), and the scenario `waiting_on_its_caller` of `base_places.rs` holds that time. A request needs no question, and `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes@68bfbcd361e6` asks for none before the merge is asked for.
- The promotion policy of a submission (`each-submission-carries-the-promotion-policy-that-its-caller-names@709da84a62d3`). The event has no field for it.
- Any change of `flume retry --submission`, of the fixes and of their bound.
- The cloud's and Rollway's side.

## Decisions

### 1. The store's events are the only record of a request

`MergeRequests`, a fold in the new file `crates/flume-events/src/merges.rs`, is built from the three events in the store's order and keyed by launch and number:

```rust
pub struct MergeRequestFacts {
    pub launch: String,
    pub request_number: i64,
    pub head: Option<String>,   // of the request that stands; none for a cancel alone
    pub at: String,             // of the event that opened it last
    pub canceled: bool,
    pub open: bool,
    pub statuses: Vec<MergeStatusFacts>, // status, place, active_places, head, reason, at
}
```

| Event | Effect |
|---|---|
| Request, the first of its number, not canceled | Takes `head` and `at`; `open` |
| Request, the newest status being `blocked`, not canceled | Takes the new `head` and `at`; `open` |
| Any other request | Nothing, but a number that only a cancel made takes its `head` |
| Cancel | `canceled`. `open`, unless the newest status is `canceled` or `merged` |
| Status | Appended. `open` ends, unless the request is canceled and the status is neither `canceled` nor `merged` |

`MergeRequests::admit` is the guard of a commit, as `Controls::admit` is. It drops a status equal to the newest but for `at`, drops any that follows `canceled` or `merged`, and refuses the batch for a status of a request that nobody made.

A place's held state keeps nothing of a request. This follows `every-act-of-flume-is-safe-to-repeat` and `an-act-is-done-only-after-its-event-is-committed`: what a stop cuts off is read again from the store and the merge queue.

- Not taken: a field of the request on the place. No event of version 10 says it, so the fold could not rebuild it.

### 2. `Engine::answer_merges(drive)` does the requests

A new module `crates/flume-core/src/merge_requests.rs`. It reads `DriveStore::merge_requests()` and takes, in order, each request that is `open` or whose newest status is `queued`. It answers `MergesDone { said, refused, left }`: the statuses written, the words of what could not be done, and the requests left.

**The place.** Among the store's places whose `launch.launch_id`, or else `lease.launch`, is the request's launch, it takes one with no end, else one that landed, else the newest. `launched_as` (`launch_ids.rs`) orders them so already; share that order.

| What is found | What is done |
|---|---|
| The store holds no place of the launch | `rejected`, or `canceled` for a cancel; `place` null. The store orders a launch before each request that names it, so any host can say it |
| This host never registered the place (`registered_here`) | Left, nothing written |
| This host let the place go | From the stored end: `merged` where it landed, else `canceled` for a cancel, else `rejected` |
| The place stands here (`held_here`) | The steps below |

**An open request, not canceled**, in this order:

1. The kind is no base place (`base_place`): `rejected`.
2. The work is over: `merged` where it landed, else `rejected`.
3. This request's own submission was made: nothing is submitted. It is `rejected` with the merge queue's words where that refused it, else what the steps for a `queued` request below say, and `queued` where they say nothing. This is what makes a stop, or a status that the store refused, harmless after the submit.
4. The place's submission, asked for by another, is in the merge queue (`queue_has`), and the branch stands at `head`: `queued`, and nothing is submitted.
5. Places live on the branch (`on_branch`): `blocked`, with their ids in the store (`store.id_of`) and their names.
6. A take is open: left.
7. The branch's head, by `base_place_head`, is not read: refused with why, and left. It is another commit than `head`: `head-changed`.
8. The retry's own submit. The part of `retry_answering` that a base place takes, from `settle_acting` to `submit_answered`, moves into one function, `submit_base`, whose answer tells apart *made*, *refused* (the merge queue's own refusal), *not made* (`NotMade::Refused`, a submit that could not be asked or recorded) and *not known* (`NotMade::Unanswered`). `retry_answering` words its answer from it, unchanged for its caller. Made: `queued`, or `merged` where it landed at once. Refused: `rejected` with the words. Not made or not known: left with the words, and tried again at the next run, since `rejected` says that the request can never be done.

**Whose submission it was.** Each submit of a base place first writes `v10.RetryRequested` with the target `submission`, whose `cause` is "the id of what caused the event: a request, …". For a request to merge, that id begins with 32 hexadecimal digits of the SHA-256 of its number and launch, and ends with 16 random ones, so each ask has an id of its own. The place's events (`DriveStore::events_of`) then tell, after a restart too, whether the merge queue answered a submission after this request's ask and before anyone else's: a new number in `SubmissionQueued`, or in the `SubmissionEnded` of one refused as it was asked. An ask that no submission followed is asked again. The next number at the same head has an id of its own, and is submitted (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`).

- Not taken: the order of `MergeRequested` and `RetryRequested` alone. A hand's retry, or two open requests, would then count as one another's.
- Not taken: `requested_by`. It holds the address of a person or a role.

**A request whose newest status is `queued`, not canceled:**

1. The work is over: `merged` where it landed, else `failed` with the end's words.
2. The merge queue has the submission, a landing that the forge refused among them, or a take is open, a fix is live, `contested` holds a named entry, or a place is live on the branch: nothing.
3. The place waits on its caller (`waiting_on` gives a move): `base_place_head` is read. Another commit than the request's `head`: `head-changed`. The same: `failed`, with the wait's words.

The head is read through the host's fetcher here too, since a copy that lags a fix's landing would say `failed`. It is read once for each request, because the status ends it.

**A canceled request:**

1. No request made the number: `canceled`, with the reason "Flume took no request <n> of the launch <launch>.", even where the work landed.
2. The work landed: `merged`, with the reason "The merge came before the cancel."
3. The submission is not this request's: its newest status is neither none, `queued` nor `blocked`, or another request of the launch that nobody canceled is `queued` for it, one of a higher number, or of any number where this request was never `queued`: `canceled`, and nothing is withdrawn.
4. The merge queue has the submission: `MergeQueue::withdraw` of the entry `submission.id`. *Withdrawn* or *decided*: `settle_place`, then read again, so the place's own outcome is recorded before the status; `merged` where it landed, else `canceled`. *Asked*, *refused*, or no entry id yet, as for a request that no intake took in: left, with the words where refused.
5. Nothing is queued: `canceled`, with no reason.

**The write.** Where the place stands, its queue writes the status in a turn of its own (`flume-host-decides-each-places-events-in-turn`): `MergeStatusSaid` in `machine/asks/requests.rs` pushes `CallerAsk::MergeStatus(facts)`, which `turn.rs` writes as `ControlAnswered` is written, and which `changes.rs` and `state.rs` pass over. Else the store's `commit` takes it. Each reason is cleaned with `of_host`, and cut to 8,000 characters.

- Not taken: Flume submits again after a fix lands. `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@c60a184034b2` and `a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry@b24f3efd9685` want the caller's word, and the request names the one commit that its caller judged. `head-changed` hands the new commit back, and the drive merges again after a fix, as `a-bolts-kind-names-the-kind-that-mends-its-branch@d09d05a8f4a1` asks of it.
- Not taken: no status at a landing that no cancel met. `queued` would then be the newest status for good.
- Not taken: `failed` at the first conflict. The rule on the kind's fixes lets a failure be shown only past their bound (`a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5`).

### 3. The merge queue seam withdraws

```rust
fn withdraw(&self, repository: &str, base: &str, id: &str) -> Withdrawal;
enum Withdrawal { Withdrawn, Asked, Decided, Refused { reason: String } }
```

It has a default that refuses, as `read_entry` has. The profile `merge_queue/sluice` implements it by `ask::withdraw`, sent through `host_changed`:

```json
{"ask": "withdraw", "folder": "<repository>", "id": 7, "branch": "main", "by": "operator", "json": true}
```

sluice 0.129.0, the pinned version, answers code 0 with `{"id": 7, "state": "withdrawn"}`, also with `"already": true`, or `{"id": 7, "state": "landing", "asked": true}` where it takes the entry out later. Code 2 is a refusal, whose words do not tell a landed entry from another reason, so the profile reads the entry by its id after one. `operator` is the requester that sluice lets withdraw any entry; the submission's own submitter is the repository, which is no session. The seam holds no wait (`the-merge-queue-seam-submits-and-reads-and-holds-no-wait`), and no module outside the profile names the tool (`code-outside-a-profile-names-no-tool`).

### 4. The drive store seam, its profile and the wait

`DriveStore::merge_requests()` stands beside `controls()`. The fake, `served.rs`'s client and `resident.rs`'s wrapper each give it; the client reads the document's `merge_requests`.

The livestore profile gets one table, `merge_requests`: `launch`, `request_number`, `canceled`, `open` and `status`, unique on the first two, kept by the three materializers by the table of decision 1. The wait follows `select … where "open" = 1`. The facts themselves are read from the log, requests and cancels only once settled, so a host never acts on one that the cloud may still refuse.

`DriveLead` gets `merges()`, called by `run_once` after `controls()`, with its wait in `moved()`. The status after an outcome needs no wait of its own: a place's settle commits an event, and each commit that the store takes makes the lead run.

### 5. One command, `flume merge`

```console
$ flume merge lch-7f2a --number 1 --head 056c3fe5cfcbc85096f914c1e68d74ea88856225
$ flume merge lch-7f2a --number 1 --cancel
```

A caller with no cloud names a request exactly as it made it, by launch and number. The command commits the event through the drive's store and then calls `answer_merges`, so the cloud's path and the command's are one. On a drive that syncs, the event waits for the cloud's confirmation, and the answer gives the request with no status yet. It is refused where the store does not speak version 9 (`DriveStore::speaks`). Like `flume launches`, it takes the drive by `reader_drive`.

`Answer::Merge { drive, request }` is its answer, the JSON form `merge`. For people it prints one line: the launch, the number, the newest status and its reason.

- Not taken: a cancel alone. A withdrawal by number needs an ask that had one, and `flume retry --submission` has none.
- Not taken: an exit code for each status. The caller reads the status, and a refusal means that nothing was recorded.

## Risks / Trade-offs

- [Two hosts of one drive both say that nobody holds a launch] → The two statuses are alike, and the newest stands.
- [A hand withdraws the submission] → The request ends `failed` with the place's words, and a member decides. Flume cannot know why a hand did it.
- [A base whose merge queue takes work as a forge's requests] → A cancel waits until an entry stands, and is then withdrawn.
- [Each run of the lead reads each store's requests] → One read of three event names by the log's filter, as for the controls.
