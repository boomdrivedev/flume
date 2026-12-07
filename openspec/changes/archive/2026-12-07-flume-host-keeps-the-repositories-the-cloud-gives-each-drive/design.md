# Design

## Context

See proposal.md, "Why". The design rests on these accepted claims:

- `a-connected-host-clones-each-repository-registered-to-its-drives@95c962e424ad`: each connected host whose `host.toml` names a drive keeps a clone of each repository registered to it. Drives and their repositories reach the host by the same path. What the cloud gives a host is a local layer read over the host's managed configuration, and never a write into it.
- `flume-hosts-socket-version-3-carries-each-drives-registered-repositories@c7ee8dab8ddf`: version 3 holds `v3.DriveRepositories`, one drive's registered repositories whole, which the cloud sends after `v2.Drives` on each connection and again at each change of them. It names `boomdrive.account.write`.
- `flume-host-keeps-each-attachments-drives-the-same-as-its-accounts@f4216c2603cd`, `flume-host-attach-writes-only-host-toml@ad9812e6d985` and `a-hosts-attachment-lies-in-flumes-configuration-folder@202176447b49`: flume host keeps the account's drives in that account's `host.toml`, writes no other file, and leaves a file that a person wrote as it is. Each tool of the host reads each `host.toml` there.
- `flume-host-keeps-only-the-repositories-its-drives-name@03217d253bf7`: a host keeps a clone only of a repository of a drive that `host.toml` names.
- `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it@0770e491d65b` and `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer@92f06dd1247d`: flume writes neither layer of the host's configuration, and no tool writes another tool's file.
- `each-key-of-host-toml-names-what-it-holds@977678cce137`: each key of `host.toml` names what it holds, in no word that another tool uses for something else.
- `flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema@682e4c3d8d14`, `flume-hosts-socket-schema-is-a-crate-of-its-own@51738a27d997`, `each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`, `each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192` and `the-cloud-leads-each-stores-schema@a39b25c328db`: the socket's messages are flume's schema, one closed folder per version, one file per message with its permission, the Rust weir's generator writes, pinned by the cloud from flume's main.
- `no-drive-delays-another-drives-work@745790a29040`, `each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time@54096774622d` and `no-open-source-tool-needs-the-cloud@5c59091d89e0` bind the socket's lines and failures as they bind every part of it.

What flume has today, on this change's base:

- `crates/flume-host-socket/schema/` holds versions 1 and 2. `src/generated/` holds weir's Rust of both, and `check(name, args)` holds a message to its version's files.
- `crates/flume/src/host/socket.rs` reads one message of the cloud's, `v2.Drives`. In one call of the core it reads the account's `host.toml` through weir's attachment crate, and writes the file's drives where they differ, every other key as read. It writes nothing to a file that a person wrote, and says so once for each connection. It keeps the modification time of its own write, so its write starts no socket that a refusal stopped. Every other frame is left unread and said in one line.
- weir's attachment crate owns `host.toml`'s form, `weir-attachment/1`. Its top-level keys are `format`, `host_id`, `account_id`, `cloud_origin` and `drives`. A drive's table holds `id` and `name` alone, and a drive with any other key refuses the whole file. Any other top-level key is a tool's own: `read_attachment` gives it unchanged, and `write_attachment` writes it after weir's keys. An attach again keeps each tool's key.
- The runner reads each `host.toml` through `weir_attach::read_attachment` at the revision of weir it pins.

## Goals / Non-Goals

**Goals:**

- flume's part of `a-connected-host-clones-each-repository-registered-to-its-drives`: the schema of version 3, and each drive's registered repositories kept in a form that every tool of the host reads at any pin of weir, testable against a stand-in cloud.
- One owner for each part: flume owns the socket's schema and the writes of `host.toml` while connected, the cloud sends, and the runner clones.

**Non-Goals:**

