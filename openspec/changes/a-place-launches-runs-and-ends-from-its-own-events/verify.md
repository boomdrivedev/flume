# Verify

The verify stage of `a-place-launches-runs-and-ends-from-its-own-events`,
on `change/a-place-launches-runs-and-ends-from-its-own-events` at
`c109a0c1`, cut from `main` at `96b60915`.

**Outcome: not archived.** The whole checks did not run: the sluice
that the tree pins refuses the host's sluice configuration, so no task
ran and no result was recorded. OpenSpec reads every task done and the
change valid, and each requirement and scenario of the delta specs has
a test or a scenario in the tree that holds it. The change is
unarchived until the whole checks run and pass.

## The whole checks

`devenv shell -- sluice exec main` ran once, at `c109a0c1`, and exited
3 before it ran any task:

```text
sluice: reading ~/.config/sluice/config.toml: TOML parse error at line 25, column 2
   |
25 | [daemon]
   |  ^^^^^^
unknown field `daemon`, expected one of `runs`, `forge`, `signing`, `peers`, `deliveries`, `caches`, `telemetry`, `aws`
```

The shell's sluice is the tree's pin, `sluiceVersion = "0.110.0"` in
`devenv.nix`, the same on `main` at `96b60915`. The host's own sluice
is 0.112.4, and the host's configuration holds `[daemon] managed =
true`, which 0.110.0 does not know. `devenv.nix` says of the pin: "an
older release refuses a key it does not know, and no place's checks
run". That is the case on this host, for this branch and for `main`.

The failure is in no file that this change touches, and the change's
code stage cannot fix it within the change. Either the pin moves to a
release that reads the host's configuration, through its own change on
`main`, or the host's configuration drops the key. The checks were not
run a second time, and not with the host's sluice outside the shell,
since the repository's instructions run every tool through
`devenv shell`.

## OpenSpec

Each command ran in the devenv shell.

- `openspec instructions apply --change a-place-launches-runs-and-ends-from-its-own-events --json`:
  `state: all_done`, 29 of 29 tasks complete.
- `openspec validate a-place-launches-runs-and-ends-from-its-own-events --strict`:
  `Change 'a-place-launches-runs-and-ends-from-its-own-events' is valid`.

## Requirements and scenarios against the work

Each scenario that the delta specs name has a test or a scenario in the
tree that holds it. None of them ran in this stage, since the whole
checks did not run.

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
