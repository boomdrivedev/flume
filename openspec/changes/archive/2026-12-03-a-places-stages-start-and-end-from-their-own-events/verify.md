# Verify: a-places-stages-start-and-end-from-their-own-events

Verified on `change/a-places-stages-start-and-end-from-their-own-events` at `5b47f6fd`, against its base `main` at `6fe7e0d1`, which the branch holds.

**Verdict: archived.** The whole checks pass. OpenSpec reads every task done and the change valid. Every requirement and scenario of the six delta specs is held by the tests it names.

## The whole checks

`sluice exec main`, run once: **passed** (exit 0). sluice ran the checks that the worktree's changes affect since `6fe7e0d` on main: 30 tasks passed, 5 of them replayed from the results sluice holds (`host-socket:lint`, `host-socket:test`, `root:targets`, `root:versions`, `seams:format`). sluice found no recorded result for `core:test`, so it ran `core:test` again itself. sluice recorded 25 results under their keys for `5b47f6f`.

- `events:test`, `seams:test` (142), `host-socket:test`, `core:test` (100), `fakes:test` (70).
- `conformance:test`, among them `the_engine_passes_its_scenarios`, `the_drive_store_agrees_with_status` and `the_fake_drive_store_passes_the_drive_store_scenarios`. `conformance:coverage`.
- `flume:test`: 441 unit tests of the library, `commands` (19), `profiles` (227, among them every `drive_livestore` test and `the_drive_store_profile_passes_the_drive_store_scenarios`) and the rest.
- `flume:tools`: 152 of 152, among them `walkthroughs::a_fixs_store_agrees_with_status_as_it_lands` and `terminal_herdr::a_startups_setup_is_given_by_status_while_its_server_runs`.
- `flume:lint`, which builds the check-live target `live`. Every crate's format and lint.
- `plugin-claude:test`, `nix:typecheck`, `nix:test`, `site:install`, `site:build`, `root:format`, `root:changes`, `root:targets` and `root:versions`.

## OpenSpec

- `openspec instructions apply --change a-places-stages-start-and-end-from-their-own-events --json`: `state: all_done`. All 36 tasks, 1.1 to 6.6, are ticked.
- `openspec validate a-places-stages-start-and-end-from-their-own-events --strict`: "Change 'a-places-stages-start-and-end-from-their-own-events' is valid".

## The specs against the work

| Spec | Scenario | Test |
|---|---|---|
| drive-store-schema | A place's events and their permission | `schema::version_one_holds_each_event_with_its_permission` |
| drive-store-schema | A launch's facts; An end's facts | `examples::place_launched_holds_the_launchs_facts_alone`, `place_ended_holds_the_works_end` |
| drive-store-schema | A run's start; A run's end | `examples::stage_started_holds_the_runs_start` (a version 4 id and run 0 refused), `stage_ended_holds_the_runs_end` (`stuck` and a `place` refused) |
| drive-store-profile | Each event of a place | `drive_livestore::the_tables_give_what_the_events_mean` |
| drive-store-profile | A launch committed twice | `drive_livestore::a_repeated_launch_commits_nothing` |
| drive-store-profile | An end of a run committed twice | `drive_livestore::a_repeated_end_of_a_run_commits_nothing`: the end alone twice, the second with another outcome, then end 3, refused naming the run, one `v1.StageEnded` in the event log |
| drive-stores | No flume host | `commands::store_with_no_flume_host_is_refused` |
| drive-stores | One stage's change; Nothing differs; A restart; A question asked | engine scenarios `one_stages_change`, `nothing_differs`, `a_restart_commits_nothing`, `a_stop_short_asked_and_answered`; units `a_stages_change_makes_no_event`, `a_stop_short_makes_its_question_alone` |
| drive-stores | A place the store does not hold | `drive::tests::the_lead_makes_nothing_for_a_place_the_store_lacks` |
| drive-stores | A delivered stage and a landing | engine scenario `a_delivery_and_a_landing` |
| drive-stores | Through a place's life over the fakes; on a real host | engine scenario `a_fix_through_its_life`; `walkthroughs::a_fixs_store_agrees_with_status_as_it_lands` |
| drive-stores | A drop repeated | engine scenario `a_drop_commits_before_it_closes` |
| drive-stores | A start; A resume | engine scenarios `a_start_commits_its_run_first` (the run committed before the start's write and the terminal's open, its id a UUID version 7), `a_resume_holds_one_run` |
| drive-stores | A start the store refuses | engine scenario `a_start_the_store_refuses`: the retry answers the store's words, nothing opens, code waits to start, current; the next settle opens its agent and the store holds run 1 |
| drive-stores | A start the store refuses, whichever act started it | engine scenarios `a_launchs_start_the_store_refuses`, `a_fix_rounds_start_the_store_refuses` (its agent holds the merge queue's words), `a_standing_roles_start_the_store_refuses`, `a_sessions_start_the_store_refuses` |
| drive-stores | An end; A run that stops short twice; An end the store refuses | engine scenarios `an_end_commits_first`, `a_run_stops_short_twice`, `an_end_the_store_refuses` |
| drive-stores | A run and an end committed twice; Two settles of one end | seam scenario `a_run_and_an_end_committed_twice`; engine scenario `two_settles_of_one_end` |
| drive-stores | A run skipped and an end of no run | seam scenario `a_run_or_an_end_out_of_turn`, over the fake and over the profile: run 3 after run 1 refused naming the place, `code` and `run 3`; an end of no run refused naming the run; the store still gives the stage with its one run and none of either batch |
| held-state | A launch names the trace; A document written before | engine scenarios `a_launch_names_the_trace` and `a_document_written_before` (`telemetry.rs`) |
| held-state | A written document with runs | `store_state_dir::a_written_document_holds_no_run_or_its_end` |
| held-state | A document read alone | `round_trip::the_documents_form_holds_no_run_or_its_end` |
| held-state | A read joins a stage's runs; An end the store lacks | `joined::a_read_joins_a_stages_runs_from_the_store`, `a_document_with_an_end_the_store_lacks_reads_as_no_place` |
| seam-contracts | A commit read back; A commit refused whole; A place launched twice; A place removed | seam scenarios `a_commit_read_back`, `a_commit_refused_whole`, `a_launch_and_an_end_committed_twice` |
| seam-fakes | An event its schema refuses | `fakes::the_fake_drive_store_refuses_an_event_its_schema_refuses` |

## The claims that wait

The design proposes three claims to Boom. Boom shows each one proposed, with no version accepted: the decision `a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone@dd6e379a9303`, the invariant `a-read-document-gives-no-fact-of-flumes-store-before-its-join@8956c817c43f`, and the new version `flume-host-brings-flumes-store-into-line-with-the-held-state@648ce6c703a5`. Each waits for the person to accept it in Boom.
