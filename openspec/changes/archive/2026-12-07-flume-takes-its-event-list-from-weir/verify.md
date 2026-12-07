# Verify

The verify of `flume-takes-its-event-list-from-weir` on
`change/flume-takes-its-event-list-from-weir` at `d21d7d1e0`, cut from
`bolt/flumes-event-list-comes-from-weir` at `6296c7812`, on 2026-12-07.

The verdict: the whole checks pass, every task is done, the change
validates, and the work meets each requirement and scenario of its
specs. The change is archived.

## The whole checks

`sluice exec bolt/flumes-event-list-comes-from-weir` ran the gate's
checks, `check-static`, once on the branch as it stands. The run checked
the projects that the branch's changes since `6296c78` affect. It passed
all 19 tasks and recorded them under their keys for `d21d7d1`:

- `conformance:format`, `conformance:lint`
- `core:format`, `core:lint`
- `events:format`, `events:lint`, `events:schema-generated`
- `fakes:format`, `fakes:lint`
- `flume:format`, `flume:lint`
- `host-socket:format`, `host-socket:lint`
- `nix:format`, `nix:lint`, `nix:typecheck`
- `root:format`
- `seams:format`, `seams:lint`

`events:schema-generated` passed. It holds the generated Rust of
`crates/flume-events/src/generated/` byte for byte to what weir's
generator at `e1109212` writes.

## OpenSpec

- `openspec instructions apply --change flume-takes-its-event-list-from-weir --json`
  gives `state: all_done`, with all 14 tasks done (1.1 to 1.5, 2.1 to
  2.5, 3.1 to 3.3 and 4.1).
- `openspec validate flume-takes-its-event-list-from-weir --strict`
  gives "Change 'flume-takes-its-event-list-from-weir' is valid".
- `openspec status --change flume-takes-its-event-list-from-weir` gives
  4 of 4 artifacts complete: the proposal, the specs, the design and the
  tasks.

## The requirements and their scenarios

Each scenario's test was read against the scenario's words, and run
once through
`sluice exec bolt/flumes-event-list-comes-from-weir -- cargo test -p <crate> --test <test> <name>`.
All 12 runs passed.

### drive-store-schema

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The events are one enum with their names | An event round trips by its name | `flume-events` `events::each_event_reads_back_from_its_name_and_its_json` | passes. Each example reads back with its name, version, `args()` and LiveStore input, and `v1.PlaceMoved` and `v2.PlaceLaunched` are refused as `Refused::Unknown`, named |
| The events are one enum with their names | Arguments past a limit are refused at the read | `flume-events` `events::an_event_past_its_schema_is_refused_at_its_read` | passes. The refusals name `/words` with `maxLength` and `/made_at` with `format`, and neither holds its value |
| The schema's versions, names and check are weir's generated Rust | The versions and the names | `flume-events` `schema::the_schemas_versions_and_names_are_weirs` | passes. `VERSIONS` is `[1, 2]`, and `NAMES` and `Event::NAMES` are the folder's files but `shared`, by version and then by name |
| The schema's versions, names and check are weir's generated Rust | Each example passes the check, and a value past its file is refused | `flume-events` `examples::the_check_holds_each_limit_and_format` | passes. Each example passes `check`, `/Users/a/atlas` is refused at `/repository` with `pattern` and is held in neither the refusal's text nor its `Debug`, and `v1.PlaceMoved` is refused, named |
| flume-events gives its store as the cloud speaks it | The spoken versions and the maker of a move | `flume-events` `schema::the_store_as_the_cloud_speaks_it` | passes. `SPOKEN` is `[1, 2]`, each one of `VERSIONS`, and `MAKERS` is `[("v1.MoveMade", "by")]`, a field that its schema requires |
| An event made from a place's facts is made whole and checked at its commit | A question's words past their limit | `flume-events` `places::a_places_facts_past_a_limit_make_their_event` | passes. The event is made with the 8001 characters, and its `check` refuses it at `/words` |

The code holds the requirements beyond their tests too:

- `crates/flume-events/src/lib.rs` gives the generated `check`, `v1`,
  `v2`, `Event`, `NAMES` and `VERSIONS`, with `weir_instance`'s `Failure`
  and `Refused`.
- `src/schema.rs` is gone, and nothing in the workspace names
  `flume_events::schema` or `Event::json`.
- `src/event.rs` keeps only `place` and `fits`.
- `src/places.rs` makes each event through one helper, `made`, that
  reads the facts into the version's type and never calls `Event::read`.

### host-socket-schema

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The socket's check is weir's generated check | Each example passes, and a message past its file is refused | `flume-host-socket` `check::check_holds_a_message_to_its_schema` | passes. Each example passes, the empty id is refused naming `v2.Drives`, `/drives/0/id` and `minLength` and without `atlas`, and `v3.Drives` is refused as `Refused::Unknown`, named |
| The socket's check is weir's generated check | The socket's versions and names | `flume-host-socket` `schema::the_sockets_versions_and_names_are_weirs` | passes. `VERSIONS` is `[1, 2]`, and `NAMES` is `v1.Capacity`, `v2.Drives` and `v2.Repositories` |

`src/check.rs` is gone. `src/lib.rs` gives the generated `check`, `v1`,
`v2`, `NAMES` and `VERSIONS`, with `weir_instance`'s `Failure` and
`Refused`.

### drive-store-profile

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| Each event is checked against its schema before a commit | Words past their limit | the drive store scenario `an event its schema refuses`, run by `flume-conformance` `seams::the_fake_drive_store_passes_the_drive_store_scenarios` and `flume` `profiles::the_drive_store_profile_passes_the_drive_store_scenarios` | passes for the fake and for the profile. The refusal names `v1.QuestionAsked` and `/words`, holds no run of eight of the words' letter, and the store holds no place |
| The store opens as the cloud speaks it | A move made by another on an attached drive | `flume` `profiles::drive_livestore::a_move_made_by_another_is_refused_at_the_commit` | passes. The backend is `Backend::Cloud` at the file's origin as the host `hst-21fe31dfa154a261626bf854046fd227`, the launch and the question commit, the move is refused naming `v1.MoveMade` and `` `by` ``, and `unanswered` is empty |
| The store opens as the cloud speaks it | A store with no backend checks no maker | `flume` `profiles::drive_livestore::a_move_committed_wakes_the_wait_on_the_moves` | passes. The store of `local` takes the member's move, and the wait wakes |

`crates/flume/src/profiles/drive/livestore.rs` gives `SPOKEN`, a
`weir_resident::check::Spoken` of `flume_events::SPOKEN`,
`flume_events::check` and `flume_events::MAKERS`.
`profiles::drive_store` gives it to `Opening::new`. The profile's commit
holds each event through `Event::fits` before its guard, and commits each
taken event's checked `input`. The fake drive store holds each event
through `fits` as well.

## The dependencies

- Every weir crate of `Cargo.toml` stands at `e11092127c0bb0e299916b708240f92cf3fd63b6`,
  `weir-instance` among them.
- `Cargo.lock` and `nix/packages/git-crates.nix` each name the revision
  12 times, and `git-crates.nix` holds `"weir-instance-0.0.0"`.
- No `Cargo.toml` of the workspace names `jsonschema`. On the base,
  `flume`, `flume-events` and `flume-host-socket` took it. In
  `Cargo.lock` now, only weir's crates (`weir-capture`, `weir-instance`
  and `weir-schema`) and `typespace` take it.
- Task 3.3's words "`Cargo.lock` keeps it for `weir-instance` alone" are
  narrower than the lock. `weir-capture` and `weir-schema` held it on
  the base too, and flume does not choose their dependencies. Design 8
  and the proposal hold, because no crate of flume takes `jsonschema`.

## What was not run

The verify ran the gate's layer, `check-static`, as the whole checks.
It did not run the `check-fast`, `check-tools` and `check-live` layers,
which no branch requires. Task 1.5's `nix:build` needs the nix daemon
and the network outside sluice. The code stage ran it and marked it
done, and the verify did not run it again.
