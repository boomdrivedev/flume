# Verify

The verify stage of `a-place-launches-runs-and-ends-from-its-own-events`,
on `change/a-place-launches-runs-and-ends-from-its-own-events` at
`cb1e6d94`, cut from `main`.

**Outcome: not archived.** The whole checks fail in two tasks. The
work goes back to its code stage.

## The whole checks

`sluice exec main` ran once, at `cb1e6d94`: 25 tasks passed, 2 failed
(`failed: conformance:test, root:changes`). sluice recorded 26 results
for `cb1e6d9`.

### `conformance:test` fails

The test `the_drive_store_agrees_with_status` in
`crates/flume-conformance/tests/engine.rs` runs
`engine::drive_store::scenarios()` and fails one of its 21 scenarios:

```
1 of 21 drive store scenarios failed:
  drive store: a launch reaches the store under its trace's id, the store_id status gives it, before any run of the lead: the place's kind, branch, base and end: ("flume/fix@1", "fix/one", "main", None) where ("fix", "fix/one", "main", None) was due
```

The scenario `a_launch_reaches_the_store` in
`crates/flume-conformance/src/engine/drive_store.rs` expects
`place.launch.kind` to be `"fix"`. The store gives `"flume/fix@1"`.
The change's `drive-store-schema` delta and design decision 1 say that
`kind` is the kind's identity as its source spells it,
`<source>/<name>@<version>`. The value that the code gives agrees with
the spec, and the scenario's expected value does not.

Tasks 4.1 to 4.4 name only
`cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`
as their check. That filter does not run
`the_drive_store_agrees_with_status`. Thus no task's check ran the drive
store scenarios.

### `root:changes` fails

```
changes: a-place-launches-runs-and-ends-from-its-own-events would not archive cleanly: the spec command-line it writes fails openspec validate --strict:
  Specification 'command-line' has issues
  ⚠ [WARNING] requirements[34]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
```

The MODIFIED requirement "flume host answers a read ask" in
`specs/command-line/spec.md` is 530 characters long. Its last sentence,
"A read that names a place SHALL answer that place's facts alone, read
from the store's tables with no run of the lead first.", makes it longer
than 500. `openspec validate --strict` of the change passes, but the
`command-line` spec that the archive would write does not. Thus
`openspec archive` would refuse it.

### What passed

Each other task passed. This includes `seams:test` (140), `core:test`
(95), `fakes:test` (70), `events:test`, `flume:test` (435),
`flume:tools` (152, `a_fixs_store_agrees_with_status_as_it_lands` among
them), `site:build`, `root:format`, and the format and lint tasks.
`conformance:test`'s `the_engine_passes_its_scenarios` passed.

sluice's sandbox refused bun's writes under `~/Library/Caches/bun`
(22 files). `site:install` and `site:build` passed regardless.

## OpenSpec

- `openspec instructions apply --change a-place-launches-runs-and-ends-from-its-own-events --json`:
  `state: all_done`. All 22 tasks are ticked.
- `openspec validate a-place-launches-runs-and-ends-from-its-own-events --strict`:
  `Change 'a-place-launches-runs-and-ends-from-its-own-events' is valid`.
- The archive's own check of the specs that it writes fails on
  `command-line`, as `root:changes` shows above.

## Requirements and scenarios against the work

Each scenario that the delta specs name has a test or a scenario in the
tree that holds it. Except where a line below says otherwise, the test
passed in the whole checks.

### command-line

- A read: `a_read_gives_the_stores_document`, `crates/flume/src/served.rs`.
- A store that is not open: the change keeps this scenario as `main`
  has it. `a_shut_store_refuses_each_read_and_commit`,
  `crates/flume/src/resident.rs`, holds the refusal of a store that is
  not open. No test in the tree runs `flume store` while another process
  holds the store's folder.
- A read of one place: `a_read_of_a_place_gives_its_facts_alone`,
  `served.rs`.
- A commit: `a_commit_ask_commits_through_the_open_store`, `served.rs`.
- A commit the store refuses: `a_refused_commit_ask_commits_nothing`,
  `served.rs`.
- A launch and a drop through flume host:
  `a_place_launches_and_ends_from_its_own_events`,
  `crates/flume/tests/commands.rs`.
- **The requirement "flume host answers a read ask" is met by the work.
  As written, its spec text fails the archive's strict check.**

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
  scenarios "one stage's change commits one StageChanged", "brought into
  line twice", and "a core built afresh".
- A place the store does not hold:
  `the_lead_makes_nothing_for_a_place_the_store_lacks`,
  `crates/flume-core/src/tests/drive.rs`.
- Tidied with ends pending, a location launched again: the drive store
  scenarios of the same names.
- Through a place's life over the fakes: the drive store scenario
  "status and the store agree after each step of a fix".
- Through a fix's life on a real host:
  `a_fixs_store_agrees_with_status_as_it_lands`,
  `crates/flume/tests/profiles/tools/walkthroughs.rs`.
- A launch, a launch the store refuses, a make that is refused, a drop,
  a drop of an agent that is not quiet, a landing, a landing the store
  refuses, a drop repeated: the drive store scenarios in
  `crates/flume-conformance/src/engine/drive_store.rs`. Each scenario
  holds the order of the commit against the fake store's write, the
  fake place's make or the fake agent's close.
- A done after a drop: the drive store seam's scenario "a done after a
  drop is refused", `crates/flume-conformance/src/seams/drive.rs`.
- **The scenarios in `engine/drive_store.rs` run under
  `the_drive_store_agrees_with_status`, and that test fails, as shown
  above.**

### held-state

- A launch names the trace, a document written before: the telemetry
  scenario "a document written before traces … reads as no place, and a
  settle writes nothing of it", and the launch's trace in the drive
  store scenarios.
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
first write, and it commits `PlaceEnded` `refused` where the write finds
a document. `refuse_launch` commits `refused` before it removes the
document. `give_up` in `acts.rs` refuses an agent that is not quiet
before it commits, and it commits the end before `end_agent`. `submit.rs`,
`settle.rs` and `chart.rs` commit `landed` or `done` before their
writes.

## What the code stage must do again

1. Make `a_launch_reaches_the_store` in
   `crates/flume-conformance/src/engine/drive_store.rs` expect the
   kind's identity as its source spells it (`flume/fix@1`), as the
   `drive-store-schema` delta says. Then make
   `cargo test -p flume-conformance --test engine` pass as a whole,
   `the_drive_store_agrees_with_status` included.
2. Shorten the MODIFIED requirement "flume host answers a read ask" in
   `openspec/changes/a-place-launches-runs-and-ends-from-its-own-events/specs/command-line/spec.md`
   to 500 characters or fewer, or move its read of one place into a
   requirement of its own, so that `moon run root:changes` passes.
