# Tasks

Each task names the narrowest check that shows it done, run as written. Each new scenario cites the statement's clauses it holds, as the suite's others do. The engine's scenarios stand in `crates/flume-conformance/src/engine/late_opens.rs`. The verify stage runs the repository's whole checks once.

## 1. The seams

- [ ] 1.1 `StartHeld` in `crates/flume-seams/src/held.rs` gains `unanswered`, left out of the JSON while unset, and every literal of it in the workspace sets it (design 6). Check: `devenv shell -- cargo test -p flume-seams a_start_whose_open_went_unanswered_round_trips`.
- [ ] 1.2 `EndOf::Outlives` and `EndKey::Outlives` stand in `held.rs`, with their form in `END_KEY_FORMS` and their words in `crates/flume-core/src/ends.rs`, and every match on either in the workspace takes them (design 9). Check: `devenv shell -- cargo test -p flume-seams an_outlives_end_reads_back`.
- [ ] 1.3 A key `outlives/…` in another form is refused naming the forms. Check: `devenv shell -- cargo test -p flume-seams a_key_in_another_form_is_refused`.
- [ ] 1.4 `Opened::Unanswered` stands in `crates/flume-seams/src/terminal.rs`, its doc comment and `Terminal`'s `open`, `run`, `state`, `close` and `watch` saying what each answers after it (design 1). Every match on `Opened` in the workspace takes it, and none gives it as a refusal. Check: `sluice exec <base> -- cargo check --workspace --all-targets`.

## 2. The fake terminal

- [ ] 2.1 The fake terminal in `crates/flume-fakes/src/terminal.rs` scripts an open and a run with no answer, and then what was made with no program, the agent in a state, or nothing left, as the seam-fakes delta gives. Check: `devenv shell -- cargo test -p flume-fakes the_fake_terminal_scripts_an_open_with_no_answer`.
- [ ] 2.2 The terminal seam's scenario `terminal: an open with no answer is unanswered and answers for what it left` stands in `crates/flume-conformance/src/seams/terminal.rs`; its harness gives no such open where the terminal cannot be scripted so. Check: `devenv shell -- cargo test -p flume-conformance --test seams the_fake_terminal_passes_the_terminal_scenarios`.

## 3. The core

Each task here adds the scenarios it names, and its check runs the engine's scenarios as one test.

- [ ] 3.1 `open` in `crates/flume-core/src/start.rs` writes `unanswered` and closes the stage never begun in the terminal's words; `Start::Unanswered` reaches each caller of `start_stage` in those words; `life_now` in `observe.rs` reads the start from its watch (design 6). Scenarios: `late opens: an open with no answer reads unknown and holds its room`, `late opens: an unanswered open is still unknown after flume host comes back` and `late opens: an unanswered start ends once the terminal answers that nothing runs`. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [ ] 3.2 `begun_after` passes over an unanswered start, and `end_never_begun` ends what its open left once quiet, one with nothing but its shell among it (design 7). Scenarios: `late opens: a workspace that comes up late is found and closed` and `late opens: an agent that starts late is counted and stopped once quiet`. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [ ] 3.3 `holding` refuses a start of a stage any session of which has an unanswered start that is not exited, and `end_copies` reads unanswered starts (design 7 and 8). Scenario: `late opens: a statechart opens no other try of a stage beside an unanswered start`. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [ ] 3.4 A retry, a stop, a drop and a done are refused, forced or not, before they write, while the start is unread, and end what was found once quiet or forced (design 8). Scenarios: `late opens: no act goes past a start the terminal has not answered for`, which also stops the place and asks done of it, and `late opens: a retry ends a late agent only once quiet or forced`. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [ ] 3.5 `open_run` fails the stage in the terminal's words and keeps the start, a settle closes a late run once found, and `end_left` in `chart.rs` writes no exit for it (design 6 and 8). Scenario: `late opens: a command's late run is ended before another runs`. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [ ] 3.6 The settle records one `outlives` end for each start closed never begun whose agent stayed not quiet or unread for its stage's working limit, delivered to the place's recipients as each end is (design 9). Scenarios: `late opens: a late agent that never goes quiet is said once and not ended` and `late opens: a terminal that never answers is said once`. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 4. herdr

