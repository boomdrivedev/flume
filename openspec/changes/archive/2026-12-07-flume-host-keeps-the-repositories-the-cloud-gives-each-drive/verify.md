# Verify: flume-host-keeps-the-repositories-the-cloud-gives-each-drive

The branch `change/flume-host-keeps-the-repositories-the-cloud-gives-each-drive` was verified at `4f9be865b`, which was cut from `bolt/flume-host-keeps-each-drives-repositories`. The verdict is that the work holds and the change is archived.

## The whole checks

`sluice exec bolt/flume-host-keeps-each-drives-repositories` ran once. It ran the gate's checks for the projects that the branch's changes affect since `7df20bf`:

| task | outcome |
|---|---|
| `root:format` | passed: 514 files, 0 changed |
| `nix:typecheck` | passed: every case holds |
| `host-socket:format` | passed |
| `host-socket:lint` | passed |
| `flume:format` | passed |
| `flume:lint` | passed |

The result was `passed: 6 tasks`, with 6 results recorded for `4f9be86` and exit 0. Per CLAUDE.md, the gate runs no test, and verify ran no other layer.

## OpenSpec

- `openspec instructions apply --change flume-host-keeps-the-repositories-the-cloud-gives-each-drive --json` gives the state `all_done`, with 15 of 15 tasks complete and 0 remaining.
- `openspec validate flume-host-keeps-the-repositories-the-cloud-gives-each-drive --strict` reports that the change is valid.

## The specs against the work

### host-socket-schema

- **Version 3 holds one drive's registered repositories.**
  - `schema/v3/DriveRepositories.schema.json` names `boomdrive.account.write`, is closed and requires `drive` and `repositories`.
  - `schema/v1/` and `schema/v2/` are untouched in the diff.
  - `version_three_holds_the_drives_repositories` holds "The message and its permission".
  - `version_one_holds_the_capacity_alone` and `version_two_holds_the_drives_and_the_repositories` are unchanged.
- **Version 3's forms are version 2's.** `shared.schema.json` gives `drive_id`, 1 to 128 characters, and the repository pattern as version 2 gives them. The schema allows at most 512 names and says nothing about repeats. `version_three_takes_version_twos_forms` holds "Instances that read" and "Instances that do not read".
- **Closed.** `version_three_is_closed` holds "A field beside the message's".
- **Generated Rust.**
  - `src/generated/` holds `mod.rs`, `v1.rs`, `v2.rs` and `v3.rs`, and `lib.rs` gives `v3`.
  - `the_generated_rust_is_what_weir_writes` lists the four files and checks a change to `v3.rs`.
  - `each_example_reads_through_its_type_and_its_schema` holds "Each example of version 3": two examples, one of which names no repository.
- **The socket's check (modified).**
  - `check_holds_a_message_to_its_schema` refuses `flume` at `/repositories/0`, `pattern`, naming `v3.DriveRepositories`.
  - `the_sockets_versions_and_names_are_weirs` gives versions 1, 2 and 3 and the four names.

### host-socket

- **Drives kept (modified).** `keep_drives` writes where the drives differ or where `dropping_unnamed` finds a key of `registered_repositories` that the message's drives leave out. Otherwise it writes nothing. `the_accounts_drives_are_kept_in_its_host_toml` holds these scenarios:
  - "A drive made on the page"
  - "A drive renamed, and a drive removed"
  - "Drives alike"
  - "A drive removed takes its registered repositories"
  - "Registered repositories of a drive the file no longer names", which checks one write and then no second write.
- **A host.toml a person wrote (modified).**
  - `keep_registered` returns `PersonWrote` at `can_write_attachment`'s `NotTheAttachs`.
  - `Talk::person_wrote` says one line for each connection, whichever message met the file first, and its words name the registered repositories.
  - `a_host_toml_a_person_wrote_stays_as_written` meets the drives first on one account and the repositories first on the other.
- **Frames left unread (modified).** `told_of` takes `v2.Drives` and `v3.DriveRepositories` and nothing else. `a_frame_flume_host_does_not_take_is_left_unread` holds "Frames left unread, then one read" and "A drive's repositories that do not read".

### registered-repositories

- **Kept in host.toml.** `keep_registered` writes through `weir_attach::write_attachment` under `registered_repositories`. The drive's names come from a `BTreeSet`, so they are kept once and sorted, and every other key is kept as read. Where the set is alike, it writes nothing. `a_drives_registered_repositories_are_kept_in_its_host_toml` holds these scenarios:
  - "A repository picked on the page", including a name given twice, the other keys, the second account's file, and no other file written
  - "A repository leaves a drive"
  - "A drive with no repository"
  - "Repositories alike"
- **One table that every tool reads.** `the_registered_repositories_read_through_weirs_attachment_crate` reads the file through `weir_attach::read_attachment`. It finds the drives as before, and its tools hold `registered_repositories` with `drv-a` alone.
- **Only for a drive that host.toml names.** `Registered::Unnamed` writes nothing and says one line for each drive on each connection. `the_repositories_of_a_drive_host_toml_does_not_name_are_kept_nowhere` sends `drv-x` twice and gets one line, with the socket left open.
- **A write that fails stops nothing.** `once_as` keys the line by drive. `a_write_of_the_registered_repositories_that_fails_stops_nothing` sets the folder to `0555`. It gets one line naming the account, `drv-a` and why, leaves the file unchanged, and checks that one more `v1.Capacity` arrives with the socket still open.
- **Own write opens no refused socket.** `Registered::Written(at)` sets `attached.written`, as a write of the drives does. `flume_hosts_own_write_of_host_toml_opens_no_refused_socket_again` holds "A refusal after the repositories were kept".

### The operator's page

In `site/src/content/docs/reference/commands.md`, the `flume host` section covers task 3.1:

- the `v3.DriveRepositories` frame
- the `registered_repositories` table, keyed by the drive's id and sorted
- a drive dropped taking its repositories
- a person's file staying as written
- a failed write said in one line
- each tool reading the table

It names no cloud product and no hosting.

## Claims cited

Every claim that the code and the specs name is in Boom. All are accepted except `flume-host-keeps-each-drives-registered-repositories-in-host-toml`, which the design stage proposed (`592db89b3a7b`). It stays proposed until the person accepts it in Boom.
