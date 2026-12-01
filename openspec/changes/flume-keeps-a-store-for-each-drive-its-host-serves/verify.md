# Verify

The change `flume-keeps-a-store-for-each-drive-its-host-serves`, on
`change/flume-keeps-a-store-for-each-drive-its-host-serves` at `337c1921`,
cut from `main`.

**Outcome: not archived.** The whole checks fail, and the archive would
write a spec that fails `openspec validate --strict`. The change goes back
to its code stage with the failures below.

## The whole checks

`sluice exec main`, run once at `337c1921`, exited 1:

```
failed: conformance:test, flume:tools, root:changes, seams:test
sluice's sandbox refused the run file-write-create /private/tmp/cc-socks/91132.sock (by .claude), network-outbound /private/var/run/mDNSResponder (a name lookup, by .claude), network-outbound /private/var/run/mDNSResponder (a name lookup, by ssh) and 16 more
recorded 48 results under their keys for 337c192
```

Every other task passed: 45 completed (2 cached) of the first run, then
`site:build` and `nix:test`.

### `conformance:test`: a tool named outside a profile

```
test no_tool_is_named_outside_a_profile ... FAILED
a tool is named outside a profile (core.1):
crates/flume-conformance/src/engine/drive_store.rs:416: sluice
crates/flume-conformance/src/engine/drive_store.rs:457: sluice
```

