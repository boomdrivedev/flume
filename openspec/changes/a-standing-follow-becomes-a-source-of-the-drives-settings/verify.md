# Verify

The verify stage of `a-standing-follow-becomes-a-source-of-the-drives-settings`, on `change/a-standing-follow-becomes-a-source-of-the-drives-settings` at `077120a`, against its base `bolt/a-standing-follow-is-a-source-of-the-drives-settings` at `9d9be85`.

The work holds. The checks pass, OpenSpec reads every task done and the change valid, and the work meets each requirement and scenario of the change's specs.

## The checks

`sluice exec bolt/a-standing-follow-is-a-source-of-the-drives-settings` ran once, with no command after it. It ran the checks for what the branch's head touched and passed all 28 tasks. It recorded their results under their keys for `077120a`.

| project | tasks |
|---|---|
| `conformance` | `calls`, `format`, `lint` |
| `core` | `format`, `lint` |
| `events` | `format`, `lint`, `schema-generated` |
| `fakes` | `format`, `lint` |
| `flume` | `calls`, `format`, `lint` |
| `host-socket` | `format`, `lint`, `schema-generated` |
| `models` | `typecheck` |
| `nix` | `format`, `lint`, `typecheck` |
| `plugin-claude` | `format`, `typecheck` |
| `plugin-herdr` | `lint` |
| `root` | `fence`, `format`, `lint` |
| `seams` | `format`, `lint` |

`host-socket:schema-generated`, which this change adds to the gate, passed. It found `src/generated/` to be what weir writes from the pinned copy's version folders. `root:lint` passed with `toml_edit` taken. The gate runs one kind of test, the count of the calls to a remote under load: `flume:calls` passed its 5 tests and `conformance:calls` passed too. The gate does not run the tests that the tasks name. The apply stage ticked each task only after its own check passed, and this stage ran no wider suite.

## OpenSpec

- `openspec instructions apply --change a-standing-follow-becomes-a-source-of-the-drives-settings --json`: state `all_done`, 20 of 20 tasks done.
- `openspec validate a-standing-follow-becomes-a-source-of-the-drives-settings --strict`: "Change 'a-standing-follow-becomes-a-source-of-the-drives-settings' is valid".

## The specs against the work

Each test that a scenario names exists where the scenario says, and holds what it says.

### host-socket-schema

- **The schema is the pinned copy.** `devenv.yaml` pins `github:boomdrivedev/schemas/ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736` as `schemas`, `flake: false`, and `devenv.nix` gives it as `FLUME_PUBLISHED_SCHEMAS`. `crates/flume-host-socket/` holds no `schema/` folder: `the_crate_holds_no_schema_of_its_own` in `tests/generated.rs`. `each_version_the_crate_gives_is_marked_stable` in `tests/schema.rs` reads `marks.json`.
- **The Rust is weir's.** `src/generated/` holds `mod.rs` and `v1.rs` to `v7.rs` and nothing else. `examples/schema-generated.rs` copies only the `v<N>` folders into a scratch folder and checks there, and writes with `--write`. `the_generated_rust_is_what_weir_writes` and `the_check_names_the_variable_where_it_is_unset` are in `tests/generated.rs`.
- **The check, the versions and the names.** `src/lib.rs` gives `v1` to `v7`. `check_holds_a_message_to_its_schema` is in `tests/check.rs`. `the_sockets_versions_and_names_are_weirs` reads versions 1 to 7 and the nine names.
- **Versions 5 to 7.** These tests read the versions:
  - `versions_five_and_six_are_the_pinned_copys` and `version_seven_holds_the_drives_follows` in `tests/schema.rs`.
  - `version_one_holds_the_capacity_alone` to `version_four_holds_the_capacity_and_the_spoken_versions`, which hold versions 1 to 4 as before.
  - `version_sevens_follows_take_their_forms` and `each_example_reads_through_its_type_and_its_schema` in `tests/examples.rs`.

### host-socket

- **`v7.DriveFollows` is taken, and `v6.DriveFollows` is left unread.** `told_of` in `crates/flume/src/host/socket.rs` takes `v2.Drives`, `v3.DriveRepositories`, `v4.Spoken` and `v7.DriveFollows`. It checks each against its version and maps `v7.DriveFollows` into `Told::Follows` with the seam's `Follow` and `FollowedRepository`. Every other name, `v6.DriveFollows` among them, is refused, and the frame is said in one line.
  - "Follows that do not read, and follows of version 6": `follows_that_do_not_read_are_left_unread` reads two lines, each naming `acct-1` and starting with its time: the `pattern` failure at `/follows/0/id`, then `v6.DriveFollows` with "takes only". The fake inbox logs one ask, for `FOLLOW_A`. The socket stays open.

### standing-follows

