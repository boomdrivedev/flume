# Verify: flume-host-attach-attaches-the-host

The verify stage's report on `change/flume-host-attach-attaches-the-host`
at `ddd8b2dd`, cut from `main`.

**Outcome: not archived.** The whole checks pass, and OpenSpec's checks
pass. The work does not meet two requirements of `host-attachment`, so
the change goes back to its code stage.

## What falls short

1. **"host attach takes the cloud's address and a code".** The
   requirement says the command SHALL take `--new-key` and `--json` as
   its only options, and that an option it does not take SHALL be a
   usage error that exits 2 and sends nothing. `flume host attach` also
   takes the global `--repository` (`Cli::repository`,
   `crates/flume/src/commands/mod.rs`), and `run_in` ignores it.
   The built binary shows this:
   `XDG_CONFIG_HOME=<scratch> flume host attach --repository /nonexistent --cloud not-an-origin ac-1 --json`
   exits 1 with the address check's `refused` answer, not 2 as a usage
   error. With a valid address, the attach would send the code. No test
   covers an option the command does not take.
2. **"An account's id names one folder".** The requirement says an id
   that is one name of letters, digits, `-` and `_` SHALL name its
   folder, and that any other id SHALL name no folder. `account_file` in
   `crates/flume/src/host/attach.rs` also refuses an id longer than 128
   bytes (`account.len() <= 128`). Thus an id of 129 letters names no
   folder, and after the cloud attaches the host, the attach is refused
   as a file that was not written. Neither the spec nor `design.md`
   names this bound, and weir-attach at `def4ff5` has no such bound.

To fix either one, make the code match the spec, or change the spec in
the change's delta so that it says what the code does.

## The whole checks

`sluice exec main` ran once, on the branch as it stands. It exits 0:
`passed: 33 tasks`, and sluice recorded 33 results under their keys for
`ddd8b2d`. The run covers every task of `check-fast` and `check-tools`,
which `.config/sluice.toml` requires of `main`.

- `flume:tools`: `152 passed; 0 failed`.
- `flume:test`: each of its suites passes, the library's
  `422 passed; 0 failed`. `tests/cloud.rs` gives `1 ignored`.
- `core:test` `91 passed`, `seams:test` `139 passed`, `fakes:test`
  `70 passed`, and `events:test`, `conformance:test`,
  `conformance:coverage`, `plugin-claude:test`, `plugin-herdr:manifest`,
  `plugin-herdr:test`, the `nix` tasks, `site:install` and `site:build`
  pass. Each crate's format and lint pass.
- `root:changes`:
  `changes: 1 open, each valid under openspec validate --strict and archiving to specs that are`
  valid.
- `root:format`: `formatted 440 files (0 changed)`.
- `root:targets`: `check-targets: 7 tasks build a binary, each in a target folder of its own`.
- `root:layers`: `check-layers: 52 tasks, each in one layer or saying why it is in none`.

These tests of the change passed in the run:

- `core:test`: `answer::tests::attached_is_written_as_json_and_read_back`.
- `flume:test`, the library: `commands::print::tests::the_attached_answer_for_a_person`,
  `commands::tests::host_attach_with_no_code`,
  `commands::tests::host_attach_with_every`,
  `commands::tests::host_help_cites_nothing`,
  `host::tests::the_machine_name_is_the_hosts_name`, and the 20 tests of
  `host::attach::tests`.
- `flume:test`, the binary: `host_attach_refuses_a_host_toml_a_person_wrote`.
- `flume:test`, `tests/cloud.rs`: `an_attach_to_a_running_cloud` is
  ignored, with
  `needs a running cloud, whose origin FLUME_CLOUD_ORIGIN names`.
  `flume:cloud` is in no layer, and the gate does not run it.

## OpenSpec

- `openspec instructions apply --change flume-host-attach-attaches-the-host --json`
  gives `state: all_done`, with 23 of 23 tasks complete.
- `openspec validate flume-host-attach-attaches-the-host --strict` gives
  `Change 'flume-host-attach-attaches-the-host' is valid`.
- The MODIFIED requirement of `the-gate`, "Each task that builds a
  binary builds it in its own folder", is in
  `openspec/specs/the-gate/spec.md`. The capability `host-attachment` is
  new, and no spec holds it yet.

## The specs against the work

### host-attachment