The two lines are the answer's words `"local, as sluice names it"`, in
`answer` and in `a_stop_short_asked_and_answered`. The suite names no tool
outside a `profiles` directory (`seam-contracts`, "No tool named outside a
profile"; `code-outside-a-profile-names-no-tool`).

### `seams:test`: serde_json's `preserve_order` reaches flume-seams

```
test round_trip::where_a_kind_came_from ... FAILED
panicked at crates/flume-seams/src/round_trip.rs:4473:5:
assertion `left == right` failed: only the fields that apply
  left: ["identity", "source", "declaration_file"]
 right: ["declaration_file", "identity", "source"]
```

The branch does not change `round_trip.rs`. The cause is in the
dependencies: `cargo tree -p flume-seams -e features -i serde_json` shows
`serde_json feature "preserve_order"` turned on by `livestore-core`,
through `livestore-schema` → `flume-events` → `flume-seams`. A
`serde_json::Map` in flume-seams now keeps insertion order where the test
expects the sorted order it had before.

### `root:changes`: the archive would write a spec that fails strict validation

```
changes: flume-keeps-a-store-for-each-drive-its-host-serves would not archive cleanly: the spec seam-contracts it writes fails openspec validate --strict:
  Specification 'seam-contracts' has issues
  ⚠ [WARNING] requirements[0]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
```

The delta's MODIFIED "One interface per seam" adds the drive store to the
requirement's list of seams. That makes the requirement's text longer than
500 characters, and `--strict` refuses it.

### `flume:tools`: sluice's host did not answer in two readiness tests

```
test place_git_worktree::a_fresh_clones_pins_are_installed_by_the_pinned_sluice ... FAILED
test place_git_worktree::without_the_install_moon_is_not_there_to_answer_its_version ... FAILED
assertion `left == right` failed: Readiness { steps: [ReadyStep { step: "sluice equip", passed: false, words: "sluice's host process did not answer within 10 seconds of its start; see …/home/state/sluice/host/log" }] }
test result: FAILED. 150 passed; 2 failed
```

Both tests clone a scratch repository with its own `.prototools`. The
branch changes neither these tests nor sluice's pin, and sluice's host log
was gone after the run. This failure may come from the host's load or
sluice's sandbox, not from the change. It is still a failure of the gate,
and the next run must pass it. The walkthrough
`a_fixs_store_agrees_with_status_as_it_lands` passed in this run.

## OpenSpec

- `openspec instructions apply --change flume-keeps-a-store-for-each-drive-its-host-serves --json`:
  `state: all_done`, 32 of 32 tasks done.
- `openspec validate flume-keeps-a-store-for-each-drive-its-host-serves --strict`:
  `Change 'flume-keeps-a-store-for-each-drive-its-host-serves' is valid`.
  The change validates, but the spec that it writes into `seam-contracts`
  does not (above).

## Requirements and scenarios

Each scenario of the change's seven delta specs has a test that does what
the scenario says:

| spec | scenarios | tests |
|---|---|---|
| `drive-store-schema` | weir reads the schema; alike; a file changed by hand | `the_generated_rust_is_what_weir_writes` |
| | a place's events and the other events, with their permissions | `version_one_holds_each_event_with_its_permission` |
| | an act that is none of the five; a repository by its name | `the_schema_refuses_what_no_event_may_carry` |
| | each example | `each_example_reads_through_its_type_and_its_schema` |
| | an event round trips by its name (`v1.PlaceMoved` refused) | `each_event_reads_back_from_its_name_and_its_json` |
| `drive-stores` | every place in one store; a launch reaches the store; a removed place; a document from before traces; one stage's change; nothing differs; a restart; a refused commit; a stop-short asked and answered; a statechart decision; a delivered stage and a landing; tidied with ends pending; a location launched again; through a place's life over the fakes | `the_drive_store_agrees_with_status` (`crates/flume-conformance/src/engine/drive_store.rs`) |
| | no flume host | `store_with_no_flume_host_is_refused` |
| | a launch heard by flume host | `store_asks_flume_host`; `it_brings_the_store_into_line_at_start_and_after_each_settle` |
| | through a fix's life on a real host | `a_fixs_store_agrees_with_status_as_it_lands` |
| `drive-store-profile` | the store's folder | `a_drives_store_is_a_folder_with_no_backend` |
| | the seam's scenarios | `the_drive_store_profile_passes_the_drive_store_scenarios` |
| | opened again | `a_store_opened_again_keeps_its_places_and_its_client_id` |
| | a second leader | `a_second_leader_is_refused` |
| | each event of a place | `the_tables_give_what_the_events_mean` |
| `seam-contracts` | a commit read back; a commit refused whole; a place launched twice; a place removed | `the_fake_drive_store_passes_the_drive_store_scenarios` (`crates/flume-conformance/src/seams/drive.rs`) |
| | no tool named outside a profile | `no_tool_is_named_outside_a_profile`, which **fails** (above) |
| `seam-fakes` | a scripted refused commit; an event its schema refuses | `the_fake_drive_store_refuses_an_event_its_schema_refuses`, with the core's answer in the engine scenario "a refused commit" |
| `place-status` | a launched place's id; a document from before traces | `the_drive_store_agrees_with_status`; `a_document_from_before_traces_is_named_by_its_digest` |
| `command-line` | asked through the resident; no flume host; a store that is not open | `store_asks_flume_host`; `store_with_no_flume_host_is_refused`; `a_store_ask_names_a_store_another_holds` |

One observation that does not block the archive: the LiveStore profile's
`DriveStoreHarness::refuse_commits` answers `false`. Over the profile, the
seam scenario "a commit refused whole" therefore returns before it asks
for a refusal. The scenario is held over the fake, which the
`seam-contracts` scenario names. The profile commits each list of events
in one LiveStore batch (`crates/flume/src/profiles/drive/livestore.rs`,
`commit`).

The work meets each requirement except "No tool named outside a profile"
of `seam-contracts`, which the test words break. The gate also fails on
`seams:test` and on the spec that the archive would write.

## What the code stage must do

1. Remove the word `sluice` from the answer's words in
   `crates/flume-conformance/src/engine/drive_store.rs` (lines 416 and
   457).
2. Make `round_trip::where_a_kind_came_from` pass with the dependencies
   that the change brings in. `livestore-core` turns on serde_json's
   `preserve_order` for every crate that builds with `flume-events`.
3. Write the `seam-contracts` delta so that the spec it gives passes
   `openspec validate --strict`. For example, keep "One interface per
   seam" under 500 characters, or put the drive store in a requirement of
   its own.
4. Run the whole checks again. `flume:tools` must pass, the two
   `place_git_worktree` readiness tests among them.
