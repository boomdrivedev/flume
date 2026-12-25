# Tasks

`<base>` is the branch that this place was cut from. The last task of each group runs the whole gate and the slow walkthroughs, as the design's departures say. Each other task has a check of its own. A check that names a test passes only where that test ran, since cargo also passes where a name fits no test.

## 1. The published forms, weir's queue and the ground

- [ ] 1.1 The `schemas` input of `devenv.yaml` stands at a commit whose stable set holds version 6 of `flume` and version 1 of `flume-host`, and `crates/flume-events/schema/` holds both as the set gives them, with the 73 and the 35 events of the design's lists. Where the set lacks them, stop: this task waits on the cloud. Check: `sluice exec <base> -- moon run events:test-files -- version_6_holds_the_designs_events`, a new test that compares the names and the four shared fields.
- [ ] 1.2 flume-events holds the Rust that weir writes for both schemas, and one enum holds every event of version 6. Check: `sluice exec <base> -- moon run events:schema-generated`.
- [ ] 1.3 The marks of version 6 that a reader may pass over an event are those of the design's list. Check: `sluice exec <base> -- moon run events:test-files -- version_6_marks_only_the_designs_events_skippable`.
- [ ] 1.4 weir's crates are pinned at the version that holds the queue of each thing, `weir-decide` with its types, and `restart_cases` with the four stops, and each need of the design's table is met there. Where one is missing, stop and name it. flume-core gains no async runtime, network client, git or database binding. Check: `sluice exec <base> -- moon run core:test-files -- flume_core_takes_no_runtime_and_no_binding`, which reads `cargo tree -p flume-core -e normal`.
- [ ] 1.5 The store of the host opens with the events of `flume-host` beside version 4's four delivery events. Check: `sluice exec <base> -- moon run flume:test-files -- the_host_store_holds_its_own_schema_and_deliveries`.
- [ ] 1.6 Only the schema `flume-host` types a host path. Check: `sluice exec <base> -- moon run events:test-files -- only_the_host_schema_types_a_path`.
- [ ] 1.7 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

## 2. One writer for every event

- [ ] 2.1 Materials are written once, for the host's user alone, under their fingerprint, through the store seam, its fake and the state directory's profile. A file that holds a secret or an environment value starts with a random line. Check: `sluice exec <base> -- moon run flume:test-files -- a_material_is_written_once_for_its_user_alone`.
- [ ] 2.2 `clean` replaces host paths and secrets in words and says where the whole text is kept. Check: `sluice exec <base> -- moon run core:test-files -- cleaned_words_always_pass_the_writer`, a property test.
- [ ] 2.3 The event writer stands in `crates/flume-core/src/machine/writer.rs` and refuses a host path in an event of a drive, and in an event of the host outside a field for it. Check: `sluice exec <base> -- moon run core:test-files -- machine::writer::tests::path`, which runs `the_writer_refuses_a_path` and `a_host_event_holds_a_path_only_in_its_path_field`, both in the module `path`.
- [ ] 2.4 It refuses a secret, and no refusal repeats the value. A revision, an id and a fingerprint pass. Check: `sluice exec <base> -- moon run core:test-files -- the_writer_refuses_a_secret`.
- [ ] 2.5 It answers a repeat with the first turn's events. The fake drive store and the LiveStore profile both give a turn's events by its cause. Check: `sluice exec <base> -- moon run core:test-files -- the_writer_answers_a_repeat_as_the_first`.
- [ ] 2.6 An event goes only to its own store. Check: `sluice exec <base> -- moon run core:test-files -- an_event_goes_only_to_its_own_store`.
- [ ] 2.7 Each caller of a store's `commit` in flume-core and flume goes through the writer: offers, live controls, moves, deliveries, runs, the launch and the end. An ast-grep rule, `.config/ast-grep/rules/one-event-writer.yml`, refuses any other caller, with the tests' own as its one exception. Check: `sluice exec <base> -- moon run root:fence`.
- [ ] 2.8 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

## 3. The home of each fact

