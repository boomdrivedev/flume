# Verify

The verify stage of `a-connected-host-keeps-its-drives-and-reports-their-repositories`, on `change/a-connected-host-keeps-its-drives-and-reports-their-repositories` at `374457e28`, cut from `bolt/a-connected-host-reports-its-drives-repositories` at `6cf1ed535`. The whole checks pass, OpenSpec reads every task done and the change valid, and every requirement and scenario of the change's specs has a test that passes. The work holds, so the change is archived.

## The whole checks

`sluice exec bolt/a-connected-host-reports-its-drives-repositories`, run once: **passed**, exit 0. It ran the checks that the change's commits affect, 6 tasks, and recorded their results under their keys for `374457e`:

| task | outcome |
|---|---|
| `nix:typecheck` | passed |
| `root:format` | passed |
| `host-socket:format`, `host-socket:lint` | passed |
| `flume:format`, `flume:lint` | passed |

## OpenSpec

- `openspec instructions apply --change a-connected-host-keeps-its-drives-and-reports-their-repositories --json`: `state` is `all_done`. All 21 tasks are done.
- `openspec validate a-connected-host-keeps-its-drives-and-reports-their-repositories --strict`: `Change 'a-connected-host-keeps-its-drives-and-reports-their-repositories' is valid`.

## The tasks' tests

The gate runs no test, so the stage ran the tests that the tasks name once, each through `sluice exec bolt/a-connected-host-reports-its-drives-repositories --`: **passed**.

- `cargo test -p flume-host-socket`: `tests/check.rs` 1 of 1, `tests/examples.rs` 6 of 6, `tests/generated.rs` 1 of 1, `tests/schema.rs` 2 of 2.
- `cargo test -p flume --lib -- host::repositories served::tests::a_repositories`: 5 of 5.
- `cargo test -p flume --test socket`: 29 of 29.

`Cargo.lock` is unchanged from the base, so it gains no second copy of `jsonschema` (task 1.7).

## Each requirement and scenario

### drive-repositories

| requirement | scenario | held by |
|---|---|---|
| The repositories ask gives each drive's repositories whole | An ask taken | `served::tests::a_repositories_ask_is_taken_then_the_end` |
| | A later ask in place of the earlier | `a_repositories_ask_is_taken_then_the_end`, `host::repositories::tests::the_repositories_given_stand_in_place_of_the_earlier` |
| A repositories ask that does not read is refused whole | A name that does not read | `served::tests::a_repositories_ask_that_does_not_read_is_an_error`, `repositories_that_do_not_read_are_refused_whole` |
| | An empty drive and too many names | the same two |
| The repositories given are kept across a restart | A restart | `the_repositories_given_before_a_restart_go_on_the_first_connection` |
| | The same ask again | `the_repositories_are_kept_across_a_restart` (the file's time), `the_repositories_go_again_at_each_change` (no frame) |
| | A file that does not read | `the_repositories_are_kept_across_a_restart`; `resident::serves` says the words in one line |
| Each connection sends the repositories of each drive of its host.toml | Two drives, one given | `each_connection_sends_the_repositories_of_its_host_toml` |
| | A name given twice goes once | the same |
| | No repositories ever given | the same |
| The repositories go again at each change | A repository added | `the_repositories_go_again_at_each_change` |
| | A drive made on the page | the same |
| | A drive the client no longer gives | the same |
| A drive's repositories go only to an account whose host.toml names it | Two accounts and a drive no file names | `a_drives_repositories_go_only_to_its_account`, over `carry` |

### host-socket

| requirement | scenario | held by |
|---|---|---|
| Each frame is one message of a version flume host speaks | A frame read by its schema | `the_capacity_goes_first_in_a_frame_of_version_one` |
| | A frame of version 2 read by its schema | `each_connection_sends_the_repositories_of_its_host_toml`, each frame held to `Repositories.schema.json` |
| The account's drives that the cloud sends are kept in its host.toml | A drive made on the page | `the_accounts_drives_are_kept_in_its_host_toml` |
| | A drive renamed, and a drive removed | the same |
| | Drives alike | the same |
| A host.toml that a person wrote stays as the person wrote it | A file a person wrote | `a_host_toml_a_person_wrote_stays_as_written` |
| A message of version 2 goes only where the cloud spoke version 2 | A cloud of version 1 | `a_cloud_of_version_one_reads_no_frame_of_version_two` |
| A frame of the cloud's that flume host does not take is left unread | Frames left unread, then one read | `a_frame_flume_host_does_not_take_is_left_unread` |

The existing requirement "A refusal stops the account's socket until its host.toml is written again" holds with the drives kept: flume host's own write of `host.toml` (design 4, task 3.4) starts no socket again. In `crates/flume/src/host/socket.rs`, each socket keeps the modification time its write left in a `Written` record that it shares with `carry`. `carry` reads which sockets ended before it reads the files' times, and starts a socket that a refusal stopped only where the file's time differs from that record. `flume_hosts_own_write_of_host_toml_opens_no_refused_socket_again`, over `carry`, holds the scenarios "A frame refused" and "A replaced socket" where the stand-in first sends a `v2.Drives` that changes the file: after the close with `1008` or `1000`, one line each, and through settles over 10 minutes no other open. `a_written_host_toml_opens_a_stopped_socket_again` holds "The host.toml written again", and `a_refusal_stops_the_accounts_socket` and `a_replaced_socket_is_not_opened_again` hold the refusals with no `v2.Drives`.

### host-socket-schema

| requirement | scenario | held by |
|---|---|---|
| Version 2 holds the account's drives and a drive's repositories | The two messages and their permissions | `version_two_holds_the_drives_and_the_repositories` |
| | Version 1 as it was | `version_one_holds_the_capacity_alone` |
| A drive's id and name are text of their lengths | The longest id and name | `a_drives_id_and_name_are_text_of_their_lengths` |
| | An id or a name out of its length | the same |
| A drive's repositories are names of an owner and a repository, each once | Names that read | `a_drives_repositories_are_names_each_once` |
| | Names that do not read | the same |
| Version 2's messages hold no field their schema does not name | A field beside a message's or a drive's | `version_two_is_closed` |
| Version 2's Rust is what weir's generator writes | Alike with version 2 | `the_generated_rust_is_what_weir_writes` |
| | Each example of version 2 | `each_example_reads_through_its_type_and_its_schema` |

The operator's page, `site/src/content/docs/reference/commands.md`, says each of task 5.1's five points and names no cloud's product.