- The clone itself, its folder, its fetches and the status of a repository that cannot be cloned. They are the runner's unit `the-runner-clones-the-repositories-its-attachments-give-each-drive`.
- The cloud's side, version 3 pinned and sent. That is boomdrive-cloud's change `the-cloud-tells-each-host-its-drives-repositories`.
- Any change to what flume host sends. It sends `v1.Capacity` and `v2.Repositories` as before, and nothing of version 3.
- Any change to the attach. It keeps `registered_repositories` as it keeps any tool's key.
- Proof at a running cloud. `flume:cloud` gains no step until the cloud sends version 3.
- A seam or a profile. The cloud is no seam, and `socket.rs` holds the code that reaches it (`code-outside-a-profile-names-no-tool@689dfd51f07b`).

## Decisions

### 1. Version 3 holds `DriveRepositories` in the form the cloud's decision gives

`crates/flume-host-socket/schema/v3/` holds `DriveRepositories.schema.json` and a `shared.schema.json` of its own. The shared file gives a drive's id and a repository's name, copies of version 2's definitions, since a version's check reads its own shared definitions alone and a spoken version keeps its tree. The message names `boomdrive.account.write`, is closed, and requires `drive` and `repositories`, at most 512 names and possibly none. As in version 2, the schema says nothing of a name given twice, and flume host takes the list as a set. Its examples give one drive with names and one with none.

weir's generator writes `src/generated/v3.rs` and `mod.rs` at the workspace's revision of weir, `e11092127c0bb0e299916b708240f92cf3fd63b6`, and `lib.rs` gives `v3` beside `v1` and `v2`. The generated `check`, `VERSIONS` and `NAMES` then hold version 3 with no list of flume's own.

- Not taken: a `$ref` from version 3 into version 2's shared file. weir reads each version as a closed folder.
- Not taken: a field for the drive's name in the message. `v2.Drives` gives the names, and the cloud's decision gives the drive's id alone.

### 2. The registered repositories are a top-level table of `host.toml`, keyed by the drive's id

flume host keeps each drive's registered repositories in the account's `host.toml`, beside its drives, under one top-level table of flume's own:

```toml
# Written by the host's attach: attach again to change it.
format = "weir-attachment/1"
host_id = "hst-…"
account_id = "acct-1"
cloud_origin = "https://cloud.example"

[[drives]]
id = "drv-atlas"
name = "atlas"

[[drives]]
id = "drv-boreas"
name = "boreas"

[registered_repositories]
drv-atlas = ["madswan/atlas", "madswan/tools"]
drv-boreas = []
```

Each key is a drive's id that the file's `drives` names, and each value is that drive's names, each once and sorted. A drive with no key is one whose repositories the cloud has not sent, so a reader tells "none registered" from "not told". weir's attachment crate reads the table as a tool's own key at every revision that flume and the runner pin, and writes it after weir's keys. So each tool reads it with the crate it already reads the drives with. This is the local layer that the cloud gives the host: flume writes no file of the host's configuration, and the runner reads the table over its own configuration.

The name says what the table holds, the repositories registered to each drive (`a-drives-repositories-are-the-ones-registered-to-it@23679494aecc`). `repositories` alone is the word that the runner's configuration and flume host's own `repositories` ask use for the repositories that a host's configuration gives a drive, which differ.

- Not taken: `repositories` in each `[[drives]]` table. `weir-attachment/1` refuses a drive's key other than `id` and `name`, so every tool at today's pin of weir would refuse the whole file and lose its attachment. It needs weir's format to change first and every tool's pin to move together.
- Not taken: a file of its own beside `host.toml`. flume host writes no file but `host.toml` (`flume-host-keeps-each-attachments-drives-the-same-as-its-accounts`), and each tool already reads the attachments.
- Not taken: flume's state folder, as `repositories.json` holds what the runner gives. Every other tool would then read a file in flume's state folder, where no tool reads but flume.
- Not taken: an array of tables, one for each drive. A table keyed by the drive's id cannot hold a drive twice, and a reader looks a drive up by its id.

### 3. flume host writes the table through weir's attachment crate, only where it differs