- [ ] 4.1 The reading of a process's environment for a start's secret stands in one module of `crates/flume/src` that `host/hold.rs` and the terminal profiles use, and compares by the secret or by its digest (design 3). The unit test `a_process_is_told_by_its_secrets_digest` reads a child process given the secret, one given another, and one that has ended. Check: `devenv shell -- cargo test -p flume --lib a_process_is_told_by_its_secrets_digest`.
- [ ] 4.2 The herdr profile writes the start's record before the first making call, and its `open` and `run` answer unanswered at the first call with no answer, asking nothing more (design 1 and 2). Check: `devenv shell -- cargo test -p flume --lib an_open_herdr_does_not_answer_is_unanswered_and_keeps_its_record`.
- [ ] 4.3 An open whose herdr never ran stays refused and leaves no record. Check: `devenv shell -- cargo test -p flume --lib an_open_that_never_ran_herdr_is_refused`.
- [ ] 4.4 `found` finds a late workspace's pane by the start's secret, and records its tab and its workspace (design 3). Check: `devenv shell -- cargo test -p flume --lib a_workspace_that_came_up_late_is_found_by_its_starts_secret`.
- [ ] 4.5 `found` finds a late agent by its herdr name. Check: `devenv shell -- cargo test -p flume --lib an_agent_that_started_late_is_found_by_its_name`.
- [ ] 4.6 A profile made again over the same records finds what the open left, and no record holds the secret. Check: `devenv shell -- cargo test -p flume --lib an_unanswered_opens_record_is_found_by_another_profile`.
- [ ] 4.7 The watch hears the start gone only on two empty answered reads a bound apart, or where no server listens (design 5). Check: `devenv shell -- cargo test -p flume --lib nothing_left_is_heard_only_on_two_reads_a_bound_apart`.
- [ ] 4.8 An unanswered read, or a pane of the base's workspace whose process cannot be read, leaves the watch out of reach. Check: `devenv shell -- cargo test -p flume --lib an_unread_pane_or_an_unanswered_read_is_never_nothing_left`.
- [ ] 4.9 The tools test in `crates/flume/tests/profiles/tools/terminal_herdr.rs` freezes the pinned herdr through an open and finds what came up. Check: `devenv shell -- env CARGO_TARGET_DIR=target/tools cargo test -p flume --features tools --test tools herdr_finds_what_an_unanswered_open_left`.

## 5. Rex

- [ ] 5.1 The Rex profile's `open` and `run` answer unanswered at the first call with no answer, asking nothing more, and its record holds the secret's digest (design 1, 2 and 4). Check: `devenv shell -- cargo test -p flume --lib an_open_rex_does_not_answer_is_unanswered_and_keeps_its_record`.
- [ ] 5.2 The Rex profile's `Call` tells a call past its bound from one that never ran, and an open whose Rex never ran stays refused and leaves no record. Check: `devenv shell -- cargo test -p flume --lib an_open_that_never_ran_rex_is_refused`.
- [ ] 5.3 The profile finds a late block by its label and records its window and its Rex session (design 4). Check: `devenv shell -- cargo test -p flume --lib a_block_that_came_up_late_is_found_by_its_label`.
- [ ] 5.4 Its watch hears the start gone only on two empty answered reads a bound apart, or where no server listens (design 5). Check: `devenv shell -- cargo test -p flume --lib rex_hears_nothing_left_only_on_two_reads_a_bound_apart`.

## 6. The site

- [ ] 6.1 `guides/places-and-herdr.mdx` says what flume does where the terminal does not answer an open, `reference/state.md` gives a start's `unanswered` and the end `outlives`, and `guides/callers-and-holds.md` gives the end's key and what clears it. Check: `sluice exec <base> -- moon run site:build`.
