# Tasks

`<base>` is the branch that this place was cut from. Each task has a check of its own, and the whole gate runs once, at verify. A check that names a test passes only where that test ran, since cargo also passes where a name fits no test.

## 1. The ground

- [ ] 1.1 weir's crates in `Cargo.toml`, `Cargo.lock` and `nix/packages/git-crates.nix` stand at one revision of weir's main that holds weir's change `weir-builds-each-checker-of-an-events-form-once`, and the comment over them says so. Where weir's main lacks it, stop: every task waits on it. Check: `sluice exec <base> -- moon run events:schema-generated`.
- [ ] 1.2 The drive store's profile counts the rows that it reads from its log, those of them that it read before, the events that it checks and the events that it gives out, and a test can read each count. Check: `sluice exec <base> -- moon run flume:test-files -- the_profile_counts_its_reads`, a new test.

## 2. The kept events

- [ ] 2.1 `LiveStoreDrive` keeps the checked events of its log up to the border with their log numbers, reads the border before the rows, and gives the events after the border without keeping them (design 1 and 2). Check: `sluice exec <base> -- moon run flume:test-files -- the_border_is_read_before_the_rows`, a new unit test.
- [ ] 2.2 Each place's events are found by one list of rules that the materializers read too, an event that names its run alone among them (design 3). Check: `sluice exec <base> -- moon run flume:test-files -- the_kept_events_are_those_of_the_tables`, a new test over the store of a drive and the store of the host.
- [ ] 2.3 `events_of`, `places`, `places_of`, `place` and `unanswered` answer from the kept events and those after them, and so do the places that a commit is held against. The test `some_places_are_read_in_the_queries_of_one` goes with its requirement. Check: `sluice exec <base> -- moon run flume:test-files -- the_tables_give_what_the_events_mean`.
- [ ] 2.4 `controls`, `offers`, `launches` and `deliveries` answer from them too, each with the events that it gave before: the offers, the controls and the launches up to the border, the deliveries past it. Check: `sluice exec <base> -- moon run flume:test-files -- the_profile_`, whose filter runs the tests of those reads.
- [ ] 2.5 `registered`, `registered_at`, `records_of` and `own_records` of the store of the host answer from them, `own_records` by the log's numbers. Check: `sluice exec <base> -- moon run flume:test-files -- the_store_of_the_host_gives_the_computers_own_records_after_a_number`.
- [ ] 2.6 A read queries the log only where its head or its border moved or a commit ended since the last read, so a store with nothing new costs no row for any count of places. Check: `sluice exec <base> -- moon run flume:test-files -- a_store_is_read_once_while_it_is_open`, a new test.
- [ ] 2.7 With weir's fake cloud, each read equals a read from nothing, while an event of ours waits, once another computer's stands before it, and once ours is confirmed. Check: `sluice exec <base> -- moon run flume:test-files -- a_read_with_a_cloud_gives_what_a_read_from_nothing_gives`, a new test.
- [ ] 2.8 The seams of the two stores give the count of a place's events, and `state_of` takes the events only where a count moved, so `on_branch` in `crates/flume-core/src/base.rs`, the first place to look, copies no event of a place that did not move (design 4). Check: `sluice exec <base> -- moon run core:test-files -- a_place_that_did_not_move_is_read_by_its_count`, a new unit test.

## 3. The terminal

- [ ] 3.1 `Watches` keeps each start's last known state from each reading of a terminal, and the start's exit forgets it (design 5). Check: `sluice exec <base> -- moon run core:test-files -- an_exit_forgets_the_last_known_state`, a new unit test.
- [ ] 3.2 A settle's base count takes the settled place's own reading and each other agent's last known state, and status goes on reading each agent. The engine scenario "clues: a base's count takes each other agent's last known state" is new. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_engine_passes_its_scenarios`.
- [ ] 3.3 One settle asks the terminal once of its own agent, again after an act on it, and anew before it ends it (design 6). The engine scenario "settle: a settle asks the terminal once of its place's agent, and anew before it ends it" is new. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_engine_passes_its_scenarios`.

## 4. The merge queue

- [ ] 4.1 The merge queue seam has `heard`, which hears nothing by default. The fake hears its records unless told not to, and logs what was heard apart from each ask. Check: `sluice exec <base> -- moon run fakes:test-files -- the_fake_queue_counts_what_it_is_asked`, a new unit test.
- [ ] 4.2 The seam's scenario "merge queue: what was heard of a branch is what read-submission gives" is new and passes over the fake. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_fake_merge_queue_passes_the_merge_queue_scenarios`.
- [ ] 4.3 The sluice profile's subscription hands each overview to the memory of the folder, and `heard`, `read-entry` and `read-taken` answer from it with one `status` for each version of a base (design 7). Check: `sluice exec <base> -- moon run flume:test-files -- a_heard_overview_answers_a_settle`, a new unit test.
- [ ] 4.4 Each of flume's own asks that changes a queue marks the folder, and an overview from before it is not heard. Check: `sluice exec <base> -- moon run flume:test-files -- an_overview_from_before_a_submit_is_not_heard`, a new unit test.
- [ ] 4.5 A settle of a place with nothing submitted asks nothing, and a settle that names no place reads each repository once for such places (design 8). The engine scenario "submit: a place with nothing submitted asks the merge queue nothing" is new. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_engine_passes_its_scenarios`.
- [ ] 4.6 A settle of a submitted place reads what was heard, and asks as now where nothing is. The engine scenario "submit: a submitted place reads what was heard, and asks where nothing is" is new. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_engine_passes_its_scenarios`.
- [ ] 4.7 The records are read before the inbox, and the inbox is asked only where an outcome can wait (design 9). The engine scenario "submit: an open submission's inbox is asked where an outcome can wait" is new, and the one that counts the inboxes of an open submission counts them so. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_engine_passes_its_scenarios`.

## 5. The proof of one settle

- [ ] 5.1 Over the real stores and the fakes, in a repository of 700 branches, one settle of one place reads the new rows alone, asks the terminal once and the merge queue at most once, and its counts and logs of calls are the same with 20 places and with 200, for a place at work, a submitted one and a base place (design 10). Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end one_settle_costs_the_same_among_20_places_and_200`, a new test.
- [ ] 5.2 Over the same stores, each of nine restarts of one stage reads no row that was read before, the ninth as the first (design 10). Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end the_ninth_restart_reads_no_more_old_rows_than_the_first`, a new test.