- [ ] 3.1 `HOMES` names the home of each of the 321 facts, as the design's table does, each with the change's number and its test. Check: `sluice exec <base> -- moon run core:test-files -- each_fact_of_a_place_has_one_home`.
- [ ] 3.2 The strip of the document and its fill at a read both read `HOMES`, and the document is what it was before for each fact that has not moved. Check: `sluice exec <base> -- moon run core:test-files -- the_document_holds_no_fact_that_moved`.
- [ ] 3.3 One fold gives each event of version 6 its meaning on a place's state. Check: `sluice exec <base> -- moon run core:test-files -- each_event_of_version_6_has_one_meaning`, a new test with one case for each event.
- [ ] 3.4 The LiveStore profile has tables and materializers for the events that this change writes: acts, setup steps, the place's life and the requests. A materializer reads its event alone. Check: `sluice exec <base> -- moon run flume:test-files -- an_act_opens_and_closes_in_the_tables`.
- [ ] 3.5 The fold and the tables agree on any run of events. Check: `sluice exec <base> -- moon run flume:test-files -- the_fold_and_the_tables_agree`, a property test.
- [ ] 3.6 A drive whose store does not speak version 6 is not served, `flume status` says why, and the other drives are served. Check: `sluice exec <base> -- moon run flume:test-files -- a_store_behind_version_6_is_not_served`.
- [ ] 3.7 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

## 4. The function and the queue

