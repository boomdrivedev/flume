# Verify: flume-host-attach-attaches-the-host

The verify stage's report on `change/flume-host-attach-attaches-the-host`
at `e51d08b2`, cut from `main`.

**Outcome: not archived.** The whole checks fail in `flume:tools`. The
work meets the change, and OpenSpec's checks pass.

## The whole checks

`sluice exec main` ran once, on the branch as it stands. It exits 1:
`failed: flume:tools`. Every other task of `check-fast` and
`check-tools` passed: 30 tasks completed, 4 of them replayed and run
again, and 1 failed. sluice recorded 30 results under their keys for
`e51d08b`.

`flume:tools` ran 151 tests: 140 passed and 11 failed. In 10 of the 11,
the sluice host process of the test's scratch home did not answer, or
a step that needs it failed:

| Test | Its words |
|---|---|
| `merge_queue_sluice::a_base_places_branch_over_a_scratch_repository` | `train/a was not opened` (`merge_queue_sluice.rs:676`) |
| `merge_queue_sluice::a_close_sluice_refuses_keeps_the_branch_in_its_words` | `train/a was not opened` (`merge_queue_sluice.rs:967`) |
| `merge_queue_sluice::a_queue_the_settles_never_step_is_decided_by_sluices_host_process` | `the submit was refused` (`merge_queue_sluice.rs:1225`) |
| `merge_queue_sluice::a_submission_from_a_rex_block_names_no_session` | `the submit was refused` (`merge_queue_sluice.rs:1066`) |
| `merge_queue_sluice::an_open_of_a_branch_the_policy_names_no_table_for_is_refused_in_sluices_words` | `the refusal is not sluice's words: sluice branch create: sluice's host process did not answer: sluice's host process did not answer within 10 seconds of its start` |
| `merge_queue_sluice::a_settle_beside_the_stand_ins_submit_collects_at_most_the_outcome_its_answer_gives` | `the submit was answered Refused { reason: "sluice submit: sluice's host process did not answer: … within 10 seconds of its start" }` |
| `merge_queue_sluice::a_branch_whose_records_sluice_cannot_read_is_passed_over_and_the_landing_collected` | `the entry decided` (`merge_queue_sluice.rs:1585`) |
| `merge_queue_sluice::the_sluice_profile_passes_the_base_place_scenarios` | `1 of 4 merge queue's base place scenarios failed: … open answered Refused { reason: "sluice branch create: sluice's host process did not answer … within 10 seconds of its start" }` |
| `place_git_worktree::a_fresh_clones_pins_are_installed_by_the_pinned_sluice` | readiness gave `[("sluice equip", false)]`, `sluice's host process did not answer within 10 seconds of its start`, where the test expects `toolchain`, `proto install`, `moon --version` and `moon setup` to pass |
| `place_git_worktree::without_the_install_moon_is_not_there_to_answer_its_version` | readiness gave `[("sluice equip", false)]`, with the same words, where the test expects `toolchain` to pass and `moon --version` to fail |

In the eleventh test, the submission landed:

| Test | Its words |
|---|---|
| `merge_queue_sluice::a_conflict_sluice_answers_at_the_submit_is_its_outcome_never_a_refusal` | `left: String("landed")`, `right: "conflict"` (`merge_queue_sluice.rs:1347`): the submission landed on `main` where the test expects a conflict |

