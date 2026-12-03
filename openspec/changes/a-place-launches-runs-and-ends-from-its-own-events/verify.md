# Verify

The verify stage of `a-place-launches-runs-and-ends-from-its-own-events`,
on `change/a-place-launches-runs-and-ends-from-its-own-events` at
`1d0738a7`, which merges `main` at `746ead8a` (sluice 0.112.4 in
`devenv.nix`) and nothing else.

**Outcome: not archived.** The whole checks fail: three walkthroughs of
`flume:tools` find a launch refused because flume host has not opened
its store yet. OpenSpec reads every task done and the change valid, and
each requirement and scenario of the delta specs has a test or a
scenario in the tree that holds it. The change goes back to its code
stage.

## The whole checks

`devenv shell -- sluice exec main` ran once, at `1d0738a7`, and exited
1. Of 27 tasks, 26 passed and `flume:tools` failed: 149 passed and 3
failed. sluice recorded 26 results under their keys for `1d0738a`.

The three failures, each in its own words:

```text
---- open::s91_a_stream_under_the_printed_command_beside_one_under_herdr stdout ----
thread 'open::s91_a_stream_under_the_printed_command_beside_one_under_herdr' panicked at crates/flume/tests/profiles/tools/walk.rs:557:9:
flume launch --kind fix --name one --brief fix the parser --stream w refused: {"refused":{"refusal":{"reason":"flume's store flume_local refused the place …/flume-test-s91-97287-24/home/data/flume/places/51312f700fb5/fix--one: flume host refused the ask: flume's store is not open: flume host has not opened it yet"}}}

---- open_sessions::s104_the_time_passing_lets_the_agent_go_and_a_late_answer_starts_a_fresh_one stdout ----
thread 'open_sessions::s104_the_time_passing_lets_the_agent_go_and_a_late_answer_starts_a_fresh_one' panicked at crates/flume/tests/profiles/tools/walk.rs:557:9:
flume launch --kind fix --name one --brief write the notes refused: {"refused":{"refusal":{"reason":"flume's store flume_local refused the place …/flume-test-open-s104-97287-25/home/data/flume/places/8e092c24b704/fix--one: flume host refused the ask: flume's store is not open: flume host has not opened it yet"}}}

---- open_sessions::s105_the_agents_account_spent_within_the_hour_and_a_retry_answers stdout ----
thread 'open_sessions::s105_the_agents_account_spent_within_the_hour_and_a_retry_answers' panicked at crates/flume/tests/profiles/tools/walk.rs:557:9:
flume launch --kind fix --name one --brief write the notes refused: {"refused":{"refusal":{"reason":"flume's store flume_local refused the place …/flume-test-open-s105-spent-97287-27/home/data/flume/places/dfe790717d8b/fix--one: flume host refused the ask: flume's store is not open: flume host has not opened it yet"}}}
```

The refusal is `resident::Opened`'s default, "flume host has not opened
it yet" (`crates/flume/src/resident.rs`), which `Shut` answers until
the lead opens the store. A launch commits `PlaceLaunched` through
flume host before it makes anything, so a launch that reaches flume
host's socket after it serves and before its store is open is refused.
Each of the three walkthroughs launches its first place through the
binary on a host whose flume host was just served.

The other tasks passed, 1,092 tests among them outside `flume:tools`:
`flume:test` (436 unit tests and every integration suite),
`conformance:test` (`the_drive_store_agrees_with_status` and
`the_engine_passes_its_scenarios` among them), `core:test`,
`seams:test`, `fakes:test`, `events:test`, `conformance:coverage`,
`plugin-claude:test`, `nix:test`, `nix:typecheck`, `site:install`,
`site:build`, `root:changes`, `root:format`, and each crate's format
and lint. In `flume:tools`, `a_fixs_store_agrees_with_status_as_it_lands`
passed.

sluice also noted that its sandbox refused 22 writes by bun under
`~/Library/Caches/bun/`. No task failed for it: `site:install` and
`site:build` passed.

## OpenSpec

Each command ran in the devenv shell, at `1d0738a7`.

- `openspec instructions apply --change a-place-launches-runs-and-ends-from-its-own-events --json`:
  `state: all_done`, 29 of 29 tasks complete.
- `openspec validate a-place-launches-runs-and-ends-from-its-own-events --strict`:
  `Change 'a-place-launches-runs-and-ends-from-its-own-events' is valid`.

## Requirements and scenarios against the work

Each scenario that the delta specs name has a test or a scenario in the
tree that holds it, and each passed in the whole checks. The three
walkthroughs that failed are none of these, but each launches a place,
which "A launch commits its place before it makes anything" in the
`drive-stores` delta governs: a launch is refused with the store's
words where the store refuses the commit, and these walkthroughs launch
before flume host's store is open.

### command-line

- A read of one place: `a_read_of_a_place_gives_its_facts_alone`,
  `crates/flume/src/served.rs`.
