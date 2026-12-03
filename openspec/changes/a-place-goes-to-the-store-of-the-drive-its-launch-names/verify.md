# Verify: a-place-goes-to-the-store-of-the-drive-its-launch-names

Verified on `change/a-place-goes-to-the-store-of-the-drive-its-launch-names` at `3480554b`, cut from `main`.

**Verdict: not archived.** The whole checks fail in `flume:tools`. The change goes back to its code stage.

## The whole checks

`sluice exec main`, run once: **failed**, exit 1.

- 51 tasks completed (1 cached), 1 failed: `flume:tools`.
- `flume:tools`: 150 passed, 2 failed, both in `crates/flume/tests/profiles/tools/place_git_worktree.rs`:
  - `place_git_worktree::a_fresh_clones_pins_are_installed_by_the_pinned_sluice` (line 150)
  - `place_git_worktree::without_the_install_moon_is_not_there_to_answer_its_version` (line 180)
- Both fail the same way. The place's readiness stops at its first step, `sluice equip`, which the pinned sluice runs:

  ```
  left: [("sluice equip", false)]
  right: [("toolchain", true), ("proto install", true), ("moon --version", true), ("moon setup", true)]
  Readiness { steps: [ReadyStep { step: "sluice equip", passed: false, words: "the child `git` did not start, with its record in /private/tmp/sluice-501/65bbd268bb/bdffb735b7/flume-test-pinned-clone-44704-35/home/state/sluice/host/children: Operation not permitted (os error 1)" }] }
  ```

  The second test gives the same words for `flume-test-unpinned-clone-44704-36`, against its expected `[("toolchain", true), ("moon --version", false)]`.
- sluice's last line: `sluice's sandbox refused the run network-outbound /private/var/run/mDNSResponder (a name lookup, by .claude), file-write-create /private/tmp/claude-501/fswatch-probe-EsKxFU (by .claude), network-outbound /private/var/run/mDNSResponder (a name lookup, by ssh) and 32 more`.
- Every other project's tasks passed: `events`, `host-socket`, `seams`, `core`, `fakes`, `conformance` (with its coverage), `flume:test`, `plugin-claude`, `plugin-herdr`, `nix`, `site` and `root`.

The change moves sluice's pin from 0.112.4 to 0.115.1 (task 5.2), and these two tests run the readiness of a fresh clone through the pinned sluice. Task 5.2's check, `root:toolchain`, and task 5.3's, the `merge_queue_sluice` tests, do not run them. The pinned sluice's `sluice equip` cannot start its child `git` under the gate. The code stage must find whether 0.115.1 records its children where the gate's run does not let it, and make these tests pass under `sluice exec main`.

## OpenSpec

- `openspec instructions apply --change a-place-goes-to-the-store-of-the-drive-its-launch-names --json`: `state` `all_done`. All 24 tasks are done.
- `openspec validate a-place-goes-to-the-store-of-the-drive-its-launch-names --strict`: `Change 'a-place-goes-to-the-store-of-the-drive-its-launch-names' is valid`.

## The specs against the work

Each scenario of the nine delta specs has a test in the work that holds what it says:

| Spec | Scenarios | Where |
|---|---|---|
| `drive-stores` | Two places of two drives, An end goes to its place's drive, Status joins each place with its own store, Every place in one store, Each drive's places, A refused commit | `crates/flume-conformance/src/engine/drive_store.rs` |
| `drive-stores` | The stores at the start, An attach while flume host runs, A drive no attachment names, A commit at once, A store held by another opening, Two drives end to end | `crates/flume/src/resident.rs`: `flume_host_opens_the_store_of_each_drive_it_serves`, `a_drive_attached_after_the_start_opens_at_its_first_commit`, `a_commit_asked_at_once_after_flume_host_serves`, `a_store_that_does_not_open_refuses_flume_hosts_start`, `two_drives_places_go_to_their_own_stores` |
| `drive-stores` | Two accounts, A file that does not read | `crates/flume/src/host/attach.rs`: `a_drives_store_takes_the_first_accounts_host_toml_that_names_it` |
| `drive-stores` | No flume host, A launch heard by flume host | `crates/flume/tests/commands.rs` |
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
| `command-line` | A store that is not open | `crates/flume/src/resident.rs`: `it_brings_the_store_into_line_at_start_and_after_each_settle` |
| `command-line` | Asked through the resident, No flume host, A launch and a drop through flume host | `crates/flume/tests/commands.rs` |
| `merge-queue-profile` | A submission names its place's drive, A sluice before its host process, A sluice that takes no drive, A sluice that names no release, A sluice with its host process | `crates/flume/src/profiles/merge_queue/sluice/mod.rs` |
| `merge-queue-profile` | The pinned sluice is handed the work | `crates/flume/tests/profiles/tools/merge_queue_sluice.rs`: `a_base_places_branch_over_a_scratch_repository` |

One scenario is held by a narrower test than its words. `command-line`'s "A drive named over MCP" names a scripted MCP session. Its test is a unit over `tools()` and the tool's words, the same `tools()` that `flume mcp` answers `tools/list` with, as task 4.1 places it. This does not block the archive.

The site's `reference/commands.md` gives `flume launch --drive`, the stores document and protocol 4. Its `reference/state.md` gives `stores/flume_<drive>/`. `devenv.nix` pins sluice 0.115.1.

## What goes back to code

- `flume:tools` fails under `sluice exec main`. `place_git_worktree::a_fresh_clones_pins_are_installed_by_the_pinned_sluice` and `place_git_worktree::without_the_install_moon_is_not_there_to_answer_its_version` stop at `sluice equip`: "the child `git` did not start, with its record in …/home/state/sluice/host/children: Operation not permitted (os error 1)". Both run the pinned sluice, which this change moves to 0.115.1.
