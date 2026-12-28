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
