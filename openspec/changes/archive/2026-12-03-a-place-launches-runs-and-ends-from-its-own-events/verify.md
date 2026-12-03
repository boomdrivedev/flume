# Verify

The verify stage of `a-place-launches-runs-and-ends-from-its-own-events`,
on `change/a-place-launches-runs-and-ends-from-its-own-events` at
`60504c57`, cut from `main` at `96b60915`.

**Outcome: archived.** The whole checks pass, OpenSpec reads every task
done and the change valid, and each requirement and scenario of the
delta specs is met by the work.

## The whole checks

`sluice exec main` ran once, at `60504c57`, the checks that the
worktree's changes since `96b6091` on `main` affect. It passed 26
tasks, 14 of them replayed from moon's cache, and it recorded 12
results under their keys for `60504c5`. No task failed.

- `conformance:test`: `the_drive_store_agrees_with_status` and
  `the_engine_passes_its_scenarios` passed, with
  `the_fake_drive_store_passes_the_drive_store_scenarios` and the other
  seam scenarios.
- `root:changes`: one open change, valid under
  `openspec validate --strict` and archiving to specs that are valid.
- `flume:test`: 435 unit tests and every integration suite passed.
- `flume:tools`: 152 passed, `a_fixs_store_agrees_with_status_as_it_lands`
  among them.
- `core:test` (95), `seams:test` (140), `fakes:test` (70),
  `events:test`, `conformance:coverage`, `plugin-claude:test`,
  `nix:test`, `nix:typecheck`, `site:install`, `site:build`,
  `root:format`, and each crate's format and lint passed.

The two failures that the earlier verify found are fixed.
`a_launch_reaches_the_store` expects the kind as its source spells it,
`flume/fix@1` (task 4.5). The `command-line` delta gives the read of
one place a requirement of its own and leaves "flume host answers a
read ask" as `main` has it (task 5.7).

## OpenSpec

- `openspec instructions apply --change a-place-launches-runs-and-ends-from-its-own-events --json`:
  `state: all_done`, 24 of 24 tasks complete.
- `openspec validate a-place-launches-runs-and-ends-from-its-own-events --strict`:
  `Change 'a-place-launches-runs-and-ends-from-its-own-events' is valid`.

## Requirements and scenarios against the work

Each scenario that the delta specs name has a test or a scenario in the
tree that holds it, and each passed in the whole checks.

### command-line

- A read of one place: `a_read_of_a_place_gives_its_facts_alone`,
  `crates/flume/src/served.rs`.
- A commit: `a_commit_ask_commits_through_the_open_store`, `served.rs`.
- A commit the store refuses: `a_refused_commit_ask_commits_nothing`,
  `served.rs`.
- A launch and a drop through flume host:
  `a_place_launches_and_ends_from_its_own_events`,
  `crates/flume/tests/commands.rs`.
- A store that is not open refuses each read and commit:
  `a_shut_store_refuses_each_read_and_commit`,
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
- A launch's facts: `place_launched_holds_the_launchs_facts_alone`, the
  same file.
- An end's facts: `place_ended_holds_the_works_end`, the same file.

### drive-stores

- No flume host: `store_with_no_flume_host_is_refused`,
  `crates/flume/tests/commands.rs`.
- One stage's change, nothing differs, a restart: the drive store
  scenarios "one stage's change commits one StageChanged", "brought
  into line twice" and "a core built afresh", in
  `crates/flume-conformance/src/engine/drive_store.rs`.
- A place the store does not hold:
  `the_lead_makes_nothing_for_a_place_the_store_lacks`,
  `crates/flume-core/src/tests/drive.rs`.
- Tidied with ends pending, a location launched again: the drive store
  scenarios of those names.
- Through a place's life over the fakes: the drive store scenario
  "status and the store agree after each step of a fix".
- Through a fix's life on a real host:
  `a_fixs_store_agrees_with_status_as_it_lands`,
  `crates/flume/tests/profiles/tools/walkthroughs.rs`.
- A launch, a launch the store refuses, a make that is refused, a drop,
  a drop of an agent that is not quiet, a landing, a landing the store
  refuses, a drop repeated: the drive store scenarios of those names.
  Each holds the order of the commit against the fake store's write,
  the fake place's make or the fake agent's close.
- A done after a drop: the drive store seam's scenario "a done after a
  drop is refused", `crates/flume-conformance/src/seams/drive.rs`.

### held-state

- A launch names the trace, a document written before: the launch's
  trace in the drive store scenarios, and the telemetry scenario of a
  document written before traces, which reads as no place and which a
  settle writes nothing of.
- A written document: `a_written_document_holds_no_launch_or_end`,
  `crates/flume/tests/profiles/store_state_dir.rs`.
- The store seam's scenarios: the write-then-read scenario over the fake
  store and the state directory's profile.
- A read joined, a document the store does not hold:
  `a_read_joins_the_document_with_the_store` and
  `a_document_the_store_lacks_reads_as_no_place`,
  `crates/flume-core/src/tests/joined.rs`.

### The acts against the design

The commit order in the code agrees with decision 6. `Engine::create`
in `crates/flume-core/src/held.rs` commits `PlaceLaunched` before its
first write, and commits `PlaceEnded` `refused` where the write finds a
document. `refuse_launch` commits `refused` before it removes the
document. `give_up` in `acts.rs` refuses an agent that is not quiet
before it commits, and commits the end before `end_agent`. `submit.rs`,
`settle.rs` and `chart.rs` commit `landed` or `done` before their
writes.
