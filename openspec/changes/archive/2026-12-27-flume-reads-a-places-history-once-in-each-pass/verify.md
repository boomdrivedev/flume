# Verify

Read at `826bd6940f`, against `bolt/flume-next` at `6060717`. **The work holds, by reading the code, the tests and the documents. No test ran in this stage: every test run is owed.**

## The checks

`sluice exec bolt/flume-next` was started and ended by hand while it still linted, on the person's word of 2026-12-27, passed on by boomdrive-ops, that tests of a next bolt run on the Mac Studio. It gives no verdict, and the merge queue holds no pass of the whole gate from it. An earlier call of it, from the change's folder, was refused before any check, since that folder is not the root of a repository.

| Check | Outcome before the end |
|---|---|
| `core:format`, `events:format`, `nix:format`, `nix:lint`, `nix:typecheck` | finished with no failure |
| `seams:lint`, `core:lint`, `events:lint`, `events:schema-generated` | started, cut off |
| Every `test` task, and each other check | not started |

**Runs owed, on the Mac Studio on the bolt's newest head:** the whole gate, `sluice exec bolt/flume-next`. In it, these hold the specs of this change:

- `flume:test`: `the_profile_counts_its_reads`, `the_border_is_read_before_the_rows`, `the_kept_events_are_those_of_the_tables`, `the_tables_give_what_the_events_mean`, `a_place_reads_as_places_gives_it`, `a_store_is_read_once_while_it_is_open`, `a_read_with_a_cloud_gives_what_a_read_from_nothing_gives`, `the_store_of_the_host_gives_the_computers_own_records_after_a_number`, `a_heard_overview_answers_a_settle`, `an_overview_from_before_a_submit_is_not_heard`, `one_settle_costs_the_same_among_20_places_and_200`, `the_ninth_restart_reads_no_more_old_rows_than_the_first`.
- `core:test`: `a_place_that_did_not_move_is_read_by_its_count`, `an_exit_forgets_the_last_known_state`.
- `fakes:test`: `the_fake_queue_counts_what_it_is_asked`.
- `conformance:test`: `the_engine_passes_its_scenarios`, `the_fake_merge_queue_passes_the_merge_queue_scenarios`.

## OpenSpec

- `openspec instructions apply --json`: 21 of 21 tasks done. The ticks are the apply stage's; this stage ran none of their checks again.
- `openspec validate --strict`: valid.

## The requirements

Each test and scenario that the specs name exists, and asserts what its scenario says.

| Spec | What the reading found |
|---|---|
| `drive-store-profile` | Met. `Kept::refresh` (`crates/flume/src/profiles/drive/kept.rs`) reads the heads first, asks for rows only where one moved, and keeps an event only up to the border. A number is the log's `seq_num.global`. `rule_of` is the one list that the index and the materializers read. No read of the profile queries a table outside its tests |
| `settling` | Met. `read_branch` (`crates/flume-core/src/submit.rs`) takes what was heard, asks for a place with something submitted, and asks nothing else. `read_unsubmitted` reads each repository once. `AgentOn::state` is the one place that asks the terminal, and `still_ends` reads anew before an end. The proof compares whole logs of calls and all counts between 20 and 200 places |
| `stage-runs` | Met. `base_count` takes `last_known` of each other place, unknown counts as running, and `forget` drops it at the exit |
| `merge-queue-profile` | Met. `ask::heard` gives nothing where the subscription does not follow the folder or the folder is marked. A submit, a take, a withdrawal, an open and a close mark it at their start and at their end |
| `seam-contracts` | Met. `heard`, `event_count` and `record_count` have their defaults, and the stores that wrap another forward the counts |
| `seam-fakes` | Met. A read of what was heard is logged apart, and asks only where the base's records moved |

The requirement "An overview from before flume's own ask is not heard" also names a push again. The merge queue seam has no such ask today, so nothing is left unmarked, and the clause binds one that comes later.

## The claims

