# Verify

The verify stage of `a-place-launches-runs-and-ends-from-its-own-events`,
on `change/a-place-launches-runs-and-ends-from-its-own-events` at
`13e06dd1`, cut from `main`.

**Outcome: archived.** The whole checks pass, OpenSpec reads every task
done and the change valid, and each requirement and scenario of the
delta specs has a test in the tree that holds it and that passed.

## The whole checks

`devenv shell -- sluice exec main` ran once, at `13e06dd1`, and exited
0. moon completed 27 tasks; sluice reported `passed: 26 tasks (16
replayed)` and recorded 10 results under their keys for `13e06dd`. The
16 replayed are those whose inputs did not change since sluice last
recorded them; the tasks of the `flume` crate, which the change's last
commits touch, ran afresh with `conformance:test`, `root:changes`,
`root:format`, `nix:test`, `nix:typecheck`, `plugin-claude:test` and
`site:install`.

The tasks: `conformance:coverage`, `conformance:format`,
`conformance:lint`, `conformance:test`, `core:format`, `core:lint`,
`core:test`, `events:format`, `events:lint`, `events:test`,
`fakes:format`, `fakes:lint`, `fakes:test`, `flume:format`,
`flume:lint`, `flume:test`, `flume:tools`, `nix:test`, `nix:typecheck`,
`plugin-claude:test`, `root:changes`, `root:format`, `seams:format`,
`seams:lint`, `seams:test`, `site:build` and `site:install`. None
failed.

The Rust tests, each passing with none failed: `flume:test` 746,
`flume:tools` 152, `seams:test` 140, `core:test` 95, `fakes:test` 70,
`conformance:test` 30 and `events:test` 12.

In `flume:tools`, the three walkthroughs that launch on a flume host
just served passed: `open::s91_a_stream_under_the_printed_command_beside_one_under_herdr`,
`open_sessions::s104_the_time_passing_lets_the_agent_go_and_a_late_answer_starts_a_fresh_one`
and `open_sessions::s105_the_agents_account_spent_within_the_hour_and_a_retry_answers`,
with `walkthroughs::a_fixs_store_agrees_with_status_as_it_lands`.

## OpenSpec

Each command ran in the devenv shell, at `13e06dd1`.

- `openspec instructions apply --change a-place-launches-runs-and-ends-from-its-own-events --json`:
  `state: all_done`, 31 of 31 tasks complete.
- `openspec validate a-place-launches-runs-and-ends-from-its-own-events --strict`:
  `Change 'a-place-launches-runs-and-ends-from-its-own-events' is valid`.

## Requirements and scenarios against the work

Each scenario that the delta specs name has a test in the tree that
holds it, and each passed in the whole checks.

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
  `crates/flume/tests/commands.rs`. flume host's reads and commits
  refused while its store is not open:
  `a_shut_store_refuses_each_read_and_commit` and
  `flume_hosts_cores_take_its_open_store`,
  `crates/flume/src/resident.rs`.
- A read: `a_read_gives_the_stores_document`, `served.rs`.
- A store that is not open: `it_brings_the_store_into_line_at_start_and_after_each_settle`,
  `resident.rs`, whose lead, its store not opening, answers a `read`
  with the words saying why. `crates/flume/tests/commands.rs` holds no
  test of flume host serving while another holds its store, since such
  a flume host does not serve.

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
- A commit at once: `a_commit_asked_at_once_after_flume_host_serves`,
  `crates/flume/src/resident.rs`. It starts flume host through
  `resident::serves`, which `resident::host` calls once it holds
  `host.lock`, and commits a place's `PlaceLaunched` on the socket as
  soon as it serves; the store takes it and a read gives it.
- A store held by another opening:
  `a_store_that_does_not_open_refuses_flume_hosts_start`, the same
  file. flume host's start is refused, its words naming
  `stores/flume_local`, and no socket is bound.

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

flume host's start agrees with decision 3. `resident::serves` opens the
store into `resident::Opened` through `DriveLead::open` and returns the
store's words, "flume's store did not open, so flume host does not
serve", before `served::bind`; only then does it spawn the lead, the
socket's server and the watch. `resident::host` takes `host.lock`
before it calls `serves`, and stops its tasks and returns the words
where `serves` refuses.