- **A drive's follows go to the inbox only on the host that runs its sources.** `Talk::follows` reads the account's `host.toml` through a call of the core. It hands a drive the file names to the keeper, `Follows::hand`, which never waits. `follows::record` reads the configuration at each recording and passes over a drive that `source_drives` does not name.
  - "A drive the host runs the sources of" and "A drive whose sources another host runs": `a_drives_follows_go_to_the_inbox_of_the_host_that_runs_its_sources`. The inbox logs one ask for `atlas`, with its id, its channel, `madswan/web` and its package, and none for `boreas`. No line names `boreas`, and no file under the scratch host changes.
- **Follows of a drive that host.toml does not name are kept nowhere.** `the_follows_of_a_drive_host_toml_does_not_name_are_kept_nowhere` reads one line naming the account and `drv-x`, starting with its time, and no ask. The socket stays open.
- **The socket never waits on the inbox.** `the_socket_reads_on_while_the_inbox_records`: while the fake holds its ask, `host.toml` takes `madswan/tools` for `atlas`. The ask then ends recorded.
- **The newest set, one drive at a time.** `follows::keep` holds one `Running` at a time. `Keeping::heard` replaces the set that waits for a drive.
  - "Three sets while one records": `the_newest_set_of_a_drive_is_recorded_after_the_one_that_runs` reads two asks, the first set and then the third.
- **Each recording and each failure is said in one line.** A line is said at `Kept::Recorded` and none at `Alike`. A failure is said only where its words differ from `state.failed`. Each line goes through `socket::line`, which starts it with its UTC time.
  - "A recording, then alike" and "The same failure twice": `each_recording_and_each_failure_is_said_once` reads three lines, each starting with its time: `1 follow` recorded, then one failure with its words, then `2 follows` recorded. It reads five asks.
- **A failed recording is tried again.** The pause is `FIRST_PAUSE` (60 seconds), doubling to `LONGEST_PAUSE` (1 hour). A retry is set only where no newer set waits, and a newer set starts the pause again.
  - "Tried again after its pause": `a_failed_recording_is_tried_again_after_its_pause` reads one ask after 59 seconds and two of the same set after 61.
- **The inbox and the drives are read as the configuration stands.** `HostConfig::of_host` and `profiles::inbox` are read at each recording through `crate::resident::core`. A drive passed over has its waiting set dropped.
  - "A drive taken out of sources": `a_drive_taken_out_of_sources_is_passed_over` reads no ask for `boreas` and no line naming it.
- `crate::host::keep_follows` starts the keeper on flume host's tasks. `resident::serves` hands its end to `socket::carry`, and each `hold` gets a clone.

### inbox-profile

`crates/flume/src/profiles/inbox/millpond/mod.rs` keeps the adapter's name, the keys and the schedule in one table, `SOURCE`. `profiles::inbox` builds the profile from `[host] inbox`. Each scenario's test is in `crates/flume/tests/profiles/inbox_millpond.rs`, over a stand-in millpond, except the bound's, which is a unit test:

| requirement | test | what it reads |
|---|---|---|
| The profile reads the settings as millpond answers them | `the_profile_reads_the_settings_as_millpond_answers_them` | Each keep reads first. A refused read gives `the store of atlas is held` and no `--set`. |
| The source names each repository of each follow | `the_source_names_each_repository_of_each_follow` | `[adapters.headwater-follows]`, with entries `madswan/web` and then `madswan/api`, and no entry for the follow that reads none. |
| A source made new runs on this host each hour | `a_new_source_runs_on_this_host_each_hour` | The person's text is kept as a prefix, and the new source has `host = "deneb"` and `0 * * * *`. |
| A source that stands keeps its host and schedule | `a_standing_source_keeps_its_host_and_schedule` | `vega` and `*/30 * * * *` stay, the entries are replaced, and no `status` is asked. |
| Settings that name each follow as it stands record nothing | `settings_that_name_each_follow_record_nothing` | Each keep answers `Alike` and no `--set` is run. |
| The source goes whole when no entry remains | `the_source_goes_when_no_follow_remains` | The kept follow's entries alone, then no source and the other tables as recorded. |
| New settings are recorded by `millpond settings --set` | `new_settings_are_recorded_by_millpond` | `Recorded`, then refused in millpond's words. No file stays in the temporary folder. |
| Recorded text that is no TOML is never written over | `settings_that_are_no_toml_are_never_written_over` | Refused naming `atlas` and TOML, with no `--set`. |
| A run of millpond stops at its bound | `a_run_of_millpond_stops_at_its_bound` (unit) | Refused naming `millpond settings` and `1 second`. The stand-in's process has ended. |
| The inbox scenarios pass over the profile | `the_inbox_scenarios_pass_over_the_profile` | Every scenario passes. |

`run_bounded_read` in `crates/flume/src/host/process.rs` runs millpond in its own process group and ends the group past the bound. `run_bounded` keeps its behaviour, built on the same `run_under`.

