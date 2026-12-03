# Verify: a-place-goes-to-the-store-of-the-drive-its-launch-names

Verified on `change/a-place-goes-to-the-store-of-the-drive-its-launch-names` at `e31a5189`, cut from `main`.

**Verdict: not archived.** The whole checks fail in `root:changes`. The change goes back to its code stage.

## The whole checks

`sluice exec main`, run once: **failed**, exit 1.

- 51 tasks completed (10 cached), 1 failed: `root:changes`.
- `root:changes` gives:

  ```
  changes: a-place-goes-to-the-store-of-the-drive-its-launch-names would not archive cleanly: the spec drive-stores it writes fails openspec validate --strict:
    Specification 'drive-stores' has issues
    ⚠ [WARNING] requirements[6]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
    ⚠ [WARNING] requirements[15]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
  ```

  In `openspec/specs/drive-stores/spec.md` as the archive writes it, `requirements[6]` is "flume host brings the store into line at each change it learns of" and `requirements[15]` is "flume host opens its store before it serves". The change's `drive-stores` delta modifies both. The delta's text of each is over 500 characters:
  - "flume host brings the store into line at each change it learns of" adds "One run SHALL read each store's places once, and every place's document once, and split the places by their drive."
  - "flume host opens its store before it serves" adds the store of `local` that refuses the start and the store of another drive that stays closed.
- sluice's last line: `sluice's sandbox refused the run network-outbound /private/var/run/mDNSResponder (a name lookup, by curl), network-outbound /private/var/run/mDNSResponder (a name lookup, by ssh), file-write-data /Users/chuck/.zsh_history (by zsh) and 8 more`.
- Every other task passed: `events`, `host-socket`, `seams`, `core`, `fakes` and `conformance` (with `conformance:coverage`), `flume:lint`, `flume:test`, `flume:tools` (152 passed, the `place_git_worktree` tests under the pinned sluice among them), `plugin-claude`, `plugin-herdr`, `nix`, `models:typecheck`, `site:build`, and `root`'s `changes-cases`, `format`, `hooks`, `layers`, `marketplace`, `next-version`, `specs`, `targets`, `targets-cases`, `toolchain` and `try-again`.

## OpenSpec

- `openspec instructions apply --change a-place-goes-to-the-store-of-the-drive-its-launch-names --json`: `state` `all_done`. All 31 tasks are done.
- `openspec validate a-place-goes-to-the-store-of-the-drive-its-launch-names --strict`: `Change 'a-place-goes-to-the-store-of-the-drive-its-launch-names' is valid`. The change's own validation passes. The spec that its archive writes does not pass, as `root:changes` gives above.

## The specs against the work

Each test that the nine delta specs and the tasks name is in the tree. Each holds what its scenario says:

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

flume host learns its drives from `local`, the attachments and the held places alone (`DriveLead::served`). No reader takes a drive from a folder's name. `serves` opens the store of `local` before it binds the socket, and keeps each other store that does not open closed in its slot, as the `drive-stores` delta says.

One scenario is held by a narrower test than its words. `command-line`'s "A drive named over MCP" names a scripted MCP session. Its test is a unit over `tools()` and the tool's words, as task 4.1 places it. This does not block the archive.

The claims that the specs cite are in Boom. Two decisions have no accepted version yet: `a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it` and `flume-host-serves-each-drive-an-attachment-or-a-held-place-names`. They stay proposed until the person accepts them.

## What goes back to code

- `root:changes` fails under `sluice exec main`: "the spec drive-stores it writes fails openspec validate --strict". Two requirements of the `drive-stores` delta are each over 500 characters: "flume host brings the store into line at each change it learns of" and "flume host opens its store before it serves". The code stage must shorten each, moving examples into scenarios or splitting each into requirements of one behavior each, so that the spec the archive writes passes `openspec validate --strict`.