- [ ] 4.1 The design's tables of states, requests and acts stand as cases of one test. Each case first runs against today's code; where they differ, the case and the design's table take what today's check does. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine today_answers_each_request_as_the_table_says`.
- [ ] 4.2 `decide` stands with its messages, its answers, its refusals and the states of a place. It decides the launch's making, the drop, the done, the tidy and each act's end. Check: `sluice exec <base> -- moon run core:test-files -- each_request_in_each_state_follows_the_table`, whose cases for the other requests are listed as not yet moved, a list that task 7.3 empties.
- [ ] 4.3 The same state and message give the same answer, and a refusal writes nothing. Check: `sluice exec <base> -- moon run core:test-files -- machine::decide::tests::answers`, the module that holds `the_same_state_and_message_give_the_same_answer` and `a_refused_request_writes_nothing`.
- [ ] 4.4 `crates/flume/src/queues.rs` gives each place one of weir's queues, with the reads before the turn, the writer's checks in it, and the order of its writes: the store of the host first, the drive's last. Check: `sluice exec <base> -- moon run flume:test-files -- two_requests_at_once_are_decided_in_turn`.
- [ ] 4.5 A turn that a stop cut before its last write does not count, and the same request asked again is taken once. Check: `sluice exec <base> -- moon run flume:test-files -- a_turn_cut_before_its_last_write_does_not_count`, which stops Flume after each step of the turn.
- [ ] 4.6 A turn that a store refuses changes nothing. Check: `sluice exec <base> -- moon run flume:test-files -- a_turn_the_store_refuses_changes_nothing`.
- [ ] 4.7 Each kind of act of the design's table runs beside the queue through its seam, with its limit and its look, and records how it ended. Check: `sluice exec <base> -- moon run flume:test-files -- each_act_that_waits_records_how_it_ended`, which makes each kind slow, failed, late and cut by a restart.
- [ ] 4.8 Each write of a place that is still made in the old way runs as a message of the place's queue, so nothing writes a place beside its queue. An ast-grep rule, `.config/ast-grep/rules/one-writer-of-a-place.yml`, lists the modules that still use `Engine::update`. Check: `sluice exec <base> -- moon run root:fence`.
- [ ] 4.9 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

## 5. The four stops, on Flume's own function

- [ ] 5.1 A stop with a request in the queue and no event: the asker is told, and the same request asked again is taken once. Check: `sluice exec <base> -- moon run flume:test-files -- a_stop_with_a_request_in_the_queue`.
- [ ] 5.2 A stop with an act's start written and no call made: the act is looked at and done once. Check: `sluice exec <base> -- moon run flume:test-files -- a_stop_after_the_event_and_before_the_act`, for each kind of act.
- [ ] 5.3 A stop with the call made and no outcome written: the act is not done again, and its end is written. Check: `sluice exec <base> -- moon run flume:test-files -- a_stop_after_the_act_and_before_its_end`, for each kind of act.
- [ ] 5.4 News wakes the place's queue, which looks. A stop with news not read loses none, and its change is written once. Check: `sluice exec <base> -- moon run flume:test-files -- a_stop_with_news_not_read`.
- [ ] 5.5 An event that the cloud orders before a decision's own events changes no act that was done, and repeats none. Check: `sluice exec <base> -- moon run flume:test-files -- an_event_of_the_clouds_before_a_sync_repeats_no_act`.
- [ ] 5.6 Weir's own `restart_cases` pass on Flume's `Decide`, `Records` and `Acts` of a place. Check: `sluice exec <base> -- moon run flume:test-files -- weirs_restart_cases_pass_on_a_place`.
- [ ] 5.7 Each hook that has something to say, and the wrapper of a command's run, finds the place's folder by `FLUME_RECORD` and leaves a message there whether or not flume host answers: both acks, a dialog's opening and end, a refused command, a failed turn, a session's end, the usage windows and an exit code. Check: `sluice exec <base> -- moon run flume:test-files -- a_hook_leaves_its_message_with_no_flume_host`, one case for each.
- [ ] 5.8 flume host commits each message once, at its start those left while it was stopped, and removes it after. One that does not read stays and is named. Check: `sluice exec <base> -- moon run flume:test-files -- a_message_left_while_flume_host_was_stopped_is_committed_at_its_start`.
- [ ] 5.9 A status ask waits until each message that stands when it arrives is committed or refused, and for nothing else. Check: `sluice exec <base> -- moon run flume:test-files -- a_status_ask_takes_in_each_message_that_stands`.
- [ ] 5.10 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

## 6. A place's life is read from its events

- [ ] 6.1 The phase, the time of the removal and of the tidy, the setup's steps, the closing words with their head, and why a close failed are read from the store, and their rows in `HOMES` are turned. The launch and the tidy commit version 6's events. Check: `sluice exec <base> -- moon run flume:test-files -- reads_back_`, which runs the tests that the design's table names for this change.
- [ ] 6.2 The marks of a call in flight or cut off, who makes the place, who takes an answer, why an over place still stands and whom a tidied place waits for are worked out at the read, and their rows are turned. Check: `sluice exec <base> -- moon run core:test-files -- works_out_`.
- [ ] 6.3 A member's move is claimed, taken and answered by its three events, a live control is answered in the turn that does it, and `done_moves` and `done_controls` leave the document. Check: `sluice exec <base> -- moon run core:test-files -- machine::moves::tests`, the module that holds `a_move_is_answered_after_its_act` and `a_control_is_answered_in_the_turn_that_does_it`.
- [ ] 6.4 A core built anew reads each step of a place's life. Check: `sluice exec <base> -- moon run flume:test-files -- a_places_life_reads_back_from_its_events`.
- [ ] 6.5 An outcome that comes after a drop is recorded, and the tidy waits for it. Check: `sluice exec <base> -- moon run core:test-files -- an_outcome_after_a_drop_is_recorded`.
- [ ] 6.6 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

## 7. Every request goes through the function

- [ ] 7.1 The retry, stop, finish, hold, priority, take and a move to a stream are decided in `decide`. `acts.rs`, `room.rs`, `take.rs` and `live_controls.rs` leave the fence's list. Check: `sluice exec <base> -- moon run core:test-files -- machine::requests::tests::callers`, the table's cases of these requests.
- [ ] 7.2 The message, answer, needs, a decision's answer, hibernate and resume are decided there. `agent_acts.rs`, `answer_takes.rs`, `open_sessions.rs`, `question_moves.rs`, `hibernate.rs` and `deliver.rs` leave the list. Check: `sluice exec <base> -- moon run core:test-files -- machine::requests::tests::agents`.
- [ ] 7.3 No case of the table is listed as not yet moved. Check: `sluice exec <base> -- moon run core:test-files -- each_request_in_each_state_follows_the_table`.
- [ ] 7.4 A question whose words name a file keeps its whole text in a material. Check: `sluice exec <base> -- moon run core:test-files -- a_question_with_a_path_keeps_its_whole_text`.
- [ ] 7.5 Each command sends its request with an id to flume host's socket and acts on nothing itself. Check: `sluice exec <base> -- moon run flume:test-files -- a_command_asks_flume_host_and_acts_on_nothing`, one case for each command, run in the test's own process over fakes.
- [ ] 7.6 A command follows its request to its end, says at its limit what still runs, and can be cut off without harm. Check: `sluice exec <base> -- moon run flume:test-files -- a_command_says_what_still_runs`, and for the cut `a_request_goes_on_when_its_command_ends` the same way.
- [ ] 7.7 The socket takes no event of a place. Check: `sluice exec <base> -- moon run flume:test-files -- the_socket_takes_no_event_of_a_place`.
- [ ] 7.8 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.

## 8. Every other change goes through the function

- [ ] 8.1 The launch, a stage's start, the reading of an agent and a stage's end are decided in `decide`: `launch.rs`, `start.rs`, `start_record.rs`, `reading.rs`, `end.rs`, `ends.rs`, `observe.rs`, `unsettled.rs`, `uncarried.rs`, `holds.rs`, `spent.rs`, `live.rs`, `status.rs` and `held.rs` leave the fence's list. Check: `sluice exec <base> -- moon run core:test-files -- machine::runs::tests`.
- [ ] 8.2 A launch commits the place's drive to the store of the host before `PlaceLaunched`, and the registration is taken back after `PlaceTidied` or where no launch followed. Check: `sluice exec <base> -- moon run flume:test-files -- a_places_drive_is_in_the_hosts_store_before_its_launch`.
- [ ] 8.3 flume host learns the drives of its places from the store of the host. Check: `sluice exec <base> -- moon run flume:test-files -- flume_host_opens_the_drive_of_each_registered_place`.
- [ ] 8.4 A start's hold is committed to the store of the host before the terminal starts the program, and its end once the host answers it. Check: `sluice exec <base> -- moon run flume:test-files -- a_starts_hold_is_committed_before_its_program_starts`.
- [ ] 8.5 News starts a made place's first stage that never began. Check: `sluice exec <base> -- moon run core:test-files -- news_starts_a_first_stage_that_never_began`.
- [ ] 8.6 A slow act of one place holds neither its own queue nor another's. Check: `sluice exec <base> -- moon run flume:test-files -- a_slow_act_holds_no_queue`.
- [ ] 8.7 The host's room is given by one queue, and `room.lock` goes. Check: `sluice exec <base> -- moon run flume:test-files -- one_room_is_given_once`.
- [ ] 8.8 A statechart's transitions, rounds, batches and a standing role's checkouts are decided there: `chart.rs`, `round.rs`, `batch.rs`, `standing_role.rs` and `wake.rs` leave the list. Check: `sluice exec <base> -- moon run core:test-files -- machine::charts::tests`.
- [ ] 8.9 Submissions, takes, forecasts and fixes are decided there, and the merge queue's result comes in through the one look that the design names, and is confirmed only once its turn is written. `submit.rs`, `take.rs`, `base.rs` and `fixes.rs` leave the list. Check: `sluice exec <base> -- moon run core:test-files -- machine::merges::tests`.
- [ ] 8.10 The settle, the tidy, the deliveries and telemetry only bring news and read the state: `settle.rs`, `tidy.rs`, `deliveries.rs` and `telemetry.rs` leave the list. Check: `sluice exec <base> -- moon run core:test-files -- a_settle_only_brings_news`, a new test over fakes that count each write of a place.
- [ ] 8.11 `Engine::update`, its loop and the per-place lock are gone, and the fence's rule has no exception but the queue. Check: `sluice exec <base> -- moon run root:fence`.
- [ ] 8.12 The conformance scenarios cite the clauses of the specs as this change leaves them, and none cites one that is gone. Check: `sluice exec <base> -- moon run conformance:coverage`.
- [ ] 8.13 The count of calls to a remote under load is what it was. Check: `sluice exec <base> -- moon run conformance:calls`.
- [ ] 8.14 The README and the site's pages say that a command needs `flume host`, and what a command prints while its request still runs. Check: `sluice exec <base> -- site-build`.
- [ ] 8.15 This group's whole checks pass. Check: `sluice exec <base>`, then `sluice exec <base> -- moon run :#check-tools`.