- A read of every place: `a_read_of_every_place_runs_no_lead` and
  `the_socket_drive_reads_and_commits_through_flume_host`, the same
  file. `serve` answers `Ask::Read { places: true }` from the open
  store's `places`, and `SocketDrive::places` asks it.
- A commit: `a_commit_ask_commits_through_the_open_store`, `served.rs`.
- A commit the store refuses: `a_refused_commit_ask_commits_nothing`,
  `served.rs`.
- A launch and a drop through flume host:
  `a_place_launches_and_ends_from_its_own_events`,
  `crates/flume/tests/commands.rs`.
- A store that is not open refuses each read and commit:
  `a_shut_store_refuses_each_read_and_commit` and
  `flume_hosts_cores_take_its_open_store`,
  `crates/flume/src/resident.rs`.

### drive-store-profile

- Each event of a place: `the_tables_give_what_the_events_mean`,
  `crates/flume/tests/profiles/drive_livestore.rs`.
- One place: `a_place_reads_as_places_gives_it`, the same file.
- A launch committed twice: `a_repeated_launch_commits_nothing`, the
  same file.

### drive-store-schema

- A place's events and their permission:
  `version_one_holds_each_event_with_its_permission`,
  `crates/flume-events/tests/schema.rs`.
- A launch's facts: `place_launched_holds_the_launchs_facts_alone`,
  `crates/flume-events/tests/examples.rs`.
- An end's facts: `place_ended_holds_the_works_end`, the same file.

### drive-stores

- No flume host: `store_with_no_flume_host_is_refused`,
  `crates/flume/tests/commands.rs`.
- One stage's change, nothing differs, a restart: `one_stages_change`,
  `nothing_differs` and `a_restart_commits_nothing`, in
  `crates/flume-conformance/src/engine/drive_store.rs`.
- A place the store does not hold:
  `the_lead_makes_nothing_for_a_place_the_store_lacks`,
  `crates/flume-core/src/tests/drive.rs`.
- Tidied with ends pending, a location launched again:
  `tidied_with_an_end_pending` and `a_location_launched_again`,
  `drive_store.rs`.
- Through a place's life over the fakes: `a_fix_through_its_life`,
  `drive_store.rs`, under `the_drive_store_agrees_with_status`.
- Through a fix's life on a real host:
  `a_fixs_store_agrees_with_status_as_it_lands`,
  `crates/flume/tests/profiles/tools/walkthroughs.rs`.
- A launch, a launch the store refuses, a make that is refused:
  `a_launch_commits_before_it_makes`, `a_launch_the_store_refuses` and
  `a_refused_make_ends_refused`, `drive_store.rs`.
- A launch whose command is gone: `a_launch_that_died`
  (`engine/settling.rs`), `a_launch_that_died_while_making`
  (`engine/base_places.rs`) and `the_waking_command_gone`
  (`engine/tidying.rs`), each holding the store's end `refused` once
  the place is undone.
- A drop, a drop of an agent that is not quiet, a drop repeated:
  `a_drop_commits_before_it_closes` and
  `a_drop_not_quiet_commits_nothing`, `drive_store.rs`.
- A landing, a landing the store refuses: `a_landing_ends_landed` and
  `a_landing_the_store_refuses`, `drive_store.rs`.
- A done after a drop: the drive store seam's scenario,
  `crates/flume-conformance/src/seams/drive.rs`, and
  `a_launch_or_end_that_contradicts_the_store_is_refused`,
  `crates/flume-events/tests/places.rs`.

### held-state

- A launch names the trace, a document written before: the launch's
  trace in the drive store scenarios, and the telemetry scenario of a
  document written before traces, which reads as no place and which a
  settle writes nothing of.
- A written document: `a_written_document_holds_no_launch_or_end`,
  `crates/flume/tests/profiles/store_state_dir.rs`.
- The store seam's scenarios: the write-then-read scenario over the fake
  store and the state directory's profile, with
  `the_documents_form_holds_no_launch_or_end`,
  `crates/flume-seams/src/round_trip.rs`.
- A read joined, a document the store does not hold:
  `a_read_joins_the_document_with_the_store`,
  `a_document_the_store_lacks_reads_as_no_place` and
  `a_joined_read_gives_no_blank`, `crates/flume-core/src/tests/joined.rs`.

### The acts against the design

The commit order in the code agrees with decision 6. `Engine::create`
in `crates/flume-core/src/held.rs` commits `PlaceLaunched` before its
first write, and commits `PlaceEnded` `refused` where the write finds a
document; `refuse_launch` commits `refused` before it removes the
document. `undo` in `settle.rs` commits `refused` before it removes
anything, and removes nothing where the store refuses. `give_up` in
`acts.rs` refuses an agent that is not quiet before it commits, and
commits the end before `end_agent`. `submit.rs`, `settle.rs` and
`chart.rs` commit `landed` or `done` before their writes.