### host-configuration

- `inbox_of` and `source_drives_of` in `crates/flume/src/host/config.rs` read the two keys under the managed layer's `[host]`. A `sources` that names a drive with no `inbox` is refused naming `host.inbox`.
- `the_hosts_inbox_is_the_managed_layers` covers: the profile named, with status from the managed layer; none named; `mailbox`, refused naming `host.inbox`, `mailbox` and `millpond`; `3`, refused naming `host.inbox`; and the local layer, not taken.
- `the_drives_whose_sources_the_host_runs_are_the_managed_layers` covers: two drives, with status from the managed layer; `"drv-a"`, `[""]` and `[3]`, each refused naming `host.sources`; sources with no inbox, refused naming `host.inbox`; and the local layer, not taken.

### host-module

`nix/modules/options.nix` declares `host.inbox` and `host.sources`, each null unless set. Their descriptions say that each follow "becomes a source of the drive's settings on this host", that the configurer "names each drive on one host", and that the "managed layer alone gives it". In `nix/tests/options.nix`, "The host's inbox and the drives whose sources it runs" renders both set under `[host]` and neither where unset. It also reads the descriptions. `every-key.nix` and its TOML hold both keys.

### seam-contracts

- `crates/flume-seams/src/inbox.rs` holds `Inbox::keep_follows`, `Follow`, `FollowedRepository` and `Kept`, which name no tool. `a_follow_is_carried_whole` reads a follow back equal, in order.
- `crates/flume-conformance/src/seams/inbox.rs` runs three scenarios over any `Inbox`. The first answers `Recorded`, `Alike`, `Recorded`, `Recorded`, `Recorded`, then the refusal's words, and checks the asks where the harness logs them. The other two are the same set in another order, and no follow where none stood. `tests/seams.rs` runs them against the fake.
- `no_tool.rs`'s `words` holds `millpond` and `headwater`, each spelled in pieces. It reads no file under `flume-host-socket/src/generated/`, whose words are the published schema's: `the_published_schemas_rust_is_read_by_no_search`.

### seam-fakes

`crates/flume-fakes/src/inbox.rs` keeps each drive's last set and answers `Alike` to a set equal to it. It scripts a refusal, holds an ask until the test lets it go, and logs each ask. `the_fake_inbox_keeps_each_drives_follows` reads `Recorded`, `Alike` and `held`. The kept set stays the first follow, and the log holds three asks. A held ask for `boreas` answers `Recorded` only after `let_go`.

### The rest of the tasks

- 1.6: `CLAUDE.md`'s `check-static` row names `host-socket:schema-generated`, and its list of projects calls `host-socket` the Rust of the pinned schema. `site/src/content/docs/architecture/overview.md`'s row of `flume-host-socket` says the same.
- 3.3 and 5.3: the following pages name no cloud's product and no hosting.
  - `site/src/content/docs/reference/configuration.md` gives `inbox` and `sources` in `[host]`'s table and among the refusals, each marked a draft. Its section "A drive's follows" has design decision 5's example, when the inbox records nothing, when the source goes, and that headwater declares and reads the source.
  - `commands.md`'s `flume host` section adds `v7.DriveFollows` to the frames flume host takes, with the newest set, its lines and its retry.
- 4.1: `toml_edit = "0.25.18"` is in the workspace's dependencies, and `crates/flume/Cargo.toml` takes it with its comment.

## The claims

The claims that the design cites stand in Boom at the versions it names, among them:

- `a-drive-follows-releases-by-one-choice-and-one-yes@46f567924b04`
- `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`
- `a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`
- `each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`
- `code-outside-a-profile-names-no-tool@b5d4362bd9a3`

Design decision 9's two decisions are proposed in Boom, by the propose stage, with the design as their origin:

- `a-drives-follows-are-one-source-of-its-settings@10d81f8a4263` (entry 6625), binding flume, headwater and millpond.
- `a-hosts-configuration-names-the-drives-whose-sources-it-runs@9819e253a380` (entry 6626), binding flume.

Each is proposed, and neither is accepted yet.

## Findings

None that stops the archive. Two scenarios' tests read the same behaviour with words other than the ones the scenario gives:

- "The same failure twice" names the refusal `millpond is not on PATH`. `each_recording_and_each_failure_is_said_once` scripts `the store of atlas is held`, so `crates/flume/tests/socket.rs` names no tool outside a profile.
- "Text that does not parse" says the refusal names the parse's words. `settings_that_are_no_toml_are_never_written_over` reads `atlas` and `TOML`, and the refusal carries the parse's words on one line.

The draft keys `[host] inbox` and `[host] sources`, and the source's name, keys and schedule, wait on the person's review of the configuration page (`a-settings-names-are-settled-on-its-draft-documentation`).
