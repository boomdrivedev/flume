# Verify: flume-host-attach-attaches-the-host

The verify stage's report on `change/flume-host-attach-attaches-the-host`
at `0b1d7d14`, cut from `main`.

**Outcome: archived.** The whole checks pass, OpenSpec's checks pass,
and the work meets each requirement and scenario of the change.

## The whole checks

`sluice exec main` ran once, on the branch as it stands. It exits 0:
`passed: 30 tasks (27 replayed)`. sluice recorded 3 results under
their keys for `0b1d7d1`. The run covers every task of `check-fast`
and `check-tools`, which `.config/sluice.toml` requires of `main`.

- `flume:tools` ran in full in this run: `151 passed; 0 failed`. Its
  sluice and herdr profiles, the pinned sluice's readiness in
  `place_git_worktree`, and the walkthroughs with the stand-in all pass
  with weir's crates at `def4ff558d4193eea85baed6f56e7c475cbc2d3f`
  (task 1.3).
- `root:changes` ran:
  `changes: 1 open, each valid under openspec validate --strict and archiving to specs that are`
  valid.
- `root:format` ran: `formatted 409 files (0 changed)`.
- `root:targets`: `check-targets: 7 tasks build a binary, each in a target folder of its own`.
- `root:layers`: `check-layers: 49 tasks, each in one layer or saying why it is in none`.
- Every other task passed or was replayed from a pass that deneb
  signed: the format, lint and tests of `seams`, `core`, `fakes`,
  `conformance` and `flume`, `conformance:coverage`,
  `plugin-claude:test`, `plugin-herdr:manifest` and `plugin-herdr:test`,
  the `nix` tasks, `root:versions`, `site:install` and `site:build`.

The change's own tests passed in the run:

- `core:test`: `answer::tests::attached_is_written_as_json_and_read_back`.
- `flume:test`, the library: `commands::print::tests::the_attached_answer_for_a_person`,
  `commands::tests::host_attach_with_no_code`,
  `commands::tests::host_attach_with_every`, and each of the 16 tests of
  `host::attach::tests` (`checked_*`, `writes_*`,
  `calls_with_the_words_of_host_calls_version_1`, `key_*`, `refused_*`,
  `answers_with_no_part_of_the_code`).
- `flume:test`, the binary: `host_attach_refuses_a_host_toml_a_person_wrote`.
- `flume:test`, `tests/cloud.rs`: `an_attach_to_the_local_stage` is
  ignored, with `needs the cloud's Worker in its local stage: cloud.sh runs it`.
  `flume:cloud` is in no layer, and the gate does not run it.

## OpenSpec

- `openspec instructions apply --change flume-host-attach-attaches-the-host --json`
  gives `state: all_done`: all 21 tasks are done.
- `openspec validate flume-host-attach-attaches-the-host --strict` gives
  `Change 'flume-host-attach-attaches-the-host' is valid`.
- The MODIFIED requirement of `the-gate`, "Each task that builds a
  binary builds it in its own folder", is in `openspec/specs/the-gate/spec.md`.
  The change adds the capability `host-attachment`, which no spec holds
  yet.

## The specs against the work

### host-attachment

| Requirement | Met by |
|---|---|
| host attach takes the cloud's address and a code | `HostCommand::Attach` in `crates/flume/src/commands/mod.rs`: `--cloud`, the code, `--new-key` and the global `--json`, with `args_conflicts_with_subcommands` on `flume host`. `run_in` answers the attach before `act`, so no core is built. `flume host` with no subcommand runs the resident as before. Both scenarios: `host_attach_with_no_code` and `host_attach_with_every`, the second with `--every` on each side of `attach`, each exit 2 as usage. |
| The host is checked before the code is sent | `Attach::run` in `crates/flume/src/host/attach.rs` checks the origin, `can_write_attachment` and `read_attachment`, the folder, the store and the key read back through `key_for_attach`, and the machine's name, in that order, before the one call. The six scenarios: the `checked_*` tests, each asserting that the fake `Worker` took no call. |
| host.toml lies in flume's configuration folder | `host_toml()` takes `config::config_file()`'s folder. The key is named by that path through `key_for_attach`. The scenario: `host_attach_refuses_a_host_toml_a_person_wrote`, over the built binary, with `XDG_CONFIG_HOME` in the test's scratch folder and a listener that takes no connection. |
| The attach writes host.toml and nothing else | `write_attachment`, after the earlier file's `tools` are carried over. Both scenarios: `writes_a_first_attach`, where `host.toml` is the one file under the scratch host's folders, and `writes_again_keeping_a_tools_key`. |
| The attach goes under the words of host calls version 1 | `WORD` is `boomdrive` and `SCHEME` is `BoomdriveHost`, through `words()`. The scenario: `calls_with_the_words_of_host_calls_version_1`, on the machine `studio`, with the address and code as given. |
| The host's key is kept, or made new on the ask | `key_for_attach(path, store, new_key)`. Both scenarios: `key_kept_for_an_attach_again` and `key_made_new_on_the_ask`, where the store keeps only the new key. |
| An attach answers in the one form | `Answer::Attached` and `AttachedDrive` in `flume-core`, with exit 0, and `print::person`'s lines. Both scenarios: `attached_is_written_as_json_and_read_back`, `the_attached_answer_for_a_person` and `answers_with_no_part_of_the_code`, the last over the attach and each refusal, as JSON and for a person. |
| A refused attach writes nothing and says why | `call_refused` and `unwritten`. The four scenarios: `refused_a_lapsed_code`, `refused_another_accounts_key` (it names `--new-key` and `acct-1`, and the kept key and the file stay as they were), `refused_no_cloud_at_the_address` and `refused_attached_and_the_file_not_written`. |
| An attach is proven against the cloud's local stage | `crates/flume/cloud.sh`, `crates/flume/tests/cloud.rs` and the task `flume:cloud` (no layer, `cache: false`, `runInCI: false`, `target/cloud`). The script runs the preview's stop script on exit through `trap stop EXIT`. The proof takes the store `test_<drive>`, which the cloud speaks until flume's store's schema is pinned (design 11). The code stage ran the proof by hand, outside sluice, as task 6.5 says. Its commit, `e51d08b2`, keeps the printed `attached` answer against boomdrive-cloud's main `bed03131`. This stage did not run the proof again, and the gate does not run it. |

### the-gate

| Requirement | Met by |
|---|---|
| Each task that builds a binary builds it in its own folder | `flume:cloud` sets `CARGO_TARGET_DIR` to `$workspaceRoot/target/cloud`. `root:targets` passed in the run, with 7 tasks that build a binary, each in a folder of its own. |

### Notes

- The tests of `host::attach` make `flume-attach-<test>-<pid>` folders
  under the temporary folder and do not remove them. Under sluice the
  folders are in the place's scratch.
- `cloud.sh` makes its scratch folder with `mktemp -d`. Run by hand
  outside sluice, as task 6.5 says, the folder is in the host's own
  temporary folder, not in the place's scratch.

Neither note goes against a requirement of the change.
