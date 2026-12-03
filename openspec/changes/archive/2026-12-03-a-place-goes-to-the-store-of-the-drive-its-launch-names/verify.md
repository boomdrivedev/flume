# Verify: a-place-goes-to-the-store-of-the-drive-its-launch-names

Verified on `change/a-place-goes-to-the-store-of-the-drive-its-launch-names` at `e9257b09`, cut from `main`.

**Verdict: archived.** The whole checks pass, every task is done, the change is valid under `--strict`, and the work meets each requirement and scenario of its nine delta specs.

## The whole checks

`sluice exec main`, run once: **passed**, exit 0.

- `Tasks: 52 completed (48 cached)`. sluice gives `passed: 51 tasks (48 replayed)` and `recorded 3 results under their keys for e9257b0`.
- `root:changes` passes, and gives `changes: 1 open, each valid under openspec validate --strict and archiving to specs that are`. The `drive-stores` spec that the archive writes passes `openspec validate --strict`.
- `flume:tools`: 152 passed, 0 failed. `flume:test`: every suite passes.
- Every other task passed: `events`, `host-socket`, `seams`, `core`, `fakes` and `conformance` (with `conformance:coverage`), `flume:format`, `flume:lint`, `plugin-claude`, `plugin-herdr`, `nix`, `models:typecheck`, `site:install`, `site:build`, and `root`'s `changes-cases`, `format`, `hooks`, `layers`, `marketplace`, `next-version`, `specs`, `targets`, `targets-cases`, `toolchain` (`sluice is 0.115.1`), `try-again` and `versions`.

## OpenSpec

- `openspec instructions apply --change a-place-goes-to-the-store-of-the-drive-its-launch-names --json`: `state` `all_done`, progress 32 of 32. Every task is done.
- `openspec validate a-place-goes-to-the-store-of-the-drive-its-launch-names --strict`: `Change 'a-place-goes-to-the-store-of-the-drive-its-launch-names' is valid`.

## The specs against the work

Each test that the nine delta specs and the tasks name is in the tree, once. Each holds what its scenario says:

| Spec | Scenarios | Where |
|---|---|---|
| `drive-stores` | Two places of two drives, An end goes to its place's drive, Status joins each place with its own store, Every place in one store, Each drive's places, A refused commit, One run reads each store once | `crates/flume-conformance/src/engine/drive_store.rs` |
| `drive-stores` | The stores at the start, An attach while flume host runs, A drive no attachment names, A commit at once, A store held by another opening, A store that does not open holds back no other | `crates/flume/src/resident.rs`: `flume_host_opens_the_store_of_each_drive_it_serves`, `a_drive_attached_after_the_start_opens_at_the_ask_that_names_it`, `a_commit_asked_at_once_after_flume_host_serves`, `a_store_that_does_not_open_refuses_flume_hosts_start`, `a_drives_store_that_does_not_open_holds_back_no_other` |
| `drive-stores` | Two drives end to end, No flume host, A launch heard by flume host | `crates/flume/tests/commands.rs`: `two_drives_places_go_to_their_own_stores` and the tests of `flume store` |
| `drive-stores` | Two accounts, A file that does not read | `crates/flume/src/host/attach.rs`: `a_drives_store_takes_the_first_accounts_host_toml_that_names_it` |
| `drive-store-profile` | The store's folder, An attached drive's store | `crates/flume/tests/profiles/drive_livestore.rs` |
| `launching` | A drive that an attachment names, A drive that no attachment names, No drive, The drive after a restart, A place of local | `crates/flume-conformance/src/engine/launching.rs` |
| `place-status` | A launched place's id, A place of an attached drive | `crates/flume-conformance/src/engine/place_status.rs` |
| `question-moves` | A move in an attached drive's store | `crates/flume-conformance/src/engine/question_moves.rs` |
| `question-moves` | A move the store brings, A move another drive's store brings | `crates/flume/src/resident.rs`: `a_move_the_store_holds_wakes_the_lead`, `a_move_in_an_attached_drives_store_wakes_the_lead` |
| `seam-contracts` | A drive with no store, Each drive's store, The fake host's drives | `crates/flume-fakes/tests/fakes.rs` |
| `seam-contracts` | The host's attachments | `crates/flume/src/host/attach.rs`: `the_attached_drives_are_each_drive_an_accounts_host_toml_names` |
| `seam-contracts` | A submission's place names its drive | `crates/flume-conformance/src/engine/settling.rs` |
| `seam-fakes` | Two drives' fakes, A world's stores | `crates/flume-fakes/tests/fakes.rs`, `crates/flume-conformance/tests/engine.rs` |
| `command-line` | A drive named on the command line | `crates/flume/src/commands/mod.rs`: `launch_passes_its_drive_to_the_core` |
| `command-line` | A drive named over MCP | `crates/flume/src/commands/mcp.rs`: `the_launch_tools_input_takes_a_drive` |
| `command-line` | The drives, A read, A read of one place, A read with no drive, A read of every place, A commit, A commit the store refuses | `crates/flume/src/served.rs` |
| `command-line` | A store that is not open | `crates/flume/src/resident.rs`: `it_brings_the_store_into_line_at_start_and_after_each_settle`, whose read gives the document naming the store that is not open |
| `command-line` | Asked through the resident, No flume host, A launch and a drop through flume host | `crates/flume/tests/commands.rs` |
| `merge-queue-profile` | A submission names its place's drive, A sluice before its host process, A sluice that takes no drive, A sluice that names no release, A sluice with its host process | `crates/flume/src/profiles/merge_queue/sluice/mod.rs` |
| `merge-queue-profile` | The pinned sluice is handed the work | `crates/flume/tests/profiles/tools/merge_queue_sluice.rs`: `a_base_places_branch_over_a_scratch_repository` |

The `drive-stores` delta holds each behavior in a requirement of its own. "One run reads each store once" is held by `one_run_reads_each_store_once`: one run over a place of `drv-a` and a place of `local` commits both questions, and reads each fake store's places once. "A drive's store that does not open holds back no other" is held by `a_drives_store_that_does_not_open_holds_back_no_other`: with a `host.toml` that does not read, the store of `local` opens alone, the document names `flume_drv-a` under `closed` with the file, a read of `drv-a`'s store is refused naming the drive, and the run after the file goes opens it.

flume host learns its drives from `local`, the attachments and the held places alone (`DriveLead::served`). No reader takes a drive from a folder's name. `serves` opens the store of `local` before it binds the socket, and keeps each other store that does not open closed in its slot.

One scenario is held by a narrower test than its words. `command-line`'s "A drive named over MCP" names a scripted MCP session. Its test is a unit over `tools()` and the tool's words, as task 4.1 places it. This does not block the archive.

The claims that the specs cite are in Boom. Two decisions have no accepted version yet: `a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it` and `flume-host-serves-each-drive-an-attachment-or-a-held-place-names`. They stay proposed until the person accepts them.