The run ended with sluice's sandbox note: `sluice's sandbox refused the
run network-outbound /private/var/run/mDNSResponder (a name lookup, by
curl), network-outbound /private/var/run/mDNSResponder (a name lookup,
by ssh), file-write-data /Users/chuck/.zsh_history (by zsh) and 8 more`.
The host logs that the refusals name were gone when the run ended.

The change touches no profile of the merge queue or the worktree tool,
and none of their tests. The failures are all in the tests that run
the pinned sluice's host process. The code stage decides whether the
cause is the branch, which moved weir's crates and the lock, or the
host. This report gives only what failed.

The change's own tests passed in the run:

- `flume-core`: `answer::tests::attached_is_written_as_json_and_read_back`.
- `flume`, its library: `commands::print::tests::the_attached_answer_for_a_person`,
  `commands::tests::host_attach_with_no_code`,
  `commands::tests::host_attach_with_every`, and each of the 16 tests of
  `host::attach::tests` (`checked_*`, `writes_*`,
  `calls_with_the_words_of_host_calls_version_1`, `key_*`, `refused_*`,
  `answers_with_no_part_of_the_code`).
- `flume`, the binary: `host_attach_refuses_a_host_toml_a_person_wrote`.
- `flume`, `tests/cloud.rs`: `an_attach_to_the_local_stage` ignored, as
  the change intends. `flume:cloud` is in no layer, and the gate does
  not run it.
- `root:targets`: `7 tasks build a binary, each in a target folder of
  its own`. `root:layers`: `49 tasks, each in one layer or saying why
  it is in none`. `root:changes`, `conformance:coverage`, `site:build`,
  `nix:test` and `flume:lint` passed.

## OpenSpec

- `openspec instructions apply --change flume-host-attach-attaches-the-host --json`
  gives `state: all_done`. All 20 tasks are done.
- `openspec validate flume-host-attach-attaches-the-host --strict` gives
  `Change 'flume-host-attach-attaches-the-host' is valid`.
- `openspec archive` was not run, because the whole checks fail.

## The specs against the work

### host-attachment

| Requirement | Met by |
|---|---|
| host attach takes the cloud's address and a code | `HostCommand::Attach` in `crates/flume/src/commands/mod.rs`: `--cloud`, the code, `--new-key` and the global `--json`, with `args_conflicts_with_subcommands` on `flume host`. `flume host` with no subcommand runs the resident as before. Both scenarios: `host_attach_with_no_code` and `host_attach_with_every`, exit 2 as usage, with no core built. |
| The host is checked before the code is sent | `Attach::run` in `crates/flume/src/host/attach.rs` checks the origin, `can_write_attachment` and `read_attachment`, the folder, the store and the key read back, and the machine's name, in that order, before the one call. The six scenarios: the `checked_*` tests, each with the fake `Worker` taking no call. |
| host.toml lies in flume's configuration folder | `host_toml()` takes `config::config_file()`'s folder, which `xdg` reads from `XDG_CONFIG_HOME` where it is absolute, else from `$HOME/.config`. The key is named by that path through `key_for_attach`. The scenario: `host_attach_refuses_a_host_toml_a_person_wrote`, over the built binary. |
| The attach writes host.toml and nothing else | `write_attachment`, after the earlier file's `tools` are carried over. Both scenarios: `writes_a_first_attach`, where `host.toml` is the one file under the scratch host's folders, and `writes_again_keeping_a_tools_key`. |
| The attach goes under the words of host calls version 1 | `WORD` is `boomdrive` and `SCHEME` is `BoomdriveHost`, through `words()`. The scenario: `calls_with_the_words_of_host_calls_version_1`, on the machine `studio`. |
| The host's key is kept, or made new on the ask | `key_for_attach(path, store, new_key)`. Both scenarios: `key_kept_for_an_attach_again` and `key_made_new_on_the_ask`. |
| An attach answers in the one form | `Answer::Attached` and `AttachedDrive` in `flume-core`, with exit 0, and `print::person`'s lines. Both scenarios: `attached_is_written_as_json_and_read_back`, `the_attached_answer_for_a_person` and `answers_with_no_part_of_the_code`. |
| A refused attach writes nothing and says why | `call_refused` and `unwritten`. The four scenarios: `refused_a_lapsed_code`, `refused_another_accounts_key` (it names `--new-key` and `acct-1`, and the kept key and the file stay as they were), `refused_no_cloud_at_the_address` and `refused_attached_and_the_file_not_written`. |
| An attach is proven against the cloud's local stage | `crates/flume/cloud.sh`, `crates/flume/tests/cloud.rs` and the task `flume:cloud` (no layer, `cache: false`, `runInCI: false`, `target/cloud`). Its stop script runs on exit through `trap stop EXIT`. The scenario was run by hand by the code stage. Its commit, `e51d08b2`, keeps the printed `attached` answer against boomdrive-cloud's main `bed03131`. The gate does not run this proof. |

### the-gate

| Requirement | Met by |
|---|---|
| Each task that builds a binary builds it in its own folder | `flume:cloud` sets `CARGO_TARGET_DIR` to `$workspaceRoot/target/cloud`. `root:targets` passed in the run, with 7 tasks that build a binary, each in a folder of its own. |

### Notes

- The tests of `host::attach` make `flume-attach-<test>-<pid>` folders
  under the temporary folder and do not remove them. The run left them
  in the place's scratch.
- `cloud.sh` makes its scratch folder with `mktemp -d`. Run by hand
  outside sluice, as task 6.5 says, the folder is in the host's own
  temporary folder, not in the place's scratch.

Neither note goes against a requirement of the change.