- `a-settle-reads-only-the-places-where-something-is-pending@a367cdbfc901`: fits.
- `each-place-is-a-state-machine-built-from-its-events@e63886092771` and `flume-reads-sluices-records-on-sluice-hosts-socket@fc1d9d42ad23`: the work departs from a sentence of each, as `design.md` says. The new versions, `ba6c04417d9b` and `eccdfb5ec9f4`, are proposed in Boom and wait for the person.

## The second check, of the kept history

Read against `a-settle-reads-only-the-places-where-something-is-pending@a367cdbfc901`, `flume-host-decides-each-places-events-in-turn@c057441ea2f6` and `no-crate-keeps-state-or-outlives-its-call@0d4a60ac6bb9`. The first two hold for what this change does. The third binds weir's crates alone: the kept events are flume's, in flume host's memory, and weir keeps none of them. This check read the code of weir at `959b478c` and of LiveStore at `edeedc8`. No test ran.

### What could make the kept events wrong

| Case | What the code does |
|---|---|
| Another process writes to the store | It cannot. The store's folder has one `leader.lock`, held until the shut, and every caller's commit goes through that leader |
| Another writer of the same process, as a place's queue | The leader writes its log, then publishes its heads, and weir's commit returns after both. The next read sees another head |
| A rebase | It moves only numbers past `upstream_head`, in one write of the log. Those are never kept. A rebase also moves the border, so the next read reads again |
| A store opened again | `LiveStoreDrive` is a new value and keeps nothing. A restored history is judged before the opening returns |
| The cloud's object is another one | weir has LiveStore shut the store and clear nothing |
| A read that panics | It lost the event for as long as the store stayed open, since the border passed the event before it was kept. Mended here, with `a_read_that_panics_loses_no_event` |

`HeldStates` outlives an opening of a drive's store and knows a place by the count of its events alone, as it did before this change. A store put back from a backup under a running flume host, which then grew to the same count, would read as the old place. Nothing here makes that likelier.

Mended too: `held_here` took a copy of all of a place's records at each call. It now reads the registration that the computer's own store gave, by its count.

### What still goes over a whole history

None of these reads an old row of the log again. All but the first go over events or facts in memory. They are for the agent of `what-is-heard-goes-to-the-place-that-it-names`, the heaviest first.

| Where | What it goes over, and when |
|---|---|
| `livestore.rs:1595`, `OFFERS_AND_TAKES` | SQLite scans the table `place_events` whole, which has no index on `name`, at each commit that changes that table, in each drive whose offers are followed |
| `joined.rs:882` with `joined.rs:453` | The place's state is built from all its events, and each text that they name is read from disk again, at each new event of the place. Design 9 leaves the build so |
| `queues.rs:142`, `answered`, through `queues.rs:61` | Each request to a place copies all its events of both stores and writes each as JSON, to find those of one cause |
| `queues.rs:182` with `queues.rs:274` | Each event of any place wakes every open act of the drive, and each builds an engine and asks for its place |
| `kept.rs:502` | The facts of a place are folded from all its events at the first read after each new one, a commit's guard among those reads |
| `deliveries.rs:338` and `deliveries.rs:391` | Each new delivery event copies every delivery event of the store, and what is owed is worked out from all of them, again at each new second |
| `livestore.rs:752`, `774`, `847`, `858`, `870`, `948` | Every control, request to merge or offer of the store is folded at each look, and at each commit of an answer, a status, a take or a decline |
| `merge_requests.rs:289`, `offers.rs:155`, `launch_ids.rs:110`, `notes.rs:575`, `resident.rs:1599` | The facts of every place that the drive ever held are copied, to find one launch or to write the stores' document. The first does so once for each open request |
| `merge_requests.rs:499`, `question_moves.rs:224` | A copy of one place's events or records, at each look at its request or move |
| `repositories.rs:210` | A copy of every event of no place, at each ask that gives repositories |

`settle.rs:644`, `base.rs:99` and the other callers of `every_held` go over every place at each settle by two counts for each, and take no event of one that did not move.

### Which test to look at first

`a_read_with_a_cloud_gives_what_a_read_from_nothing_gives`: it alone holds the border against a real rebase. Then `one_settle_costs_the_same_among_20_places_and_200`, then `a_read_that_panics_loses_no_event`.