| Requirement | Met by |
|---|---|
| host attach takes the cloud's address and a code | **Not met: see item 1 of "What falls short".** `HostCommand::Attach` takes `--cloud`, the code and `--new-key`, and `args_conflicts_with_subcommands` on `flume host` refuses `--every` on each side of `attach`. `run_in` gives the attach's answer before `act`, so no core is built. `flume host` with no subcommand runs the resident. The scenarios: `host_attach_with_no_code` and `host_attach_with_every`, each with exit 2 as a usage error. |
| The host is checked before the code is sent | `Attach::run` checks the origin, then each account's `host.toml` through `can_write_attachment` and `read_attachment`, then the folder, then the store and `key_of` for each account of the cloud, then the machine's name, before it calls the cloud. The five scenarios: the `checked_*` tests, each with the fake `Cloud` taking no call. |
| Each account's host.toml lies in flume's configuration folder | `accounts()` is `config::config_file()`'s folder joined to `accounts`. The key is named by the file's path through `KeyName::of`. The scenario: `host_attach_refuses_a_host_toml_a_person_wrote`, over the built binary. |
| An account's id names one folder | **Not met: see item 2 of "What falls short".** The scenario passes: `an_account_names_one_folder` (`..`, `a/b`, `a.b`, the empty id and `a b` are refused, and `acct_7-Z` names its folder). |
| The attach writes the account's host.toml and nothing else | `keep` writes the file through `write_attachment`, with the `tools` of that account's earlier file only. The scenarios: `writes_a_first_attach` and `writes_again_keeping_a_tools_key`. |
| The kept keys are sent first | `held` sorts the files by path, and `kept_keys` keeps only the accounts of the address's origin. `not_this_key` tries the next key on `another-account` or `taken`. The scenario: `sends_no_key_of_another_cloud`. |
| A host is attached to each account it is given a code for | The scenario: `writes_a_second_account_beside_the_first`, with three calls, the first account's file and key unchanged, and no `mill` key in the second account's file. |
| The attach goes under the words of host calls version 1 | `WORD` and `SCHEME` through `words()`, and `machine_name()` from nix's `gethostname`. The scenarios: `calls_with_the_words_of_host_calls_version_1` and `the_machine_name_is_the_hosts_name`. |
| An attach again stays the same host | The scenarios: `key_kept_for_an_attach_again` and `key_made_new_on_the_ask`. |
| A key made new is kept only once the cloud takes it | `keep` keeps the key only after the call, and puts back the earlier key where the file is not written. The scenarios: `key_kept_where_a_new_key_is_refused` and `key_put_back_where_the_file_is_not_written`. |
| An attach answers in the one form | `Answer::Attached` and `AttachedDrive`, with exit 0, and `print::person`. The scenarios: `attached_is_written_as_json_and_read_back`, `the_attached_answer_for_a_person` and `answers_with_no_part_of_the_code`. |
| A refused attach writes nothing and says why | `call_words`. The scenarios: `refused_a_lapsed_code` and `refused_no_cloud_at_the_address`. |
| An attach that the host does not keep says so | `unkept` and `unwritten`. The scenarios: `refused_attached_and_the_key_not_kept` and `refused_attached_and_the_file_not_written`. |
| An attach is proven against a running cloud | `crates/flume/tests/cloud.rs` and the task `flume:cloud` (no layer, `cache: false`, `runInCI: false`, `target/cloud`), with a `KeyStore` in memory. `crates/flume/cloud.sh` is gone, and the grep of task 6.2 prints nothing. The code stage ran the proof by hand against boomdrive-cloud's main `260e7a2f`. The commit of task 6.5, `ddd8b2dd`, keeps the `attached` answer that the proof printed. This stage did not run the proof again, and the gate does not run it. |

### the-gate

| Requirement | Met by |
|---|---|
| Each task that builds a binary builds it in its own folder | `flume:cloud` sets `CARGO_TARGET_DIR` to `$workspaceRoot/target/cloud`. `root:targets` passed in the run. |

### Notes

- `keep` refuses to write an account's `host.toml` where the file at
  that path holds the same account id of another cloud. The spec does
  not speak to this case, and the refusal says that the host is
  attached and its file was not written.
- The tests of `host::attach` make `flume-attach-<test>-<pid>` folders
  under the temporary folder, and do not remove them.

Neither note goes against a requirement of the change.