At each `v3.DriveRepositories` that passes `check`, the socket's task does this in one call of the core (`Tasks::core`), as it does for `v2.Drives`:

1. It reads the account's `host.toml` with `read_attachment`. No file is no attachment, and nothing is written.
2. Where the file's `drives` does not name the message's drive, it writes nothing and says one line naming the account and the drive, once for each drive on each connection (`flume-host-keeps-only-the-repositories-its-drives-name`).
3. Where the table already gives the drive the message's names as a set, it writes nothing.
4. Where `can_write_attachment` refuses the file, as for a file that a person wrote, it writes nothing, and says the line that `v2.Drives` says, once for each connection. Its words name the drives and their registered repositories.
5. Otherwise it writes the file with `write_attachment`, the table's key of that drive set to the message's names, each once and sorted, and every other key as read. A value of `registered_repositories` that is not a table of arrays of strings is replaced by a table that holds the message's drive alone.
6. It keeps the modification time of its write as flume host's own, so the write starts no socket that a refusal stopped, as a write of the drives does not.

A write that fails is said in one line for each connection, naming the account, the drive and why. It ends nothing: the socket stays open, and the next `v3.DriveRepositories` of the drive tries again. Each account has its own file and its own socket, so one account's failure touches no other's (`no-drive-delays-another-drives-work`).

### 4. A `v2.Drives` drops the registered repositories of each drive that it drops

At each `v2.Drives`, the same call that compares the file's drives also drops each key of `registered_repositories` whose drive the message does not name. The file is written where the drives differ or such a key stands, and not otherwise. So a drive removed on the page takes its repositories with it in one write. A key that an attach again kept for a drive the attach did not give goes at the connection's first `v2.Drives`. A reader takes a drive's registered repositories only for a drive that the file's `drives` names, since a key can stand between an attach and the next connection.

- Not taken: dropping the keys at the attach. The attach keeps each tool's key whole (`host-attachment`), and the next connection mends it.

### 5. The cloud's frames are read by their name

A frame of the cloud's is read where it is text holding one JSON object with exactly `id`, `name` and `args`, its name is `v2.Drives` or `v3.DriveRepositories`, and its `args` pass `check` (`each-stores-schema-is-closed-json-schema-one-folder-per-version`). Any other frame is left unread and said in one line, and the socket stays open. A `v3.DriveRepositories` changes nothing of what the connection sends: the repositories that the runner gives still go as `v2.Repositories`, compared with the connection's own sends alone.

### 6. The lines

Each new line, a drive that the file does not name and a write that failed, goes through the socket's `Say`, starts with its UTC time, and holds no frame's text beyond its message's name and the drive's id (`each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time`).

### 7. The decision is proposed to Boom

Decision 2 is the form that the runner's unit reads, so it is proposed to Boom as a decision that binds flume and boomdrive, `flume-host-keeps-each-drives-registered-repositories-in-host-toml`, with this design as its origin.

## Risks / Trade-offs

- [The runner reads `registered_repositories` before this change lands] → The table is absent and the runner clones nothing new from it. Either order of the releases is safe.
- [The cloud sends no version 3 until boomdrive-cloud's change lands and is applied] → `host.toml` gains no table, and flume host works as before.
- [A person or another tool writes `registered_repositories` in a file that flume wrote] → The key is flume's own, and flume host replaces a value of the wrong form at its next write of that table. The attach line says that the attach writes the file.
- [A drive's set changes while its socket is down] → The cloud sends every drive's set on each connection, so the next connection mends the file.
- [An Account of many drives writes the file once for each drive at each connection] → flume host writes only a drive whose set differs, so a connection whose sets are as the file holds them writes nothing.

## Migration Plan

Nothing to migrate. A `host.toml` gains `registered_repositories` at the first `v3.DriveRepositories` whose drive it names. To roll back, an earlier flume reads the table as a tool's key and keeps it at each write, and leaves `v3.DriveRepositories` unread.
