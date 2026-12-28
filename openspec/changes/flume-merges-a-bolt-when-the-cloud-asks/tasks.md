# Tasks

`<base>` is the branch that the place was cut from. Run one `sluice exec` at a time. A check that names a test passes only where that test ran, since cargo also passes where a name fits none. A test that fails while the computer is busy runs once more, alone.

Commit each task as its code runs and its check passes, so that the playground can take group 2 before the last checks end. No code, comment, command or test name speaks of a bolt: it is a base place.

## 1. The fold and the seams

- [x] 1.1 `crates/flume-events/src/merges.rs` holds `MergeStatusFacts`, `MergeRequestFacts` and `MergeRequests` with `of`, `apply` and `admit`, by the tables of decision 1, and the constructors of the three events. Its unit test `a_merge_request_folds_by_its_number` walks each row of that table, and `a_status_is_admitted_once` the guard. Check: `sluice exec <base> -- moon run events:test-files -- merges::`.
- [x] 1.2 `DriveStore::merge_requests()` stands in `crates/flume-seams/src/drive.rs`; the fake drive store gives it, holds its commits by `MergeRequests::admit`, and can refuse each `v9.MergeStatusChanged` as it refuses other events; each wrapper forwards it. The drive store scenarios `merge_requests_and_their_statuses` and `a_status_of_a_merge_request_is_taken_once` stand in `crates/flume-conformance/src/seams/drive.rs`. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_fake_drive_store_passes_the_drive_store_scenarios`.
- [x] 1.3 `MergeQueue::withdraw` and `Withdrawal` stand in `crates/flume-seams/src/merge_queue.rs` with the default that refuses. Check: `sluice exec <base> -- moon run seams:test-files -- a_merge_queue_that_keeps_the_seams_default_withdraws_nothing`.
- [x] 1.4 The fake merge queue withdraws an entry, logs `withdraw #<id> of <base>`, and can be told to answer *asked* until a test lets the entry go. The two scenarios of `seam-contracts`' "The merge queue's withdraw" stand in `merge_queue::scenarios()`, citing 203, so the sluice profile runs them too in the tools layer. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance the_fake_merge_queue_passes_the_merge_queue_scenarios`.

## 2. The act

- [x] 2.1 The base place's part of `retry_answering` is one function that tells *submitted*, *refused* and *not known* apart, as decision 2 has it, and `flume retry --submission` answers as before. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance base_places`, adding to `crates/flume-conformance/tests/conformance/engine.rs` a module `base_places` that runs `engine::base_places::scenarios()` where none runs them by that name.
- [x] 2.2 `Engine::answer_merges` does an open request, and `MergeStatusSaid` writes its status in the place's turn. `crates/flume-conformance/src/engine/merge_requests.rs` holds the scenarios of `merge-requests`' first five requirements, each run by the function that the spec names; `engine/mod.rs`, `suite.rs` and a module `merge_requests` of `tests/conformance/engine.rs` take them in. Each scenario cites 203. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance merge_requests`.
- [x] 2.3 `answer_merges` says how a queued request ended, with the scenarios `a_queued_request_lands`, `a_fix_moves_the_branch_of_a_queued_request` and `a_request_past_its_fixes_bound`. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance merge_requests`.
- [x] 2.4 `answer_merges` takes a request back, with the seven scenarios of `merge-requests`' four requirements on a cancel. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance merge_requests`.
- [x] 2.5 The module comments of `base.rs`, `submit.rs` and `engine/base_places.rs`, and the Purpose of `openspec/specs/base-places/spec.md`, say that a base place is submitted on its caller's ask, a retry or a request to merge. Check: `sluice exec <base> -- check-openspec`.
- [x] 2.6 A request whose submission was made and decided before its status was written submits nothing more, and is said as it ended: each ask's `v10.RetryRequested` names its request as its cause, as decision 2 has it. The scenarios `a_request_decided_before_its_status` and `a_request_mended_before_its_status` hold it. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance merge_requests`.

## 3. The profiles

- [x] 3.1 The livestore profile holds the table `merge_requests` and its three materializers, `merge_requests()` read as decision 4 says, and the guard in `commit`. The tests `the_profile_gives_the_merge_requests_in_the_stores_order` and `a_repeated_status_of_a_merge_request_commits_nothing` stand in `crates/flume/tests/profiles/drive_livestore.rs`. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end drive_livestore`.
- [x] 3.2 The profile gives `follow_merge_requests()`, a `MergeRequestsWait` re-exported by `crates/flume/src/profiles.rs`. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end a_merge_request_committed_wakes_the_wait_on_them`.
- [x] 3.3 The names of the three events are constants from their generated types, and the test of the selections holds them. Check: `sluice exec <base> -- moon run flume:test-files -- --lib the_profiles_selections_are_held_to_the_definition`.
- [x] 3.4 The sluice profile withdraws as decision 3 says, with the unit tests `a_withdraw_is_asked_of_sluice_host_on_its_socket` and `a_withdraw_sluice_refuses_is_read_from_its_record` over `StandInHost`. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_withdraw_`.

## 4. flume host

- [x] 4.1 `DriveLead` does the requests of each open store in `run_once` after the controls, takes the wait on them, says a wait that it could not take once, and says each refusal as it says a control's. The unit test `a_merge_request_the_store_holds_wakes_the_lead` follows `a_control_the_store_holds_wakes_the_lead`. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_merge_request_the_store_holds_wakes_the_lead`.
- [x] 4.2 A `read` ask does no request. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_read_of_every_place_does_no_merge_request`.
- [x] 4.3 The stores' document gives `merge_requests` for each open store, and the socket's client reads them from it. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_read_gives_the_stores_document`.
- [x] 4.4 The test of a lead whose core panics counts the panic of the requests to merge beside those of the moves and the controls. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_panic_in_the_lead_is_said_and_the_lead_goes_on`.

## 5. The command and the pages

- [x] 5.1 `flume merge` stands as `command-line`'s delta and decision 5 say, asked of flume host as each command that writes is, with `Answer::Merge` in both printed forms. The end-to-end test is in `crates/flume/tests/end_to_end/commands.rs`. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end a_merge_is_asked_for_and_taken_back_through_flume_host`.
- [x] 5.2 The help of `flume merge` says its words. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end each_commands_help_says_its_words`.
- [x] 5.3 `site/src/content/docs/reference/commands.md` has a section on `flume merge`, with the statuses and what each asks of the caller, and `merge_requests` in the stores' document at `flume host`'s `read` and at `flume store`. `guides/merge-queue.md` says how a base place's merge is asked for and taken back. Check: `sluice exec <base> -- site-build`.

## 6. The lint of what changed

- [x] 6.1 The two crates that hold the most of it are clean under clippy with every target. Check: `sluice exec <base> -- moon run core:lint flume:lint`.
- [x] 6.2 The four crates of the events, the seams, the fakes and the suite are clean too. Check: `sluice exec <base> -- moon run events:lint seams:lint fakes:lint conformance:lint`.
- [x] 6.3 No citation of the new scenarios is missing or unknown. Check: `sluice exec <base> -- moon run conformance:test-files -- --test conformance suite::`.
- [ ] 6.4 The crates that group 2's last task and 4.4 change are clean under clippy with every target. Check: `sluice exec <base> -- moon run core:lint conformance:lint flume:lint`.
