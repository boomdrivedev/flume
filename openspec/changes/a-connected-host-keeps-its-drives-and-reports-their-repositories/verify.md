# Verify

The verify stage of `a-connected-host-keeps-its-drives-and-reports-their-repositories`, on `change/a-connected-host-keeps-its-drives-and-reports-their-repositories` at `8dd9db752`, cut from `bolt/a-connected-host-reports-its-drives-repositories`. The whole checks pass, OpenSpec reads every task done and the change valid, and every scenario of the change's specs has a test that passes. The work falls short in one place: flume host's own write of an account's `host.toml` opens that account's socket again after a later refusal, which design 4 says it never does and which breaks the existing requirement "A refusal stops the account's socket until its host.toml is written again". So the change is not archived, and it goes back to its code stage.

## The whole checks

`sluice exec bolt/a-connected-host-reports-its-drives-repositories`, run once: **passed**, exit 0. It ran the checks that the worktree's changes since `6cf1ed5` affect, 6 tasks, and recorded their results under their keys for `8dd9db7`:

| task | outcome |
|---|---|
| `nix:typecheck` | passed |
| `root:format` | passed |
| `host-socket:format`, `host-socket:lint` | passed |
| `flume:format`, `flume:lint` | passed |

## OpenSpec

- `openspec instructions apply --change a-connected-host-keeps-its-drives-and-reports-their-repositories --json`: `state` is `all_done`. All 20 tasks are done.
- `openspec validate a-connected-host-keeps-its-drives-and-reports-their-repositories --strict`: `Change 'a-connected-host-keeps-its-drives-and-reports-their-repositories' is valid`.

## The tasks' tests

The gate runs no test, so the stage ran the tests that the tasks name once, each through `sluice exec bolt/a-connected-host-reports-its-drives-repositories --`: **passed**.

- `cargo test -p flume-host-socket`: `tests/check.rs` 1 of 1, `tests/examples.rs` 6 of 6, `tests/generated.rs` 1 of 1, `tests/schema.rs` 2 of 2.
- `cargo test -p flume --lib -- host::repositories served::tests::a_repositories`: 5 of 5.
- `cargo test -p flume --test socket`: 28 of 28.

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

## Where the work falls short

flume host's own write of an account's `host.toml` opens that account's socket again after a later refusal.

- `carry` (`crates/flume/src/host/socket.rs`) starts a held socket again where `holding.socket.is_finished() && holding.written != at`. It sets `holding.written`, the file's modification time, only when it spawns the socket.
- A running socket now writes the same file at a `v2.Drives` whose drives differ (`keep_drives` through `write_attachment`). That moves the file's modification time while `holding.written` keeps the time of the spawn.
- So when the cloud later stops that socket with a refusal (`1008`, or `1000` for a replaced connection), the next run of `carry` finds the socket finished and the times different, and opens the account's socket again. Nothing wrote the file after the refusal.

This breaks the requirement "A refusal stops the account's socket until its host.toml is written again" of `openspec/specs/host-socket/spec.md`: in its scenario "A frame refused", a stand-in that first sends a `v2.Drives` naming a drive the file does not name, and then closes with `1008`, takes a second open at the next settle. In its scenario "A replaced socket", the same sequence ending in the close with `1000` opens the replaced socket again. It also contradicts design 4, "The write moves the file's modification time, which `carry` reads only for a socket that a refusal stopped, so the write starts no socket again", and `carry`'s doc, "a running socket's own write of its drives starts nothing". No test covers the sequence: `a_refusal_stops_the_accounts_socket` and `a_replaced_socket_is_not_opened_again` send no `v2.Drives` before the refusal.

The code stage's work: make flume host's own write of `host.toml` start no socket again. For example, `carry` can take the file's time as the socket's own while the socket runs, or the socket can give `carry` the time of its own write. Add a test in `tests/socket.rs` where the stand-in sends a `v2.Drives` that changes the file, then refuses, and no other open of the account is tried over 10 minutes.
