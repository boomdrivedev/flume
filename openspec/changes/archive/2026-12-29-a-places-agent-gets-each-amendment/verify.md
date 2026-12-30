# Verification

The work was read at `1165557`, the head of `change/a-places-agent-gets-each-amendment`, against `bolt/flume-next`. By reading, it holds each requirement of this change. No test of it was run in this stage.

## Checks

- `sluice exec bolt/flume-next`, run once at `1165557`: exit 0, 32 tasks passed and recorded. They are the static layer and OpenSpec's: format and clippy of each crate over all targets, the typechecks, the generated Rust of the store and of the socket against the pinned schemas, the fence, the commits' subjects and `root:openspec` (94 specs valid). This gate holds no test.
- **Owed: the whole tests, on the bolt's newest head, on the Mac Studio.** By the person's word that boomdrive-ops passed on, no agent runs a test on this computer. The apply stage's tasks are ticked as written under the same word. So the tests of this change have been compiled and linted here, and this stage knows of no run of them. Owed are those of `events`, `host-socket`, `seams`, `core`, `conformance` and `flume`, and `check-tools`. The site's build is owed too.
- `openspec instructions apply`: 27 of 27 tasks done.
- `openspec validate a-places-agent-gets-each-amendment --strict`: valid.
- Each test that the specs and the tasks name stands in `crates/`, and the 39 scenarios `amendments: …` of the specs are the 39 of the suite, word for word.

## Requirements

| Specs | Code | Tests |
|---|---|---|
| amendments: keeping, once, refusals, `not_kept`, a store that is behind | `flume-core/src/amendments.rs` (`amend`, `unfit`), `machine/asks/requests.rs` (`Amend`) | `each_amendment_is_kept_with_its_place`, `an_amendment_with_a_secret_or_a_path_is_refused_and_nothing_is_written` |
| amendments: a running agent, several sessions, the receipt | `amendments.rs` (`settle_amendments`, `record_amendments`, `receive_confirmed`, `told_run`), `batch.rs`, `deliveries.rs` | `a_running_agent_gets_each_amendment`, `each_session_gets_its_own_amendment`, `an_agent_has_an_amendment_once_it_confirmed` |
| amendments: later prompts, resumes, answers; hibernation | `start.rs`, `prompt.rs`, `open_sessions.rs` (`handed_words`), `ends.rs`, `batch.rs` (`batch_pending`) | `each_later_agent_starts_with_the_amendments`, `a_resume_carries_what_its_session_lacks`, `an_amendment_answers_and_resumes_nothing` |
| amendments: the submission and the queue; settling | `machine/asks/merges.rs`, `machine/asks/runs/ends.rs`, `submit.rs`, `amendments.rs` (`holds_the_end`, `owed`) | `work_waits_for_an_agent_to_have_each_amendment`, `queued_work_keeps_an_amendment` |
| stage-runs: the bounded wait for a confirm | `end.rs`, `amendments.rs` (`awaits_confirm`) | `a_delivered_stage_waits_for_an_amendments_confirm` |
| statechart-kinds: the one retry after a run's end | `chart.rs` (`over`, `works`), `acts.rs` (`retry_due`), `machine/asks/charts.rs` | `a_run_that_ended_takes_one_retry_for_an_amendment` |
| amendments: status; place-status | `status.rs`, `message.rs` (`left_at_places`), `flume/src/commands/print.rs` | `status_gives_each_amendment`, `the_amendments_of_a_place_are_printed` |
| command-line | `flume/src/commands/amend.rs`, `commands/mod.rs`, `flume-events/src/places.rs` | the four of `end_to_end/amendments.rs`, `an_amendment_past_its_form_is_refused_at_the_command`, `the_fold_keeps_each_amendment_whole_in_order` |
| host-socket; amendments: logs | `flume/src/host/amendments.rs`, `host/socket.rs` | the ten of `end_to_end/cloud_amendments.rs` |
| host-socket-schema, drive-store-schema | the pin at `71788b416dba`, the generated Rust | `the_pinned_socket_holds_the_amendment_and_its_answer`, `the_store_and_the_socket_hold_one_form_of_an_amendment`, `the_pinned_store_holds_the_amendments_events`, `an_amendment_and_its_receipts_fold` |
| place-decisions, clause-coverage | `flume-seams/src/homes.rs`, `flume-conformance/src/engine/selected.rs` | `each_fact_of_a_place_has_one_home`, `the_suites_selections_are_held_to_the_definition` |

## Where a test holds less than its scenario

Neither is a fault in the behavior as read.

- "A store that is behind" says that the place's next stage starts. Its test has the store take version 10 again before the place goes on, and reads that a fix of one stage is submitted.
- That a person's answer says queued work can land without the amendment is held in status (`waits_for` as `merge_queue`), whose words the answer prints. No test reads the printed answer of a queued place.

## Before it lands

The cloud of each drive that a computer serves reads `v10.Amendments` before this Flume runs there. An older one closes the account's socket with `1008`. Ops hold that order.
